// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Expandable per-item Granular Sub-Field Editors for all 7 top-bar telemetry pill structs
//! (`Cpu`, `Gpu`, `Memory`, `FanSensor`, `Storage`, `Network`, `Battery`) and `Separator`.

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, widget};
use pulse_config::{
    BatteryPillConfig, CpuPillConfig, CpuTempDisplay, D3SleepMode, FanSensorPillConfig,
    FanSensorTarget, GpuPillConfig, GpuSelector, MemoryDisplayMode, MemoryPillConfig,
    NetworkPillConfig, PillVisual, Rgba8, SeparatorStyle, StoragePillConfig, TopBarItem,
};
use pulse_telemetry::DiskKind;

use super::super::{SettingsContext, SettingsMessage};
use super::{chip_button, fill_chip_button, optional_text_from_input, toggle_chip, truncate_chars};
use crate::fl;
use crate::widgets::muted_caption;

/// Maximum slider bound for network idle auto-hide threshold (KB/s).
const MAX_NET_AUTO_HIDE_KBS: f32 = 500.0;
const DEFAULT_NET_AUTO_HIDE_KBS: f32 = 10.0;

pub(super) fn visual_short_label(visual: PillVisual) -> String {
    match visual {
        PillVisual::None => fl!("common-none"),
        PillVisual::SparklineArea => fl!("settings-top-bar-visual-area"),
        PillVisual::SparklineLine => fl!("settings-top-bar-visual-line"),
        PillVisual::RadialRing => fl!("settings-top-bar-visual-ring"),
        PillVisual::Bar => fl!("settings-top-bar-visual-bar"),
        PillVisual::PerCoreMiniBars => fl!("settings-top-bar-visual-cores"),
    }
}

pub(super) fn render_item_editor<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    item: &'a TopBarItem,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    match item {
        TopBarItem::Cpu(cfg) => render_cpu_editor(idx, cfg, secondary),
        TopBarItem::Gpu(cfg) => render_gpu_editor(idx, cfg, secondary),
        TopBarItem::Memory(cfg) => render_memory_editor(idx, cfg, secondary),
        TopBarItem::FanSensor(cfg) => render_fan_sensor_editor(ctx, idx, cfg, secondary),
        TopBarItem::Storage(cfg) => render_storage_editor(ctx, idx, cfg, secondary),
        TopBarItem::Network(cfg) => render_network_editor(ctx, idx, cfg, secondary),
        TopBarItem::Battery(cfg) => render_battery_editor(idx, cfg, secondary),
        TopBarItem::Separator(style) => render_separator_editor(idx, *style, secondary),
    }
}

#[allow(clippy::too_many_lines)]
fn render_cpu_editor(
    idx: usize,
    cfg: &CpuPillConfig,
    secondary: Rgba8,
) -> Element<'_, SettingsMessage> {
    let usage_only_active = cfg.show_usage
        && cfg.temp_mode == CpuTempDisplay::Off
        && !cfg.show_freq
        && !cfg.show_load
        && cfg.visual == PillVisual::None;
    let usage_pkg_active = cfg.show_usage
        && cfg.temp_mode == CpuTempDisplay::Package
        && !cfg.show_freq
        && !cfg.show_load;
    let usage_ghz_spark_active = cfg.show_usage
        && cfg.show_freq
        && matches!(
            cfg.visual,
            PillVisual::SparklineArea | PillVisual::SparklineLine
        );

    let quick_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-usage-only"),
            usage_only_active,
            fl!("settings-top-bar-cpu-usage-only-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Cpu(CpuPillConfig {
                    show_usage: true,
                    temp_mode: CpuTempDisplay::Off,
                    show_freq: false,
                    show_load: false,
                    visual: PillVisual::None,
                    ..cfg.clone()
                }),
            ),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-usage-temp"),
            usage_pkg_active,
            fl!("settings-top-bar-cpu-usage-temp-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Cpu(CpuPillConfig {
                    show_usage: true,
                    temp_mode: CpuTempDisplay::Package,
                    show_freq: false,
                    ..cfg.clone()
                }),
            ),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-ghz-spark"),
            usage_ghz_spark_active,
            fl!("settings-top-bar-cpu-ghz-spark-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Cpu(CpuPillConfig {
                    show_usage: true,
                    show_freq: true,
                    visual: PillVisual::SparklineArea,
                    ..cfg.clone()
                }),
            ),
        ));

    let toggles1 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-cpu-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-usage"),
            cfg.show_usage,
            fl!("settings-top-bar-cpu-usage-desc"),
            {
                let mut next = cfg.clone();
                next.show_usage = !cfg.show_usage;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-cpu-clock"),
            cfg.show_freq,
            fl!("settings-top-bar-cpu-clock-desc"),
            {
                let mut next = cfg.clone();
                next.show_freq = !cfg.show_freq;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ));

    let toggles2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-cpu-load"),
            cfg.show_load,
            fl!("settings-top-bar-cpu-load-desc"),
            {
                let mut next = cfg.clone();
                next.show_load = !cfg.show_load;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-two-line-stack"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-cpu-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ));

    let temp_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-temp-off"),
            cfg.temp_mode == CpuTempDisplay::Off,
            fl!("settings-top-bar-cpu-temp-off-desc"),
            {
                let mut next = cfg.clone();
                next.temp_mode = CpuTempDisplay::Off;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-temp-pkg"),
            cfg.temp_mode == CpuTempDisplay::Package,
            fl!("settings-top-bar-cpu-temp-pkg-desc"),
            {
                let mut next = cfg.clone();
                next.temp_mode = CpuTempDisplay::Package;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-cpu-temp-max"),
            cfg.temp_mode == CpuTempDisplay::MaxCore,
            fl!("settings-top-bar-cpu-temp-max-desc"),
            {
                let mut next = cfg.clone();
                next.temp_mode = CpuTempDisplay::MaxCore;
                SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
            },
        ));

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[
            PillVisual::None,
            PillVisual::SparklineArea,
            PillVisual::SparklineLine,
            PillVisual::RadialRing,
            PillVisual::Bar,
            PillVisual::PerCoreMiniBars,
        ],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-cpu-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
        },
        secondary,
    );

    widget::column::with_capacity(9)
        .spacing(5)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-top-bar-quick-combos"),
            secondary,
        ))
        .push(quick_row)
        .push(toggles1)
        .push(toggles2)
        .push(muted_caption(
            fl!("settings-top-bar-cpu-temp-source"),
            secondary,
        ))
        .push(temp_row)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_gpu_editor(
    idx: usize,
    cfg: &GpuPillConfig,
    secondary: Rgba8,
) -> Element<'_, SettingsMessage> {
    let toggles1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-gpu-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-usage"),
            cfg.show_usage,
            fl!("settings-top-bar-gpu-usage-desc"),
            {
                let mut next = cfg.clone();
                next.show_usage = !cfg.show_usage;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-gpu-temp"),
            cfg.show_temp,
            fl!("settings-top-bar-gpu-temp-desc"),
            {
                let mut next = cfg.clone();
                next.show_temp = !cfg.show_temp;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-gpu-vram"),
            cfg.show_vram,
            fl!("settings-top-bar-gpu-vram-desc"),
            {
                let mut next = cfg.clone();
                next.show_vram = !cfg.show_vram;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ));

    let toggles2 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-power"),
            cfg.show_power,
            fl!("settings-top-bar-gpu-power-desc"),
            {
                let mut next = cfg.clone();
                next.show_power = !cfg.show_power;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-gpu-clock"),
            cfg.show_freq,
            fl!("settings-top-bar-gpu-clock-desc"),
            {
                let mut next = cfg.clone();
                next.show_freq = !cfg.show_freq;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-two-line"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-gpu-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ));

    let selector_row = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-auto"),
            cfg.selector == GpuSelector::Auto,
            fl!("settings-top-bar-gpu-auto-desc"),
            {
                let mut next = cfg.clone();
                next.selector = GpuSelector::Auto;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-dgpu"),
            cfg.selector == GpuSelector::Dgpu,
            fl!("settings-top-bar-gpu-dgpu-desc"),
            {
                let mut next = cfg.clone();
                next.selector = GpuSelector::Dgpu;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-igpu"),
            cfg.selector == GpuSelector::Igpu,
            fl!("settings-top-bar-gpu-igpu-desc"),
            {
                let mut next = cfg.clone();
                next.selector = GpuSelector::Igpu;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-both"),
            cfg.selector == GpuSelector::Both,
            fl!("settings-top-bar-gpu-both-desc"),
            {
                let mut next = cfg.clone();
                next.selector = GpuSelector::Both;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ));

    let d3_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-d3-zzz"),
            cfg.d3_sleep_mode == D3SleepMode::DimZzz,
            fl!("settings-top-bar-gpu-d3-zzz-desc"),
            {
                let mut next = cfg.clone();
                next.d3_sleep_mode = D3SleepMode::DimZzz;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-d3-hide"),
            cfg.d3_sleep_mode == D3SleepMode::HidePill,
            fl!("settings-top-bar-gpu-d3-hide-desc"),
            {
                let mut next = cfg.clone();
                next.d3_sleep_mode = D3SleepMode::HidePill;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-gpu-d3-igpu"),
            cfg.d3_sleep_mode == D3SleepMode::ShowIgpu,
            fl!("settings-top-bar-gpu-d3-igpu-desc"),
            {
                let mut next = cfg.clone();
                next.d3_sleep_mode = D3SleepMode::ShowIgpu;
                SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
            },
        ));

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[
            PillVisual::None,
            PillVisual::SparklineArea,
            PillVisual::SparklineLine,
            PillVisual::RadialRing,
            PillVisual::Bar,
        ],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-gpu-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
        },
        secondary,
    );

    widget::column::with_capacity(9)
        .spacing(5)
        .width(Length::Fill)
        .push(toggles1)
        .push(toggles2)
        .push(muted_caption(
            fl!("settings-top-bar-gpu-selector"),
            secondary,
        ))
        .push(selector_row)
        .push(muted_caption(
            fl!("settings-top-bar-gpu-d3-label"),
            secondary,
        ))
        .push(d3_row)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_memory_editor(
    idx: usize,
    cfg: &MemoryPillConfig,
    secondary: Rgba8,
) -> Element<'_, SettingsMessage> {
    let modes_row1 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-toggle-percent"),
            cfg.display_mode == MemoryDisplayMode::Percent,
            fl!("settings-top-bar-mem-percent-desc"),
            {
                let mut next = cfg.clone();
                next.display_mode = MemoryDisplayMode::Percent;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-mem-used"),
            cfg.display_mode == MemoryDisplayMode::UsedAmount,
            fl!("settings-top-bar-mem-used-desc"),
            {
                let mut next = cfg.clone();
                next.display_mode = MemoryDisplayMode::UsedAmount;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-mem-used-total"),
            cfg.display_mode == MemoryDisplayMode::UsedOfTotal,
            fl!("settings-top-bar-mem-used-total-desc"),
            {
                let mut next = cfg.clone();
                next.display_mode = MemoryDisplayMode::UsedOfTotal;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ));

    let modes_row2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-mem-available"),
            cfg.display_mode == MemoryDisplayMode::AvailableAmount,
            fl!("settings-top-bar-mem-available-desc"),
            {
                let mut next = cfg.clone();
                next.display_mode = MemoryDisplayMode::AvailableAmount;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-mem-text-off"),
            cfg.display_mode == MemoryDisplayMode::Off,
            fl!("settings-top-bar-mem-text-off-desc"),
            {
                let mut next = cfg.clone();
                next.display_mode = MemoryDisplayMode::Off;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ));

    let toggles = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-mem-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-mem-swap"),
            cfg.show_swap,
            fl!("settings-top-bar-mem-swap-desc"),
            {
                let mut next = cfg.clone();
                next.show_swap = !cfg.show_swap;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-mem-zram"),
            cfg.show_zram,
            fl!("settings-top-bar-mem-zram-desc"),
            {
                let mut next = cfg.clone();
                next.show_zram = !cfg.show_zram;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-two-line"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-mem-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
            },
        ));

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[
            PillVisual::None,
            PillVisual::SparklineArea,
            PillVisual::SparklineLine,
            PillVisual::RadialRing,
            PillVisual::Bar,
        ],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-mem-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
        },
        secondary,
    );

    widget::column::with_capacity(7)
        .spacing(5)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-mem-format"), secondary))
        .push(modes_row1)
        .push(modes_row2)
        .push(toggles)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_fan_sensor_editor<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    cfg: &'a FanSensorPillConfig,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let specific_active = matches!(cfg.target, FanSensorTarget::SpecificSensor(_));

    let target_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-fan-fastest"),
            cfg.target == FanSensorTarget::MaxFan,
            fl!("settings-top-bar-fan-fastest-desc"),
            {
                let mut next = cfg.clone();
                next.target = FanSensorTarget::MaxFan;
                SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-fan-all"),
            cfg.target == FanSensorTarget::AllFans,
            fl!("settings-top-bar-fan-all-desc"),
            {
                let mut next = cfg.clone();
                next.target = FanSensorTarget::AllFans;
                SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
            },
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-fan-pick-sensor"),
            specific_active && ctx.state.show_add_sensor_picker,
            fl!("settings-top-bar-fan-pick-sensor-desc"),
            SettingsMessage::ToggleAddSensorPicker,
        ));

    let mut col = widget::column::with_capacity(8)
        .spacing(5)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-fan-target"), secondary))
        .push(target_row);

    if let FanSensorTarget::SpecificSensor(ref key) = cfg.target {
        let resolved = ctx.config.resolve_sensor_label(key, key.as_str());
        col = col.push(muted_caption(
            fl!(
                "settings-top-bar-fan-bound-key",
                key = truncate_chars(key, 32),
                label = resolved
            ),
            secondary,
        ));
    }

    // Only display fan-specific toggles (`Show PWM %`, `Hide when 0 RPM`) for fan targets
    // (or custom `/fan` channels), not for temperature/voltage/power custom sensors.
    let is_fan_target = match &cfg.target {
        FanSensorTarget::MaxFan | FanSensorTarget::AllFans => true,
        FanSensorTarget::SpecificSensor(key) => key
            .rsplit('/')
            .next()
            .is_some_and(|ch| ch.starts_with("fan")),
    };

    let mut toggles = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-fan-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
            },
        ));
    if is_fan_target {
        toggles = toggles
            .push(toggle_chip(
                fl!("settings-top-bar-fan-pwm"),
                cfg.show_pwm_percent,
                fl!("settings-top-bar-fan-pwm-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_pwm_percent = !cfg.show_pwm_percent;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            ))
            .push(toggle_chip(
                fl!("settings-top-bar-fan-hide-zero"),
                cfg.hide_when_zero,
                fl!("settings-top-bar-fan-hide-zero-desc"),
                {
                    let mut next = cfg.clone();
                    next.hide_when_zero = !cfg.hide_when_zero;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            ));
    }
    toggles = toggles.push(toggle_chip(
        fl!("settings-top-bar-toggle-two-line"),
        cfg.stacked_two_line,
        fl!("settings-top-bar-fan-stack-desc"),
        {
            let mut next = cfg.clone();
            next.stacked_two_line = !cfg.stacked_two_line;
            SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
        },
    ));

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[PillVisual::None, PillVisual::RadialRing, PillVisual::Bar],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-fan-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
        },
        secondary,
    );

    col.push(toggles)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_storage_editor<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    cfg: &'a StoragePillConfig,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let toggles1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-storage-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-storage-read"),
            cfg.show_read,
            fl!("settings-top-bar-storage-read-desc"),
            {
                let mut next = cfg.clone();
                next.show_read = !cfg.show_read;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-storage-write"),
            cfg.show_write,
            fl!("settings-top-bar-storage-write-desc"),
            {
                let mut next = cfg.clone();
                next.show_write = !cfg.show_write;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-storage-mount-pct"),
            cfg.show_mount_usage,
            fl!("settings-top-bar-storage-mount-pct-desc"),
            {
                let mut next = cfg.clone();
                next.show_mount_usage = !cfg.show_mount_usage;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ));

    let stack_row = widget::row::with_capacity(1)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-storage-stack"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-storage-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ));

    let mount_row = render_optional_text_row(
        fl!("settings-top-bar-storage-mount"),
        fl!("settings-top-bar-storage-mount-placeholder"),
        cfg.mount_point.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.mount_point = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
        },
        secondary,
    );

    let device_row = render_optional_text_row(
        fl!("settings-top-bar-storage-device"),
        fl!("settings-top-bar-storage-device-placeholder"),
        cfg.device_filter.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.device_filter = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
        },
        secondary,
    );

    let mut col = widget::column::with_capacity(9)
        .spacing(5)
        .width(Length::Fill)
        .push(toggles1)
        .push(stack_row)
        .push(mount_row);

    if let Some(snap) = ctx.snapshot
        && !snap.storage.disks.is_empty()
    {
        let mut disk_chips = widget::row::with_capacity(4).spacing(4).width(Length::Fill);
        disk_chips = disk_chips.push(chip_button(
            fl!("settings-top-bar-storage-all-disks"),
            cfg.device_filter.is_none(),
            fl!("settings-top-bar-storage-all-disks-desc"),
            {
                let mut next = cfg.clone();
                next.device_filter = None;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        ));
        // Prefer physical disks over stacked LUKS+LVM `dm-*` virtual devices for quick-filter chips.
        let has_physical = snap
            .storage
            .disks
            .iter()
            .any(|d| d.kind != DiskKind::Virtual);
        for disk in snap
            .storage
            .disks
            .iter()
            .filter(|d| !has_physical || d.kind != DiskKind::Virtual)
            .take(3)
        {
            let name = disk.name.clone();
            disk_chips = disk_chips.push(chip_button(
                truncate_chars(&name, 10),
                cfg.device_filter.as_deref() == Some(name.as_str()),
                fl!(
                    "settings-top-bar-storage-filter-disk-desc",
                    disk = name.as_str()
                ),
                {
                    let mut next = cfg.clone();
                    next.device_filter = Some(name);
                    SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
                },
            ));
        }
        col = col.push(disk_chips);
    }

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[
            PillVisual::None,
            PillVisual::SparklineArea,
            PillVisual::SparklineLine,
            PillVisual::Bar,
        ],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-storage-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
        },
        secondary,
    );

    col.push(device_row)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_network_editor<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    cfg: &'a NetworkPillConfig,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let quick_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-net-two-line"),
            cfg.show_down && cfg.show_up && cfg.stacked_two_line,
            fl!("settings-top-bar-net-two-line-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Network(NetworkPillConfig {
                    show_down: true,
                    show_up: true,
                    stacked_two_line: true,
                    ..cfg.clone()
                }),
            ),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-net-down-only"),
            cfg.show_down && !cfg.show_up,
            fl!("settings-top-bar-net-down-only-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Network(NetworkPillConfig {
                    show_down: true,
                    show_up: false,
                    stacked_two_line: false,
                    ..cfg.clone()
                }),
            ),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-net-up-only"),
            !cfg.show_down && cfg.show_up,
            fl!("settings-top-bar-net-up-only-desc"),
            SettingsMessage::UpdateItem(
                idx,
                TopBarItem::Network(NetworkPillConfig {
                    show_down: false,
                    show_up: true,
                    stacked_two_line: false,
                    ..cfg.clone()
                }),
            ),
        ));

    let toggles1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-net-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-net-down"),
            cfg.show_down,
            fl!("settings-top-bar-net-down-desc"),
            {
                let mut next = cfg.clone();
                next.show_down = !cfg.show_down;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-net-up"),
            cfg.show_up,
            fl!("settings-top-bar-net-up-desc"),
            {
                let mut next = cfg.clone();
                next.show_up = !cfg.show_up;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-two-line"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-net-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        ));

    let wifi_row = widget::row::with_capacity(1)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-net-wifi"),
            cfg.show_wifi_signal,
            fl!("settings-top-bar-net-wifi-desc"),
            {
                let mut next = cfg.clone();
                next.show_wifi_signal = !cfg.show_wifi_signal;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        ));

    let auto_hide_label = fl!("settings-top-bar-net-auto-hide");
    let auto_hide_kbs = cfg.effective_auto_hide_below_kbs();
    let auto_hide_enabled = auto_hide_kbs.is_some();
    let auto_hide_header = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(widget::text::caption(auto_hide_label.clone()).size(11.0))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::toggler(auto_hide_enabled)
                .size(18.0)
                .on_toggle(move |on| {
                    let mut next = cfg.clone();
                    next.auto_hide_below_kbs = if on {
                        Some(DEFAULT_NET_AUTO_HIDE_KBS)
                    } else {
                        None
                    };
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                }),
        );

    let mut col = widget::column::with_capacity(11)
        .spacing(5)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-net-layout"), secondary))
        .push(quick_row)
        .push(toggles1)
        .push(wifi_row)
        .push(auto_hide_header);

    if let Some(threshold) = auto_hide_kbs {
        let clamped = threshold.clamp(0.0, MAX_NET_AUTO_HIDE_KBS);
        let cfg_slider = cfg.clone();
        let slider_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(8)
            .width(Length::Fill)
            .push(
                widget::slider(0.0..=MAX_NET_AUTO_HIDE_KBS, clamped, move |v| {
                    let mut next = cfg_slider.clone();
                    next.auto_hide_below_kbs = Some(v.max(1.0));
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                })
                .step(5.0_f32)
                .name(auto_hide_label)
                .width(Length::Fill),
            )
            .push(
                widget::text::caption(fl!(
                    "settings-top-bar-net-auto-hide-threshold",
                    kbs = format!("{clamped:.0}")
                ))
                .size(10.5)
                .font(font::mono())
                .wrapping(Wrapping::None),
            );
        col = col.push(slider_row);
    }

    let nic_row = render_optional_text_row(
        fl!("settings-top-bar-net-interface"),
        fl!("settings-top-bar-net-interface-placeholder"),
        cfg.nic_filter.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.nic_filter = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
        },
        secondary,
    );
    col = col.push(nic_row);

    if let Some(snap) = ctx.snapshot {
        let phys: Vec<&str> = snap
            .network
            .interfaces
            .iter()
            .filter(|n| !n.is_virtual)
            .map(|n| n.name.as_str())
            .take(3)
            .collect();
        if !phys.is_empty() {
            let mut nic_chips = widget::row::with_capacity(4).spacing(4).width(Length::Fill);
            nic_chips = nic_chips.push(chip_button(
                fl!("settings-top-bar-net-all-phys"),
                cfg.nic_filter.is_none(),
                fl!("settings-top-bar-net-all-phys-desc"),
                {
                    let mut next = cfg.clone();
                    next.nic_filter = None;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                },
            ));
            for name in phys {
                let owned = name.to_owned();
                nic_chips = nic_chips.push(chip_button(
                    truncate_chars(name, 10),
                    cfg.nic_filter.as_deref() == Some(name),
                    fl!("settings-top-bar-net-pin-nic-desc", nic = name),
                    {
                        let mut next = cfg.clone();
                        next.nic_filter = Some(owned);
                        SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                    },
                ));
            }
            col = col.push(nic_chips);
        }
    }

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[
            PillVisual::None,
            PillVisual::SparklineArea,
            PillVisual::SparklineLine,
            PillVisual::Bar,
        ],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-net-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
        },
        secondary,
    );

    col.push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

#[allow(clippy::too_many_lines)]
fn render_battery_editor(
    idx: usize,
    cfg: &BatteryPillConfig,
    secondary: Rgba8,
) -> Element<'_, SettingsMessage> {
    let toggles1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-icon"),
            cfg.show_icon,
            fl!("settings-top-bar-battery-icon-desc"),
            {
                let mut next = cfg.clone();
                next.show_icon = !cfg.show_icon;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-percent"),
            cfg.show_percent,
            fl!("settings-top-bar-battery-percent-desc"),
            {
                let mut next = cfg.clone();
                next.show_percent = !cfg.show_percent;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-power"),
            cfg.show_watts,
            fl!("settings-top-bar-battery-power-desc"),
            {
                let mut next = cfg.clone();
                next.show_watts = !cfg.show_watts;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-battery-eta"),
            cfg.show_time_remaining,
            fl!("settings-top-bar-battery-eta-desc"),
            {
                let mut next = cfg.clone();
                next.show_time_remaining = !cfg.show_time_remaining;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ));

    let toggles2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(toggle_chip(
            fl!("settings-top-bar-battery-hide-full"),
            cfg.hide_when_full_on_ac,
            fl!("settings-top-bar-battery-hide-full-desc"),
            {
                let mut next = cfg.clone();
                next.hide_when_full_on_ac = !cfg.hide_when_full_on_ac;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ))
        .push(toggle_chip(
            fl!("settings-top-bar-toggle-two-line-stack"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-battery-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
            },
        ));

    let visual_picker = render_visual_picker(
        cfg.visual,
        &[PillVisual::None, PillVisual::RadialRing, PillVisual::Bar],
        move |vis| {
            let mut next = cfg.clone();
            next.visual = vis;
            SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
        },
        secondary,
    );

    let decimals = render_decimal_picker(
        cfg.decimal_places,
        move |dp| {
            let mut next = cfg.clone();
            next.decimal_places = dp;
            SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
        },
        secondary,
    );

    let label_row = render_optional_text_row(
        fl!("settings-top-bar-field-label"),
        fl!("settings-top-bar-battery-label-placeholder"),
        cfg.label.as_deref().unwrap_or(""),
        move |val| {
            let mut next = cfg.clone();
            next.label = optional_text_from_input(val);
            SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
        },
        secondary,
    );

    widget::column::with_capacity(5)
        .spacing(5)
        .width(Length::Fill)
        .push(toggles1)
        .push(toggles2)
        .push(visual_picker)
        .push(decimals)
        .push(label_row)
        .into()
}

fn render_separator_editor<'a>(
    idx: usize,
    style: SeparatorStyle,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-sep-pipe"),
            style == SeparatorStyle::Pipe,
            fl!("settings-top-bar-sep-pipe-desc"),
            SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Pipe)),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-sep-dot"),
            style == SeparatorStyle::Dot,
            fl!("settings-top-bar-sep-dot-desc"),
            SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Dot)),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-sep-gap"),
            style == SeparatorStyle::Gap,
            fl!("settings-top-bar-sep-gap-desc"),
            SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Gap)),
        ));

    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-sep-style"), secondary))
        .push(row)
        .into()
}

fn render_visual_picker<'a>(
    current: PillVisual,
    options: &[PillVisual],
    on_pick: impl Fn(PillVisual) -> SettingsMessage + 'a,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let mut col = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-top-bar-visual-style"),
            secondary,
        ));

    for chunk in options.chunks(3) {
        let mut row = widget::row::with_capacity(chunk.len())
            .spacing(4)
            .width(Length::Fill);
        for &vis in chunk {
            let label = visual_short_label(vis);
            row = row.push(fill_chip_button(
                label.clone(),
                current == vis,
                fl!("settings-top-bar-visual-set-desc", style = label),
                on_pick(vis),
            ));
        }
        col = col.push(row);
    }
    col.into()
}

fn render_decimal_picker<'a>(
    current: u8,
    on_pick: impl Fn(u8) -> SettingsMessage + 'a,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let clamped = current.min(2);
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-decimals"), secondary));

    for dp in 0..=2_u8 {
        row = row.push(chip_button(
            format!("{dp}"),
            clamped == dp,
            fl!("settings-top-bar-decimals-desc", count = dp),
            on_pick(dp),
        ));
    }
    row.into()
}

fn render_optional_text_row<'a>(
    field_label: impl Into<String>,
    placeholder: impl Into<String>,
    value: &'a str,
    on_input: impl Fn(String) -> SettingsMessage + 'a,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let label_text = field_label.into();
    let clear_msg = (!value.is_empty()).then(|| on_input(String::new()));
    let input = widget::inline_input(placeholder.into(), value)
        .on_input(on_input)
        .size(11.0)
        .padding([3, 6])
        .width(Length::Fill);

    let mut row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-top-bar-field-prefix", label = label_text.clone()),
            secondary,
        ))
        .push(input);

    if let Some(msg) = clear_msg {
        row = row.push(chip_button(
            fl!("settings-top-bar-clear"),
            false,
            fl!("settings-top-bar-clear-field-desc", label = label_text),
            msg,
        ));
    }

    row.into()
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Ordered Top-Bar Modules list, priority hint, `Hidden — no space` status badge,
//! inline Add Module picker, and live `hwmon` Custom Sensor picker.

use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Length, Padding};
use cosmic::{Element, font, widget};
use pulse_config::{
    BatteryPillConfig, CpuPillConfig, CpuTempDisplay, D3SleepMode, DeviceCapabilities,
    FanSensorPillConfig, FanSensorTarget, GpuPillConfig, GpuSelector, MemoryDisplayMode,
    MemoryPillConfig, ModuleId, NetworkPillConfig, PillVisual, PulseConfig, Rgba8, SeparatorStyle,
    StoragePillConfig, TopBarFitPlan, TopBarItem,
};
use pulse_telemetry::{SensorKind, SystemSnapshot};

use super::super::{SettingsContext, SettingsMessage};
use super::editors::{render_item_editor, visual_short_label};
use super::{
    TopBarColors, chip_button, fill_chip_button, nested_panel, nested_panel_with_border,
    small_icon_button, truncate_chars,
};
use crate::fl;
use crate::format::fmt_temp;
use crate::icons::PulseIcon;
use crate::localize::top_bar_item_display_name;
use crate::widgets::{bento_card, bento_card_header, muted_caption, status_badge, tinted_icon};

/// Maximum characters displayed for a row summary or sensor label inside the `416 px` composer.
const MAX_ROW_TITLE_CHARS: usize = 24;
const MAX_ROW_SUBTITLE_CHARS: usize = 34;
const MAX_SENSOR_LABEL_CHARS: usize = 22;

/// Maximum height of the inline `hwmon` sensor picker scroll area.
const SENSOR_PICKER_MAX_HEIGHT_PX: f32 = 180.0;

/// Available `hwmon` sensor entry shown in the "Add Custom hwmon Sensor" picker.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct HwmonSensorOption {
    pub(super) canonical_key: String,
    pub(super) friendly_label: String,
    pub(super) chip_subtitle: String,
    pub(super) reading_text: String,
    pub(super) already_added: bool,
}

/// Returns `(enabled_pills, total_pills)` excluding separators.
pub(crate) fn count_enabled_pills(items: &[TopBarItem]) -> (usize, usize) {
    let mut enabled = 0_usize;
    let mut total = 0_usize;
    for item in items {
        if !matches!(item, TopBarItem::Separator(_)) {
            total += 1;
            if item.is_enabled() {
                enabled += 1;
            }
        }
    }
    (enabled, total)
}

/// Returns `true` if `sensor_key` is already present in `items` as a `SpecificSensor`.
pub(crate) fn is_hwmon_sensor_in_bar(items: &[TopBarItem], sensor_key: &str) -> bool {
    items.iter().any(|item| {
        matches!(
            item,
            TopBarItem::FanSensor(cfg)
                if matches!(&cfg.target, FanSensorTarget::SpecificSensor(k) if k == sensor_key)
        )
    })
}

pub(super) fn collect_hwmon_sensor_options(
    snapshot: Option<&SystemSnapshot>,
    config: &PulseConfig,
) -> Vec<HwmonSensorOption> {
    let Some(snap) = snapshot else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for chip in &snap.hwmon.chips {
        for sensor in &chip.sensors {
            let key = sensor.id.canonical_key();
            if config.is_sensor_hidden(&key) {
                continue;
            }
            let friendly = config
                .resolve_sensor_label(&key, &sensor.label)
                .trim()
                .to_owned();
            let friendly_label = if friendly.is_empty() {
                format!("{}{}", sensor.id.kind.sysfs_prefix(), sensor.id.channel)
            } else {
                friendly
            };
            let reading_text = if sensor.fault {
                fl!("settings-top-bar-sensor-fault")
            } else {
                format_hwmon_reading(sensor.id.kind, sensor.value, config)
            };
            let already_added = is_hwmon_sensor_in_bar(&config.top_bar.items, &key);
            out.push(HwmonSensorOption {
                canonical_key: key,
                friendly_label,
                chip_subtitle: format!(
                    "{} · {}{}",
                    chip.chip_name,
                    sensor.id.kind.sysfs_prefix(),
                    sensor.id.channel
                ),
                reading_text,
                already_added,
            });
        }
    }
    out
}

fn format_hwmon_reading(kind: SensorKind, value: f32, config: &PulseConfig) -> String {
    if !value.is_finite() {
        return String::from("--");
    }
    match kind {
        SensorKind::Temperature => fmt_temp(Some(value), config.units.temp, 1)
            .as_str()
            .to_owned(),
        SensorKind::Fan => fl!("settings-top-bar-val-rpm", value = format!("{value:.0}")),
        SensorKind::Voltage => fl!("settings-top-bar-val-volts", value = format!("{value:.2}")),
        SensorKind::Current => fl!("settings-top-bar-val-amps", value = format!("{value:.2}")),
        SensorKind::Power => fl!("settings-top-bar-val-watts", value = format!("{value:.1}")),
        SensorKind::Pwm => fl!(
            "settings-top-bar-val-percent",
            value = format!("{value:.0}")
        ),
    }
}

/// Concise single-line configuration summary for an item row in the Ordered Module List.
#[allow(clippy::too_many_lines)]
pub(crate) fn item_subtitle(item: &TopBarItem, config: &PulseConfig) -> String {
    match item {
        TopBarItem::Cpu(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(4);
            if cfg.show_usage {
                parts.push(fl!("settings-top-bar-sub-percent"));
            }
            match cfg.temp_mode {
                CpuTempDisplay::Off => {}
                CpuTempDisplay::Package => parts.push(fl!("settings-top-bar-sub-pkg-temp")),
                CpuTempDisplay::MaxCore => parts.push(fl!("settings-top-bar-sub-max-temp")),
            }
            if cfg.show_freq {
                parts.push(fl!("settings-top-bar-sub-ghz"));
            }
            if cfg.show_load {
                parts.push(fl!("settings-top-bar-sub-load"));
            }
            if cfg.visual != PillVisual::None {
                parts.push(visual_short_label(cfg.visual));
            }
            if parts.is_empty() {
                fl!("settings-top-bar-sub-icon-only")
            } else {
                parts.join(" · ")
            }
        }
        TopBarItem::Gpu(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(4);
            parts.push(match cfg.selector {
                GpuSelector::Auto => fl!("settings-top-bar-gpu-auto"),
                GpuSelector::Dgpu => fl!("settings-top-bar-gpu-dgpu"),
                GpuSelector::Igpu => fl!("settings-top-bar-gpu-igpu"),
                GpuSelector::Both => fl!("settings-top-bar-gpu-both"),
            });
            if cfg.show_usage {
                parts.push(fl!("settings-top-bar-sub-percent"));
            }
            if cfg.show_temp {
                parts.push(fl!("settings-top-bar-sub-temp"));
            }
            if cfg.show_vram {
                parts.push(fl!("settings-top-bar-sub-vram"));
            }
            if cfg.show_power {
                parts.push(fl!("settings-top-bar-sub-watts"));
            }
            parts.push(match cfg.d3_sleep_mode {
                D3SleepMode::DimZzz => fl!("settings-top-bar-sub-d3-zzz"),
                D3SleepMode::HidePill => fl!("settings-top-bar-sub-d3-hide"),
                D3SleepMode::ShowIgpu => fl!("settings-top-bar-sub-d3-igpu"),
            });
            parts.join(" · ")
        }
        TopBarItem::Memory(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(3);
            parts.push(match cfg.display_mode {
                MemoryDisplayMode::Off => fl!("settings-top-bar-sub-visual"),
                MemoryDisplayMode::Percent => fl!("settings-top-bar-sub-percent"),
                MemoryDisplayMode::UsedAmount => fl!("settings-top-bar-mem-used"),
                MemoryDisplayMode::UsedOfTotal => fl!("settings-top-bar-mem-used-total"),
                MemoryDisplayMode::AvailableAmount => fl!("settings-top-bar-sub-avail"),
            });
            if cfg.show_swap {
                parts.push(fl!("settings-top-bar-mem-swap"));
            }
            if cfg.show_zram {
                parts.push(fl!("settings-top-bar-mem-zram"));
            }
            if cfg.visual != PillVisual::None {
                parts.push(visual_short_label(cfg.visual));
            }
            parts.join(" · ")
        }
        TopBarItem::FanSensor(cfg) => match &cfg.target {
            FanSensorTarget::MaxFan => {
                if cfg.show_pwm_percent {
                    fl!("settings-top-bar-sub-fastest-fan-pwm")
                } else {
                    fl!("settings-top-bar-sub-fastest-fan-rpm")
                }
            }
            FanSensorTarget::AllFans => fl!("settings-top-bar-sub-all-fans"),
            FanSensorTarget::SpecificSensor(key) => {
                let resolved = config.resolve_sensor_label(key, key.as_str());
                if let Some(lbl) = cfg
                    .label
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    format!("{lbl} ({resolved})")
                } else {
                    resolved.to_owned()
                }
            }
        },
        TopBarItem::Storage(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(3);
            if cfg.show_read {
                parts.push(fl!("settings-top-bar-storage-read"));
            }
            if cfg.show_write {
                parts.push(fl!("settings-top-bar-storage-write"));
            }
            if cfg.show_mount_usage {
                parts.push(
                    cfg.mount_point
                        .clone()
                        .unwrap_or_else(|| fl!("settings-top-bar-storage-mount-pct")),
                );
            }
            if parts.is_empty() {
                fl!("settings-top-bar-sub-icon-only")
            } else {
                parts.join(" · ")
            }
        }
        TopBarItem::Network(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(4);
            if cfg.show_down {
                parts.push(String::from("↓"));
            }
            if cfg.show_up {
                parts.push(String::from("↑"));
            }
            if cfg.stacked_two_line {
                parts.push(fl!("settings-top-bar-sub-two-line"));
            }
            if let Some(kbs) = cfg.effective_auto_hide_below_kbs() {
                let kbs_str = format!("{kbs:.0}");
                return if parts.is_empty() {
                    fl!("settings-top-bar-sub-hide-below-only", kbs = kbs_str)
                } else {
                    fl!(
                        "settings-top-bar-sub-hide-below",
                        parts = parts.join(" · "),
                        kbs = kbs_str
                    )
                };
            }
            if parts.is_empty() {
                fl!("settings-top-bar-sub-icon-only")
            } else {
                parts.join(" · ")
            }
        }
        TopBarItem::Battery(cfg) => {
            let mut parts: Vec<String> = Vec::with_capacity(3);
            if cfg.show_percent {
                parts.push(fl!("settings-top-bar-sub-percent"));
            }
            if cfg.show_watts {
                parts.push(fl!("settings-top-bar-sub-watts"));
            }
            if cfg.show_time_remaining {
                parts.push(fl!("settings-top-bar-battery-eta"));
            }
            if cfg.hide_when_full_on_ac {
                parts.push(fl!("settings-top-bar-sub-auto-hide-ac"));
            }
            if parts.is_empty() {
                fl!("settings-top-bar-sub-icon-only")
            } else {
                parts.join(" · ")
            }
        }
        TopBarItem::Separator(style) => match style {
            SeparatorStyle::Pipe => fl!("settings-top-bar-sep-pipe-sub"),
            SeparatorStyle::Dot => fl!("settings-top-bar-sep-dot-sub"),
            SeparatorStyle::Gap => fl!("settings-top-bar-sep-gap-sub"),
        },
    }
}

pub(super) fn item_title(item: &TopBarItem, config: &PulseConfig) -> String {
    match item {
        TopBarItem::FanSensor(cfg) => {
            if let Some(lbl) = cfg
                .label
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return fl!("settings-top-bar-title-sensor-named", label = lbl);
            }
            match &cfg.target {
                FanSensorTarget::MaxFan => fl!("settings-top-bar-title-fan-max"),
                FanSensorTarget::AllFans => fl!("settings-top-bar-title-fan-all"),
                FanSensorTarget::SpecificSensor(key) => {
                    let resolved = config.resolve_sensor_label(key, key.as_str());
                    fl!("settings-top-bar-title-sensor-named", label = resolved)
                }
            }
        }
        TopBarItem::Separator(style) => match style {
            SeparatorStyle::Pipe => fl!("settings-top-bar-title-sep-pipe"),
            SeparatorStyle::Dot => fl!("settings-top-bar-title-sep-dot"),
            SeparatorStyle::Gap => fl!("settings-top-bar-title-sep-gap"),
        },
        other => top_bar_item_display_name(other),
    }
}

const fn item_icon(item: &TopBarItem) -> PulseIcon {
    match item {
        TopBarItem::Cpu(_) => PulseIcon::Cpu,
        TopBarItem::Gpu(_) => PulseIcon::Gpu,
        TopBarItem::Memory(_) => PulseIcon::Memory,
        TopBarItem::FanSensor(_) => match item.module_id() {
            Some(ModuleId::Thermal) => PulseIcon::Thermal,
            _ => PulseIcon::Fan,
        },
        TopBarItem::Storage(_) => PulseIcon::Storage,
        TopBarItem::Network(_) => PulseIcon::Network,
        TopBarItem::Battery(_) => PulseIcon::Battery,
        TopBarItem::Separator(_) => PulseIcon::Pulse,
    }
}

/// Renders the warning status pill displayed on modules hidden due to panel space limits.
pub(crate) fn render_shed_badge<'a>(warn_color: Rgba8) -> Element<'a, SettingsMessage> {
    status_badge(fl!("settings-top-bar-hidden-no-space"), warn_color)
}

/// Renders Card 3: Ordered Top-Bar Modules list with priority guidance and inline pickers.
pub(super) fn render_modules_card<'a>(
    ctx: &SettingsContext<'a>,
    fit: &TopBarFitPlan,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let items = &ctx.config.top_bar.items;
    let count_badge = status_badge(
        fl!("settings-top-bar-items-count", count = items.len()),
        colors.secondary,
    );

    let add_toolbar = widget::row::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(fill_chip_button(
            if ctx.state.show_add_module_picker {
                fl!("settings-top-bar-close-module-picker")
            } else {
                fl!("settings-top-bar-add-module")
            },
            ctx.state.show_add_module_picker,
            fl!("settings-top-bar-add-module-desc"),
            SettingsMessage::ToggleAddModulePicker,
        ))
        .push(fill_chip_button(
            if ctx.state.show_add_sensor_picker {
                fl!("settings-top-bar-close-sensor-picker")
            } else {
                fl!("settings-top-bar-add-sensor")
            },
            ctx.state.show_add_sensor_picker,
            fl!("settings-top-bar-add-sensor-desc"),
            SettingsMessage::ToggleAddSensorPicker,
        ));

    let sep_quick_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-top-bar-add-separator"),
            colors.secondary,
        ))
        .push(chip_button(
            fl!("settings-top-bar-sep-pipe"),
            false,
            fl!("settings-top-bar-sep-pipe-append-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Pipe)),
        ))
        .push(chip_button(
            fl!("settings-top-bar-sep-dot"),
            false,
            fl!("settings-top-bar-sep-dot-append-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Dot)),
        ))
        .push(chip_button(
            fl!("settings-top-bar-sep-gap"),
            false,
            fl!("settings-top-bar-sep-gap-append-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Gap)),
        ));

    let mut body = widget::column::with_capacity(items.len() + 7)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Storage,
            colors.accent,
            fl!("settings-top-bar-modules-title"),
            Some(count_badge),
        ))
        .push(muted_caption(
            fl!("settings-top-bar-priority-hint"),
            colors.secondary,
        ))
        .push(add_toolbar)
        .push(sep_quick_row);

    if ctx.state.show_add_module_picker {
        body = body.push(render_add_module_picker(colors.secondary));
    }
    if ctx.state.show_add_sensor_picker {
        body = body.push(render_add_sensor_picker(ctx, colors.ok, colors.secondary));
    }

    if items.is_empty() {
        body = body.push(muted_caption(
            fl!("settings-top-bar-modules-empty"),
            colors.secondary,
        ));
    } else {
        for (idx, item) in items.iter().enumerate() {
            let expanded = ctx.state.expanded_module_idx == Some(idx);
            let is_shed = fit.is_shed(idx);
            body = body.push(render_ordered_item_row(
                ctx,
                idx,
                items.len(),
                item,
                expanded,
                is_shed,
                colors,
            ));
        }
    }

    bento_card(body).into()
}

#[allow(clippy::too_many_lines)]
fn render_add_module_picker<'a>(secondary: Rgba8) -> Element<'a, SettingsMessage> {
    let row1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-cpu"),
            false,
            fl!("settings-top-bar-pick-cpu-desc"),
            SettingsMessage::AddItem(TopBarItem::Cpu(CpuPillConfig::default())),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-gpu"),
            false,
            fl!("settings-top-bar-pick-gpu-desc"),
            SettingsMessage::AddItem(TopBarItem::Gpu(GpuPillConfig::default())),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-memory"),
            false,
            fl!("settings-top-bar-pick-memory-desc"),
            SettingsMessage::AddItem(TopBarItem::Memory(MemoryPillConfig::default())),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-fan"),
            false,
            fl!("settings-top-bar-pick-fan-desc"),
            SettingsMessage::AddItem(TopBarItem::FanSensor(FanSensorPillConfig::default())),
        ));

    let row2 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-storage"),
            false,
            fl!("settings-top-bar-pick-storage-desc"),
            SettingsMessage::AddItem(TopBarItem::Storage(StoragePillConfig::default())),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-network"),
            false,
            fl!("settings-top-bar-pick-network-desc"),
            SettingsMessage::AddItem(TopBarItem::Network(NetworkPillConfig::default())),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-battery"),
            false,
            fl!("settings-top-bar-pick-battery-desc"),
            SettingsMessage::AddItem(TopBarItem::Battery(BatteryPillConfig::default())),
        ));

    let row3 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-pipe"),
            false,
            fl!("settings-top-bar-pick-pipe-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Pipe)),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-dot"),
            false,
            fl!("settings-top-bar-pick-dot-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Dot)),
        ))
        .push(fill_chip_button(
            fl!("settings-top-bar-pick-gap"),
            false,
            fl!("settings-top-bar-pick-gap-desc"),
            SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Gap)),
        ));

    nested_panel(
        widget::column::with_capacity(4)
            .spacing(5)
            .width(Length::Fill)
            .push(muted_caption(
                fl!("settings-top-bar-pick-module-hint"),
                secondary,
            ))
            .push(row1)
            .push(row2)
            .push(row3),
        false,
    )
}

fn render_add_sensor_picker<'a>(
    ctx: &SettingsContext<'a>,
    ok_color: Rgba8,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let options = collect_hwmon_sensor_options(ctx.snapshot, ctx.config);
    if options.is_empty() {
        let note = if ctx.snapshot.is_some() {
            fl!("settings-top-bar-sensor-picker-empty")
        } else {
            fl!("settings-top-bar-sensor-picker-sampling")
        };
        return nested_panel(
            widget::column::with_capacity(2)
                .spacing(4)
                .width(Length::Fill)
                .push(
                    widget::text::caption(fl!("settings-top-bar-sensor-picker-title"))
                        .font(font::semibold()),
                )
                .push(muted_caption(note, secondary)),
            false,
        );
    }

    let mut list = widget::column::with_capacity(options.len())
        .spacing(4)
        .width(Length::Fill);

    for opt in options {
        let label_trimmed = opt.friendly_label.trim();
        let pill_label = (!label_trimmed.is_empty()).then(|| label_trimmed.to_owned());
        let new_item = TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(opt.canonical_key.clone()),
            label: pill_label,
            ..FanSensorPillConfig::default()
        });

        let info_col = widget::column::with_capacity(2)
            .spacing(1)
            .width(Length::Fill)
            .push(
                widget::text::caption(truncate_chars(&opt.friendly_label, MAX_SENSOR_LABEL_CHARS))
                    .size(11.0)
                    .font(font::semibold())
                    .wrapping(Wrapping::None),
            )
            .push(muted_caption(
                truncate_chars(&opt.chip_subtitle, 28),
                secondary,
            ));

        let reading_txt = widget::text::caption(opt.reading_text)
            .size(10.5)
            .font(font::mono())
            .wrapping(Wrapping::None);

        let add_btn = if opt.already_added {
            status_badge(fl!("settings-top-bar-sensor-pinned"), ok_color)
        } else {
            chip_button(
                fl!("settings-top-bar-sensor-add"),
                false,
                fl!(
                    "settings-top-bar-sensor-pin-desc",
                    sensor = opt.friendly_label.as_str()
                ),
                SettingsMessage::AddItem(new_item),
            )
            .into()
        };

        let row = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(info_col)
            .push(reading_txt)
            .push(add_btn);

        list = list.push(row);
    }

    let scroller = widget::scrollable(
        widget::container(list)
            .padding(Padding {
                top: 0.0,
                right: 4.0,
                bottom: 0.0,
                left: 0.0,
            })
            .width(Length::Fill),
    )
    .direction(Direction::Vertical(
        Scrollbar::new().width(4).scroller_width(4).spacing(2),
    ))
    .width(Length::Fill)
    .height(Length::Shrink);

    let bounded_scroller = widget::container(scroller)
        .width(Length::Fill)
        .max_height(SENSOR_PICKER_MAX_HEIGHT_PX);

    nested_panel(
        widget::column::with_capacity(2)
            .spacing(5)
            .width(Length::Fill)
            .push(muted_caption(
                fl!("settings-top-bar-sensor-picker-hint"),
                secondary,
            ))
            .push(bounded_scroller),
        false,
    )
}

#[allow(clippy::too_many_lines)]
fn render_ordered_item_row<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    total_len: usize,
    item: &'a TopBarItem,
    expanded: bool,
    is_shed: bool,
    colors: TopBarColors,
) -> Element<'a, SettingsMessage> {
    let is_sep = matches!(item, TopBarItem::Separator(_));
    let enabled = item.is_enabled();

    let up_btn = small_icon_button(
        "↑",
        idx > 0,
        false,
        fl!("settings-top-bar-move-up-desc"),
        SettingsMessage::MoveItemUp(idx),
    );
    let down_btn = small_icon_button(
        "↓",
        idx + 1 < total_len,
        false,
        fl!("settings-top-bar-move-down-desc"),
        SettingsMessage::MoveItemDown(idx),
    );

    let title_str = truncate_chars(&item_title(item, ctx.config), MAX_ROW_TITLE_CHARS);
    let subtitle_str = truncate_chars(&item_subtitle(item, ctx.config), MAX_ROW_SUBTITLE_CHARS);

    let icon_color = if is_shed {
        colors.warn
    } else if enabled {
        colors.accent
    } else {
        colors.secondary
    };
    let title_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(5)
        .push(tinted_icon(item_icon(item), icon_color, 12.0))
        .push(
            widget::text::caption(title_str)
                .size(11.5)
                .font(font::semibold())
                .wrapping(Wrapping::None),
        );

    let is_unsupported = ctx.snapshot.is_some_and(|snap| {
        DeviceCapabilities::from_snapshot(snap).is_top_bar_item_unsupported(item)
    });

    let mut label_col =
        widget::column::with_capacity(if is_shed || is_unsupported { 3 } else { 2 })
            .spacing(2)
            .width(Length::Fill)
            .push(title_row)
            .push(muted_caption(subtitle_str, colors.secondary));

    if is_shed {
        label_col = label_col.push(render_shed_badge(colors.warn));
    } else if enabled && is_unsupported {
        label_col = label_col.push(status_badge(
            fl!("settings-common-not-detected"),
            colors.secondary,
        ));
    }

    let mut controls = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4);

    if !is_sep {
        controls = controls.push(
            widget::toggler(enabled)
                .size(18.0)
                .on_toggle(move |v| SettingsMessage::ToggleItemEnabled(idx, v)),
        );
    }

    controls = controls.push(chip_button(
        if expanded {
            fl!("settings-top-bar-item-done")
        } else {
            fl!("settings-top-bar-item-edit")
        },
        expanded,
        fl!("settings-top-bar-item-edit-desc"),
        SettingsMessage::ToggleExpandItem(idx),
    ));

    controls = controls.push(small_icon_button(
        "×",
        true,
        true,
        fl!("settings-top-bar-item-remove-desc"),
        SettingsMessage::RemoveItem(idx),
    ));

    let header_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(up_btn)
        .push(down_btn)
        .push(label_col)
        .push(controls);

    let border_accent = is_shed.then_some(colors.warn);

    if expanded {
        let editor = render_item_editor(ctx, idx, item, colors.secondary);
        nested_panel_with_border(
            widget::column::with_capacity(3)
                .spacing(6)
                .width(Length::Fill)
                .push(header_row)
                .push(widget::divider::horizontal::default())
                .push(editor),
            true,
            border_accent,
        )
    } else {
        nested_panel_with_border(header_row, false, border_accent)
    }
}

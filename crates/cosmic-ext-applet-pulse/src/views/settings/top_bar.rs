// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Top-Bar Composer settings sub-tab (`SettingsTab::TopBar`).
//!
//! Provides:
//! - Live inert horizontally scrollable Mini-Preview Strip rendered on the active COSMIC panel theme
//! - 5 one-click [`LayoutPreset`]s
//! - Ordered module list with Up/Down reordering, Enable/Disable, Remove, Add Module,
//!   Add Separator (`Pipe | Dot | Gap`), and Add Custom `hwmon` Sensor picker
//! - Expandable per-item Granular Sub-Field Editor covering all 7 pill structs + separators
//! - Global Panel Controls (`PillContainerStyle`, radius, padding, `FontScale`, `ClickBehavior`)

use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    BatteryPillConfig, ClickBehavior, ColorResolver, ColorSpec, CpuPillConfig, CpuTempDisplay,
    D3SleepMode, FanSensorPillConfig, FanSensorTarget, FontScale, GpuPillConfig, GpuSelector,
    LayoutPreset, MemoryDisplayMode, MemoryPillConfig, ModuleId, NetworkPillConfig,
    PillContainerStyle, PillVisual, PresetSwatch, PulseConfig, Rgba8, SeparatorStyle,
    StoragePillConfig, TabId, TopBarConfig, TopBarItem,
};
use pulse_telemetry::{SensorKind, SystemSnapshot};

use super::{SettingsContext, SettingsMessage, SettingsTab};
use crate::fl;
use crate::format::fmt_temp;
use crate::icons::PulseIcon;
use crate::localize::{layout_preset_display_name, top_bar_item_display_name};
use crate::top_bar::view_top_bar_preview;
use crate::widgets::{bento_card, bento_card_header, muted_caption, status_badge};

/// Maximum characters displayed for a row summary or sensor label inside the 416 px composer.
const MAX_ROW_TITLE_CHARS: usize = 24;
const MAX_ROW_SUBTITLE_CHARS: usize = 34;
const MAX_SENSOR_LABEL_CHARS: usize = 22;

/// Maximum height of the inline `hwmon` sensor picker scroll area.
const SENSOR_PICKER_MAX_HEIGHT_PX: f32 = 180.0;

/// Maximum slider bound for corner radius and padding controls in Global Panel Controls.
const MAX_UI_RADIUS_PX: f32 = 16.0;
const MAX_UI_PADDING_PX: u16 = 16;

/// Maximum slider bound for network idle auto-hide threshold (KB/s).
const MAX_NET_AUTO_HIDE_KBS: f32 = 500.0;
const DEFAULT_NET_AUTO_HIDE_KBS: f32 = 10.0;

/// Available `hwmon` sensor entry shown in the "Add Custom hwmon Sensor" picker.
#[derive(Debug, Clone, PartialEq)]
struct HwmonSensorOption {
    canonical_key: String,
    friendly_label: String,
    chip_subtitle: String,
    reading_text: String,
    already_added: bool,
}

/// Renders the Top-Bar Composer settings section inside `416 px` inner popover width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    let accent = resolve_guarded(&resolver, ctx.config, PresetSwatch::Accent);
    let ok_color = resolve_guarded(&resolver, ctx.config, PresetSwatch::Ok);
    let secondary = resolve_guarded(&resolver, ctx.config, PresetSwatch::SecondaryText);

    widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill)
        .push(render_preview_card(ctx, accent, secondary))
        .push(render_presets_card(ctx, accent, secondary))
        .push(render_modules_card(ctx, accent, ok_color, secondary))
        .push(render_global_controls_card(ctx, accent, secondary))
        .into()
}

// ============================================================================
// Pure Helpers (Unit-Tested)
// ============================================================================

/// Returns the matching [`LayoutPreset`] when `top_bar`'s items and `container_style` match
/// one of the 5 built-in presets, or `None` when customized.
pub(crate) fn matching_layout_preset(top_bar: &TopBarConfig) -> Option<LayoutPreset> {
    LayoutPreset::ALL.into_iter().find(|&preset| {
        top_bar.container_style == preset.container_style() && top_bar.items == preset.items()
    })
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

fn collect_hwmon_sensor_options(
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

fn item_title(item: &TopBarItem, config: &PulseConfig) -> String {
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

fn visual_short_label(visual: PillVisual) -> String {
    match visual {
        PillVisual::None => fl!("common-none"),
        PillVisual::SparklineArea => fl!("settings-top-bar-visual-area"),
        PillVisual::SparklineLine => fl!("settings-top-bar-visual-line"),
        PillVisual::RadialRing => fl!("settings-top-bar-visual-ring"),
        PillVisual::Bar => fl!("settings-top-bar-visual-bar"),
        PillVisual::PerCoreMiniBars => fl!("settings-top-bar-visual-cores"),
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn optional_text_from_input(raw: String) -> Option<String> {
    if raw.is_empty() { None } else { Some(raw) }
}

fn resolve_guarded(resolver: &ColorResolver, config: &PulseConfig, swatch: PresetSwatch) -> Rgba8 {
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

// ============================================================================
// Card 1: Live Mini-Preview Strip
// ============================================================================

fn render_preview_card<'a>(
    ctx: &SettingsContext<'a>,
    accent: Rgba8,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let est_width = ctx
        .config
        .top_bar
        .estimate_bar_width_px(&ctx.config.units)
        .round()
        .max(0.0) as u32;
    let (enabled, total) = count_enabled_pills(&ctx.config.top_bar.items);

    let badges = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4)
        .push(status_badge(
            fl!(
                "settings-top-bar-pills-on",
                enabled = enabled,
                total = total
            ),
            secondary,
        ))
        .push(status_badge(
            fl!("settings-top-bar-px", value = est_width),
            accent,
        ));

    let preview = view_top_bar_preview(
        ctx.panel_frame,
        ctx.visual_caches,
        ctx.config,
        ctx.panel_theme_ctx,
        SettingsMessage::SelectSection(SettingsTab::TopBar),
    );

    let body = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Pulse,
            accent,
            fl!("settings-top-bar-preview-title"),
            Some(badges.into()),
        ))
        .push(preview)
        .push(muted_caption(
            fl!("settings-top-bar-preview-hint"),
            secondary,
        ));

    bento_card(body).into()
}

// ============================================================================
// Card 2: 5 One-Click Layout Presets
// ============================================================================

fn render_presets_card<'a>(
    ctx: &SettingsContext<'a>,
    accent: Rgba8,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let active_preset = matching_layout_preset(&ctx.config.top_bar);
    let active_badge = active_preset.map_or_else(
        || status_badge(fl!("common-custom"), secondary),
        |p| status_badge(layout_preset_display_name(p), accent),
    );

    let mut row1 = widget::row::with_capacity(3).spacing(6).width(Length::Fill);
    for &preset in &LayoutPreset::ALL[..3] {
        let preset_name = layout_preset_display_name(preset);
        row1 = row1.push(
            chip_button(
                preset_name.clone(),
                active_preset == Some(preset),
                fl!("settings-top-bar-preset-apply-desc", preset = preset_name),
                SettingsMessage::ApplyPreset(preset),
            )
            .width(Length::FillPortion(1)),
        );
    }

    let mut row2 = widget::row::with_capacity(2).spacing(6).width(Length::Fill);
    for &preset in &LayoutPreset::ALL[3..] {
        let preset_name = layout_preset_display_name(preset);
        row2 = row2.push(
            chip_button(
                preset_name.clone(),
                active_preset == Some(preset),
                fl!("settings-top-bar-preset-apply-desc", preset = preset_name),
                SettingsMessage::ApplyPreset(preset),
            )
            .width(Length::FillPortion(1)),
        );
    }

    let body = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Cpu,
            accent,
            fl!("settings-top-bar-presets-title"),
            Some(active_badge),
        ))
        .push(row1)
        .push(row2);

    bento_card(body).into()
}

// ============================================================================
// Card 3: Ordered Module List + Inline Pickers + Expandable Sub-Field Editor
// ============================================================================

fn render_modules_card<'a>(
    ctx: &SettingsContext<'a>,
    accent: Rgba8,
    ok_color: Rgba8,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let items = &ctx.config.top_bar.items;
    let count_badge = status_badge(
        fl!("settings-top-bar-items-count", count = items.len()),
        secondary,
    );

    let add_toolbar = widget::row::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(
            chip_button(
                if ctx.state.show_add_module_picker {
                    fl!("settings-top-bar-close-module-picker")
                } else {
                    fl!("settings-top-bar-add-module")
                },
                ctx.state.show_add_module_picker,
                fl!("settings-top-bar-add-module-desc"),
                SettingsMessage::ToggleAddModulePicker,
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                if ctx.state.show_add_sensor_picker {
                    fl!("settings-top-bar-close-sensor-picker")
                } else {
                    fl!("settings-top-bar-add-sensor")
                },
                ctx.state.show_add_sensor_picker,
                fl!("settings-top-bar-add-sensor-desc"),
                SettingsMessage::ToggleAddSensorPicker,
            )
            .width(Length::FillPortion(1)),
        );

    let sep_quick_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(
            fl!("settings-top-bar-add-separator"),
            secondary,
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

    let mut body = widget::column::with_capacity(items.len() + 6)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Storage,
            accent,
            fl!("settings-top-bar-modules-title"),
            Some(count_badge),
        ))
        .push(add_toolbar)
        .push(sep_quick_row);

    if ctx.state.show_add_module_picker {
        body = body.push(render_add_module_picker(secondary));
    }
    if ctx.state.show_add_sensor_picker {
        body = body.push(render_add_sensor_picker(ctx, ok_color, secondary));
    }

    if items.is_empty() {
        body = body.push(muted_caption(
            fl!("settings-top-bar-modules-empty"),
            secondary,
        ));
    } else {
        for (idx, item) in items.iter().enumerate() {
            let expanded = ctx.state.expanded_module_idx == Some(idx);
            body = body.push(render_ordered_item_row(
                ctx,
                idx,
                items.len(),
                item,
                expanded,
                accent,
                secondary,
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
        .push(
            chip_button(
                fl!("settings-top-bar-pick-cpu"),
                false,
                fl!("settings-top-bar-pick-cpu-desc"),
                SettingsMessage::AddItem(TopBarItem::Cpu(CpuPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-gpu"),
                false,
                fl!("settings-top-bar-pick-gpu-desc"),
                SettingsMessage::AddItem(TopBarItem::Gpu(GpuPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-memory"),
                false,
                fl!("settings-top-bar-pick-memory-desc"),
                SettingsMessage::AddItem(TopBarItem::Memory(MemoryPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-fan"),
                false,
                fl!("settings-top-bar-pick-fan-desc"),
                SettingsMessage::AddItem(TopBarItem::FanSensor(FanSensorPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        );

    let row2 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-pick-storage"),
                false,
                fl!("settings-top-bar-pick-storage-desc"),
                SettingsMessage::AddItem(TopBarItem::Storage(StoragePillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-network"),
                false,
                fl!("settings-top-bar-pick-network-desc"),
                SettingsMessage::AddItem(TopBarItem::Network(NetworkPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-battery"),
                false,
                fl!("settings-top-bar-pick-battery-desc"),
                SettingsMessage::AddItem(TopBarItem::Battery(BatteryPillConfig::default())),
            )
            .width(Length::FillPortion(1)),
        );

    let row3 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-pick-pipe"),
                false,
                fl!("settings-top-bar-pick-pipe-desc"),
                SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Pipe)),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-dot"),
                false,
                fl!("settings-top-bar-pick-dot-desc"),
                SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Dot)),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-pick-gap"),
                false,
                fl!("settings-top-bar-pick-gap-desc"),
                SettingsMessage::AddItem(TopBarItem::Separator(SeparatorStyle::Gap)),
            )
            .width(Length::FillPortion(1)),
        );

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
        return nested_panel(
            widget::column::with_capacity(2)
                .spacing(4)
                .width(Length::Fill)
                .push(
                    widget::text::caption(fl!("settings-top-bar-sensor-picker-title"))
                        .font(font::semibold()),
                )
                .push(muted_caption(
                    fl!("settings-top-bar-sensor-picker-sampling"),
                    secondary,
                )),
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

fn render_ordered_item_row<'a>(
    ctx: &SettingsContext<'a>,
    idx: usize,
    total_len: usize,
    item: &'a TopBarItem,
    expanded: bool,
    accent: Rgba8,
    secondary: Rgba8,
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

    let icon_color = if enabled { accent } else { secondary };
    let title_row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(5)
        .push(crate::widgets::tinted_icon(
            item_icon(item),
            icon_color,
            12.0,
        ))
        .push(
            widget::text::caption(title_str)
                .size(11.5)
                .font(font::semibold())
                .wrapping(Wrapping::None),
        );

    let label_col = widget::column::with_capacity(2)
        .spacing(1)
        .width(Length::Fill)
        .push(title_row)
        .push(muted_caption(subtitle_str, secondary));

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

    if expanded {
        let editor = render_item_editor(ctx, idx, item, secondary);
        nested_panel(
            widget::column::with_capacity(3)
                .spacing(6)
                .width(Length::Fill)
                .push(header_row)
                .push(widget::divider::horizontal::default())
                .push(editor),
            true,
        )
    } else {
        nested_panel(header_row, false)
    }
}

// ============================================================================
// Expandable Granular Sub-Field Editor (All 7 Pill Types + Separators)
// ============================================================================

#[allow(clippy::too_many_lines)]
fn render_item_editor<'a>(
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
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        );

    let toggles1 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-cpu-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-usage"),
                cfg.show_usage,
                fl!("settings-top-bar-cpu-usage-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_usage = !cfg.show_usage;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-cpu-clock"),
                cfg.show_freq,
                fl!("settings-top-bar-cpu-clock-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_freq = !cfg.show_freq;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let toggles2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-cpu-load"),
                cfg.show_load,
                fl!("settings-top-bar-cpu-load-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_load = !cfg.show_load;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line-stack"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-cpu-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let temp_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-cpu-temp-off"),
                cfg.temp_mode == CpuTempDisplay::Off,
                fl!("settings-top-bar-cpu-temp-off-desc"),
                {
                    let mut next = cfg.clone();
                    next.temp_mode = CpuTempDisplay::Off;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-cpu-temp-pkg"),
                cfg.temp_mode == CpuTempDisplay::Package,
                fl!("settings-top-bar-cpu-temp-pkg-desc"),
                {
                    let mut next = cfg.clone();
                    next.temp_mode = CpuTempDisplay::Package;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-cpu-temp-max"),
                cfg.temp_mode == CpuTempDisplay::MaxCore,
                fl!("settings-top-bar-cpu-temp-max-desc"),
                {
                    let mut next = cfg.clone();
                    next.temp_mode = CpuTempDisplay::MaxCore;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Cpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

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

    widget::column::with_capacity(8)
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
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-gpu-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-usage"),
                cfg.show_usage,
                fl!("settings-top-bar-gpu-usage-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_usage = !cfg.show_usage;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-gpu-temp"),
                cfg.show_temp,
                fl!("settings-top-bar-gpu-temp-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_temp = !cfg.show_temp;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-gpu-vram"),
                cfg.show_vram,
                fl!("settings-top-bar-gpu-vram-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_vram = !cfg.show_vram;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let toggles2 = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-power"),
                cfg.show_power,
                fl!("settings-top-bar-gpu-power-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_power = !cfg.show_power;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-gpu-clock"),
                cfg.show_freq,
                fl!("settings-top-bar-gpu-clock-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_freq = !cfg.show_freq;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-gpu-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let selector_row = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-auto"),
                cfg.selector == GpuSelector::Auto,
                fl!("settings-top-bar-gpu-auto-desc"),
                {
                    let mut next = cfg.clone();
                    next.selector = GpuSelector::Auto;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-dgpu"),
                cfg.selector == GpuSelector::Dgpu,
                fl!("settings-top-bar-gpu-dgpu-desc"),
                {
                    let mut next = cfg.clone();
                    next.selector = GpuSelector::Dgpu;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-igpu"),
                cfg.selector == GpuSelector::Igpu,
                fl!("settings-top-bar-gpu-igpu-desc"),
                {
                    let mut next = cfg.clone();
                    next.selector = GpuSelector::Igpu;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-both"),
                cfg.selector == GpuSelector::Both,
                fl!("settings-top-bar-gpu-both-desc"),
                {
                    let mut next = cfg.clone();
                    next.selector = GpuSelector::Both;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let d3_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-d3-zzz"),
                cfg.d3_sleep_mode == D3SleepMode::DimZzz,
                fl!("settings-top-bar-gpu-d3-zzz-desc"),
                {
                    let mut next = cfg.clone();
                    next.d3_sleep_mode = D3SleepMode::DimZzz;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-d3-hide"),
                cfg.d3_sleep_mode == D3SleepMode::HidePill,
                fl!("settings-top-bar-gpu-d3-hide-desc"),
                {
                    let mut next = cfg.clone();
                    next.d3_sleep_mode = D3SleepMode::HidePill;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-gpu-d3-igpu"),
                cfg.d3_sleep_mode == D3SleepMode::ShowIgpu,
                fl!("settings-top-bar-gpu-d3-igpu-desc"),
                {
                    let mut next = cfg.clone();
                    next.d3_sleep_mode = D3SleepMode::ShowIgpu;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Gpu(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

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
        .push(
            chip_button(
                fl!("settings-top-bar-toggle-percent"),
                cfg.display_mode == MemoryDisplayMode::Percent,
                fl!("settings-top-bar-mem-percent-desc"),
                {
                    let mut next = cfg.clone();
                    next.display_mode = MemoryDisplayMode::Percent;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-mem-used"),
                cfg.display_mode == MemoryDisplayMode::UsedAmount,
                fl!("settings-top-bar-mem-used-desc"),
                {
                    let mut next = cfg.clone();
                    next.display_mode = MemoryDisplayMode::UsedAmount;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-mem-used-total"),
                cfg.display_mode == MemoryDisplayMode::UsedOfTotal,
                fl!("settings-top-bar-mem-used-total-desc"),
                {
                    let mut next = cfg.clone();
                    next.display_mode = MemoryDisplayMode::UsedOfTotal;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let modes_row2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-mem-available"),
                cfg.display_mode == MemoryDisplayMode::AvailableAmount,
                fl!("settings-top-bar-mem-available-desc"),
                {
                    let mut next = cfg.clone();
                    next.display_mode = MemoryDisplayMode::AvailableAmount;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-mem-text-off"),
                cfg.display_mode == MemoryDisplayMode::Off,
                fl!("settings-top-bar-mem-text-off-desc"),
                {
                    let mut next = cfg.clone();
                    next.display_mode = MemoryDisplayMode::Off;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let toggles = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-mem-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-mem-swap"),
                cfg.show_swap,
                fl!("settings-top-bar-mem-swap-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_swap = !cfg.show_swap;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-mem-zram"),
                cfg.show_zram,
                fl!("settings-top-bar-mem-zram-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_zram = !cfg.show_zram;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-mem-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Memory(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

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
        .push(
            chip_button(
                fl!("settings-top-bar-fan-fastest"),
                cfg.target == FanSensorTarget::MaxFan,
                fl!("settings-top-bar-fan-fastest-desc"),
                {
                    let mut next = cfg.clone();
                    next.target = FanSensorTarget::MaxFan;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-fan-all"),
                cfg.target == FanSensorTarget::AllFans,
                fl!("settings-top-bar-fan-all-desc"),
                {
                    let mut next = cfg.clone();
                    next.target = FanSensorTarget::AllFans;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-fan-pick-sensor"),
                specific_active && ctx.state.show_add_sensor_picker,
                fl!("settings-top-bar-fan-pick-sensor-desc"),
                SettingsMessage::ToggleAddSensorPicker,
            )
            .width(Length::FillPortion(1)),
        );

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

    let toggles = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-fan-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-fan-pwm"),
                cfg.show_pwm_percent,
                fl!("settings-top-bar-fan-pwm-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_pwm_percent = !cfg.show_pwm_percent;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-fan-hide-zero"),
                cfg.hide_when_zero,
                fl!("settings-top-bar-fan-hide-zero-desc"),
                {
                    let mut next = cfg.clone();
                    next.hide_when_zero = !cfg.hide_when_zero;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-fan-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::FanSensor(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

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
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-storage-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-storage-read"),
                cfg.show_read,
                fl!("settings-top-bar-storage-read-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_read = !cfg.show_read;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-storage-write"),
                cfg.show_write,
                fl!("settings-top-bar-storage-write-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_write = !cfg.show_write;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-storage-mount-pct"),
                cfg.show_mount_usage,
                fl!("settings-top-bar-storage-mount-pct-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_mount_usage = !cfg.show_mount_usage;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let stack_row = widget::row::with_capacity(1).width(Length::Fill).push(
        toggle_chip(
            fl!("settings-top-bar-storage-stack"),
            cfg.stacked_two_line,
            fl!("settings-top-bar-storage-stack-desc"),
            {
                let mut next = cfg.clone();
                next.stacked_two_line = !cfg.stacked_two_line;
                SettingsMessage::UpdateItem(idx, TopBarItem::Storage(next))
            },
        )
        .width(Length::FillPortion(1)),
    );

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
        for disk in snap.storage.disks.iter().take(3) {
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
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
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
            )
            .width(Length::FillPortion(1)),
        );

    let toggles1 = widget::row::with_capacity(4)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-net-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-net-down"),
                cfg.show_down,
                fl!("settings-top-bar-net-down-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_down = !cfg.show_down;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-net-up"),
                cfg.show_up,
                fl!("settings-top-bar-net-up-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_up = !cfg.show_up;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-net-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let wifi_row = widget::row::with_capacity(1).width(Length::Fill).push(
        toggle_chip(
            fl!("settings-top-bar-net-wifi"),
            cfg.show_wifi_signal,
            fl!("settings-top-bar-net-wifi-desc"),
            {
                let mut next = cfg.clone();
                next.show_wifi_signal = !cfg.show_wifi_signal;
                SettingsMessage::UpdateItem(idx, TopBarItem::Network(next))
            },
        )
        .width(Length::FillPortion(1)),
    );

    let auto_hide_kbs = cfg.effective_auto_hide_below_kbs();
    let auto_hide_enabled = auto_hide_kbs.is_some();
    let auto_hide_header = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(widget::text::caption(fl!("settings-top-bar-net-auto-hide")).size(11.0))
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
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-icon"),
                cfg.show_icon,
                fl!("settings-top-bar-battery-icon-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_icon = !cfg.show_icon;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-percent"),
                cfg.show_percent,
                fl!("settings-top-bar-battery-percent-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_percent = !cfg.show_percent;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-power"),
                cfg.show_watts,
                fl!("settings-top-bar-battery-power-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_watts = !cfg.show_watts;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-battery-eta"),
                cfg.show_time_remaining,
                fl!("settings-top-bar-battery-eta-desc"),
                {
                    let mut next = cfg.clone();
                    next.show_time_remaining = !cfg.show_time_remaining;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

    let toggles2 = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            toggle_chip(
                fl!("settings-top-bar-battery-hide-full"),
                cfg.hide_when_full_on_ac,
                fl!("settings-top-bar-battery-hide-full-desc"),
                {
                    let mut next = cfg.clone();
                    next.hide_when_full_on_ac = !cfg.hide_when_full_on_ac;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            toggle_chip(
                fl!("settings-top-bar-toggle-two-line-stack"),
                cfg.stacked_two_line,
                fl!("settings-top-bar-battery-stack-desc"),
                {
                    let mut next = cfg.clone();
                    next.stacked_two_line = !cfg.stacked_two_line;
                    SettingsMessage::UpdateItem(idx, TopBarItem::Battery(next))
                },
            )
            .width(Length::FillPortion(1)),
        );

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
        .push(
            chip_button(
                fl!("settings-top-bar-sep-pipe"),
                style == SeparatorStyle::Pipe,
                fl!("settings-top-bar-sep-pipe-desc"),
                SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Pipe)),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-sep-dot"),
                style == SeparatorStyle::Dot,
                fl!("settings-top-bar-sep-dot-desc"),
                SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Dot)),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-sep-gap"),
                style == SeparatorStyle::Gap,
                fl!("settings-top-bar-sep-gap-desc"),
                SettingsMessage::UpdateItem(idx, TopBarItem::Separator(SeparatorStyle::Gap)),
            )
            .width(Length::FillPortion(1)),
        );

    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(muted_caption(fl!("settings-top-bar-sep-style"), secondary))
        .push(row)
        .into()
}

// ============================================================================
// Card 4: Global Panel Controls
// ============================================================================

#[allow(clippy::too_many_lines)]
fn render_global_controls_card<'a>(
    ctx: &SettingsContext<'a>,
    accent: Rgba8,
    secondary: Rgba8,
) -> Element<'a, SettingsMessage> {
    let top_bar = &ctx.config.top_bar;

    let container_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-container-unified"),
                top_bar.container_style == PillContainerStyle::Unified,
                fl!("settings-top-bar-container-unified-desc"),
                SettingsMessage::SetContainerStyle(PillContainerStyle::Unified),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-container-individual"),
                top_bar.container_style == PillContainerStyle::Individual,
                fl!("settings-top-bar-container-individual-desc"),
                SettingsMessage::SetContainerStyle(PillContainerStyle::Individual),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-container-borderless"),
                top_bar.container_style == PillContainerStyle::Borderless,
                fl!("settings-top-bar-container-borderless-desc"),
                SettingsMessage::SetContainerStyle(PillContainerStyle::Borderless),
            )
            .width(Length::FillPortion(1)),
        );

    let radius_val = top_bar.effective_pill_radius();
    let radius_slider_val = radius_val.clamp(0.0, MAX_UI_RADIUS_PX);
    let radius_row = widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::text::caption(fl!("settings-top-bar-corner-radius")).size(11.0))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(fl!(
                        "settings-top-bar-px",
                        value = format!("{radius_val:.0}")
                    ))
                    .size(11.0)
                    .font(font::mono())
                    .wrapping(Wrapping::None),
                ),
        )
        .push(
            widget::slider(
                0.0..=MAX_UI_RADIUS_PX,
                radius_slider_val,
                SettingsMessage::SetPillRadius,
            )
            .step(1.0_f32)
            .width(Length::Fill),
        );

    let pad_val = top_bar.effective_pill_padding();
    let pad_slider_val = pad_val.min(MAX_UI_PADDING_PX);
    let padding_row = widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::text::caption(fl!("settings-top-bar-pill-padding")).size(11.0))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(fl!("settings-top-bar-px", value = pad_val))
                        .size(11.0)
                        .font(font::mono())
                        .wrapping(Wrapping::None),
                ),
        )
        .push(
            widget::slider(
                0..=MAX_UI_PADDING_PX,
                pad_slider_val,
                SettingsMessage::SetPillPadding,
            )
            .step(1_u16)
            .width(Length::Fill),
        );

    let font_row = widget::row::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-font-compact"),
                top_bar.font_scale == FontScale::Compact,
                fl!("settings-top-bar-font-compact-desc"),
                SettingsMessage::SetFontScale(FontScale::Compact),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-font-default"),
                top_bar.font_scale == FontScale::Default,
                fl!("settings-top-bar-font-default-desc"),
                SettingsMessage::SetFontScale(FontScale::Default),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-font-large"),
                top_bar.font_scale == FontScale::Large,
                fl!("settings-top-bar-font-large-desc"),
                SettingsMessage::SetFontScale(FontScale::Large),
            )
            .width(Length::FillPortion(1)),
        );

    let is_jump_to_tab = matches!(ctx.config.click_behavior, ClickBehavior::JumpToTab(_));
    let jump_target = match ctx.config.click_behavior {
        ClickBehavior::OpenOverview => ClickBehavior::JumpToTab(TabId::Overview),
        ClickBehavior::JumpToTab(tab) => ClickBehavior::JumpToTab(tab),
    };
    let click_row = widget::row::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            chip_button(
                fl!("settings-top-bar-click-overview"),
                !is_jump_to_tab,
                fl!("settings-top-bar-click-overview-desc"),
                SettingsMessage::SetClickBehavior(ClickBehavior::OpenOverview),
            )
            .width(Length::FillPortion(1)),
        )
        .push(
            chip_button(
                fl!("settings-top-bar-click-jump"),
                is_jump_to_tab,
                fl!("settings-top-bar-click-jump-desc"),
                SettingsMessage::SetClickBehavior(jump_target),
            )
            .width(Length::FillPortion(1)),
        );

    let click_hint = if is_jump_to_tab {
        fl!("settings-top-bar-click-jump-hint")
    } else {
        fl!("settings-top-bar-click-overview-hint")
    };

    let body = widget::column::with_capacity(10)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Pulse,
            accent,
            fl!("settings-top-bar-global-title"),
            None,
        ))
        .push(muted_caption(
            fl!("settings-top-bar-container-style"),
            secondary,
        ))
        .push(container_row)
        .push(radius_row)
        .push(padding_row)
        .push(muted_caption(fl!("settings-top-bar-font-scale"), secondary))
        .push(font_row)
        .push(muted_caption(
            fl!("settings-top-bar-click-behavior"),
            secondary,
        ))
        .push(click_row)
        .push(muted_caption(click_hint, secondary));

    bento_card(body).into()
}

// ============================================================================
// Reusable Frosted-Glass Sub-Widgets
// ============================================================================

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
            row = row.push(
                chip_button(
                    label.clone(),
                    current == vis,
                    fl!("settings-top-bar-visual-set-desc", style = label),
                    on_pick(vis),
                )
                .width(Length::FillPortion(1)),
            );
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

fn toggle_chip<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> widget::Button<'a, SettingsMessage> {
    chip_button(label, active, a11y_desc, on_press)
}

fn chip_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> widget::Button<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::container(
            widget::text::caption(text.clone())
                .size(10.5)
                .font(if active {
                    font::semibold()
                } else {
                    font::default()
                })
                .wrapping(Wrapping::None),
        )
        .width(Length::Shrink)
        .align_x(cosmic::iced::alignment::Horizontal::Center),
    )
    .name(text)
    .description(a11y_desc.into())
    .selected(active)
    .padding(Padding::from([3, 7]))
    .on_press(on_press)
    .class(chip_button_class(active))
}

fn small_icon_button<'a>(
    glyph: &'static str,
    enabled: bool,
    danger: bool,
    a11y_desc: impl Into<String>,
    on_press: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let mut btn = widget::button::custom(
        widget::text::caption(glyph)
            .size(11.0)
            .font(font::semibold())
            .wrapping(Wrapping::None),
    )
    .name(glyph)
    .description(a11y_desc.into())
    .padding(Padding::from([3, 6]))
    .class(small_action_button_class(danger));

    if enabled {
        btn = btn.on_press(on_press);
    }
    btn.into()
}

fn nested_panel<'a>(
    content: impl Into<Element<'a, SettingsMessage>>,
    highlighted: bool,
) -> Element<'a, SettingsMessage> {
    widget::container(content)
        .padding(Padding::from([6, 8]))
        .width(Length::Fill)
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            let bg_layer = cosmic.background(theme.transparent);
            let base = Color::from(bg_layer.component.base);
            let fill = if theme.transparent {
                Color {
                    a: base.a.min(if highlighted { 0.44 } else { 0.30 }),
                    ..base
                }
            } else {
                base.scale_alpha(if highlighted { 0.72 } else { 0.50 })
            };
            let border = if highlighted {
                Color::from(cosmic.accent.base).scale_alpha(0.60)
            } else if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(0.38)
            };
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(fill)),
                text_color: Some(bg_layer.on.into()),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_xs.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn chip_button_class(active: bool) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();

        if active {
            s.background = Some(Background::Color(cosmic.accent.base.into()));
            s.text_color = Some(cosmic.accent.on.into());
            s.icon_color = Some(cosmic.accent.on.into());
            s.border_width = if focused { 1.5 } else { 1.0 };
            s.border_color = if focused {
                Color::from(cosmic.accent.on)
            } else {
                Color::from(cosmic.accent.base)
            };
        } else {
            let fill = if pressed {
                Color::from(comp.pressed)
            } else if hovered {
                Color::from(comp.hover)
            } else if theme.transparent {
                let base = Color::from(comp.base);
                Color {
                    a: base.a.min(0.48),
                    ..base
                }
            } else {
                Color::from(comp.base).scale_alpha(0.75)
            };
            let border = if focused {
                Color::from(cosmic.accent.base)
            } else if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(if hovered { 0.80 } else { 0.45 })
            };
            s.background = Some(Background::Color(fill));
            s.text_color = Some(comp.on.into());
            s.icon_color = Some(comp.on.into());
            s.border_width = if focused { 1.5 } else { 1.0 };
            s.border_color = border;
        }
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| {
            let mut style = make_style(false, theme, false, false);
            if let Some(c) = style.text_color {
                style.text_color = Some(c.scale_alpha(0.45));
            }
            style
        }),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

fn small_action_button_class(danger: bool) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let fill = if danger && (hovered || pressed) {
            Color::from(cosmic.destructive.base).scale_alpha(if pressed { 0.35 } else { 0.22 })
        } else if pressed {
            Color::from(comp.pressed)
        } else if hovered {
            Color::from(comp.hover)
        } else if theme.transparent {
            let base = Color::from(comp.base);
            Color {
                a: base.a.min(0.40),
                ..base
            }
        } else {
            Color::from(comp.base).scale_alpha(0.65)
        };

        let text_color = if danger && (hovered || pressed) {
            Color::from(cosmic.destructive.base)
        } else {
            Color::from(comp.on)
        };

        let border = if focused {
            Color::from(cosmic.accent.base)
        } else if danger && (hovered || pressed) {
            Color::from(cosmic.destructive.base).scale_alpha(0.65)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            Color::from(bg_layer.divider).scale_alpha(0.40)
        };

        let mut s = widget::button::Style::new();
        s.background = Some(Background::Color(fill));
        s.text_color = Some(text_color);
        s.icon_color = Some(text_color);
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = border;
        s
    };

    theme::Button::Custom {
        active: Box::new(move |focused, theme| make_style(focused, theme, false, false)),
        disabled: Box::new(move |theme| {
            let mut style = make_style(false, theme, false, false);
            if let Some(c) = style.text_color {
                style.text_color = Some(c.scale_alpha(0.30));
            }
            style
        }),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

#[cfg(test)]
mod tests {
    use cosmic::iced::widget::canvas;
    use pulse_config::ThemeContext;
    use pulse_telemetry::{
        HwmonBusClass, HwmonChip, HwmonSensor, SensorId, SensorKind, SystemSnapshot,
    };

    use super::*;
    use crate::model::PanelFrame;
    use crate::views::settings::SettingsState;

    #[test]
    fn matching_layout_preset_detects_all_five_presets_and_custom() {
        let mut cfg = PulseConfig::default();
        for preset in LayoutPreset::ALL {
            cfg.top_bar.apply_preset(preset);
            assert_eq!(matching_layout_preset(&cfg.top_bar), Some(preset));
        }

        // Mutating container style or toggling an item off yields Custom (`None`).
        cfg.top_bar.apply_preset(LayoutPreset::PerformancePro);
        cfg.top_bar.items[0].set_enabled(false);
        assert_eq!(matching_layout_preset(&cfg.top_bar), None);
    }

    #[test]
    fn count_enabled_pills_ignores_separators() {
        let mut cfg = PulseConfig::default();
        cfg.top_bar.apply_preset(LayoutPreset::Minimalist);
        assert_eq!(count_enabled_pills(&cfg.top_bar.items), (2, 2));

        cfg.top_bar.items[0].set_enabled(false);
        assert_eq!(count_enabled_pills(&cfg.top_bar.items), (1, 2));
    }

    #[test]
    fn collect_hwmon_sensor_options_filters_hidden_resolves_aliases_and_marks_pinned() {
        let mut cfg = PulseConfig::default();
        let dimm_id = SensorId {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            kind: SensorKind::Temperature,
            channel: 1,
        };
        let hidden_id = SensorId {
            chip_name: String::from("acpitz"),
            device_id: String::from("acpitz.0"),
            kind: SensorKind::Temperature,
            channel: 1,
        };
        let dimm_key = dimm_id.canonical_key();
        let hidden_key = hidden_id.canonical_key();

        cfg.sensor_aliases
            .insert(dimm_key.clone(), String::from("DDR5 Slot A"));
        cfg.hidden_sensors.insert(hidden_key.clone());
        cfg.top_bar
            .items
            .push(TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(dimm_key.clone()),
                label: Some(String::from("DIMM")),
                ..FanSensorPillConfig::default()
            }));

        let mut snap = SystemSnapshot::default();
        snap.hwmon.chips.push(HwmonChip {
            hwmon_dir: String::from("hwmon3"),
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            device_path: None,
            bus_class: HwmonBusClass::SlowBus,
            sensors: vec![
                HwmonSensor {
                    id: dimm_id,
                    label: String::from("temp1"),
                    value: 41.5,
                    min: None,
                    max: Some(85.0),
                    crit: Some(95.0),
                    fault: false,
                },
                HwmonSensor {
                    id: hidden_id,
                    label: String::from("temp1"),
                    value: 35.0,
                    min: None,
                    max: None,
                    crit: None,
                    fault: false,
                },
            ],
        });

        let options = collect_hwmon_sensor_options(Some(&snap), &cfg);
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].canonical_key, dimm_key);
        assert_eq!(options[0].friendly_label, "DDR5 Slot A");
        assert!(options[0].already_added);
        assert_eq!(options[0].reading_text, "41.5°C");
    }

    #[test]
    fn item_subtitle_and_title_cover_all_variants() {
        let mut cfg = PulseConfig::default();
        cfg.sensor_aliases.insert(
            String::from("nvme/nvme0/temp1"),
            String::from("OS SSD Temp"),
        );

        let items = [
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Gpu(GpuPillConfig::default()),
            TopBarItem::Memory(MemoryPillConfig::default()),
            TopBarItem::FanSensor(FanSensorPillConfig {
                target: FanSensorTarget::SpecificSensor(String::from("nvme/nvme0/temp1")),
                ..FanSensorPillConfig::default()
            }),
            TopBarItem::Storage(StoragePillConfig::default()),
            TopBarItem::Network(NetworkPillConfig {
                auto_hide_below_kbs: Some(25.0),
                ..NetworkPillConfig::default()
            }),
            TopBarItem::Battery(BatteryPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Pipe),
        ];

        for item in &items {
            assert_ne!(item_title(item, &cfg), "");
            assert_ne!(item_subtitle(item, &cfg), "");
        }
        assert!(item_title(&items[3], &cfg).contains("OS SSD Temp"));
        assert!(item_subtitle(&items[5], &cfg).contains("Hide <25K"));
    }

    #[test]
    fn view_renders_with_all_pickers_and_expanded_editors_without_panicking() {
        let mut cfg = PulseConfig::default();
        cfg.top_bar.apply_preset(LayoutPreset::PowerBar);
        cfg.top_bar
            .items
            .push(TopBarItem::FanSensor(FanSensorPillConfig::default()));

        let snap = SystemSnapshot::default();
        let panel_frame = PanelFrame::default();
        let caches: Vec<canvas::Cache> = (0..cfg.top_bar.items.len())
            .map(|_| canvas::Cache::new())
            .collect();

        for idx in 0..cfg.top_bar.items.len() {
            let state = SettingsState {
                active_tab: SettingsTab::TopBar,
                expanded_module_idx: Some(idx),
                show_add_module_picker: true,
                show_add_sensor_picker: true,
                ..SettingsState::default()
            };
            let ctx = SettingsContext {
                config: &cfg,
                snapshot: Some(&snap),
                history_60s: &[],
                panel_frame: &panel_frame,
                visual_caches: &caches,
                panel_theme_ctx: ThemeContext::cosmic_dark(),
                popup_theme_ctx: ThemeContext::cosmic_dark(),
                state: &state,
                in_flatpak: false,
            };
            let _el = view(&ctx);
        }
    }

    #[test]
    fn view_handles_empty_items_and_missing_snapshot_gracefully() {
        let mut cfg = PulseConfig::default();
        cfg.top_bar.items.clear();
        let panel_frame = PanelFrame::default();
        let state = SettingsState {
            active_tab: SettingsTab::TopBar,
            expanded_module_idx: None,
            show_add_module_picker: true,
            show_add_sensor_picker: true,
            ..SettingsState::default()
        };
        let ctx = SettingsContext {
            config: &cfg,
            snapshot: None,
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: ThemeContext::cosmic_light(),
            popup_theme_ctx: ThemeContext::cosmic_light(),
            state: &state,
            in_flatpak: true,
        };
        assert_eq!(count_enabled_pills(&cfg.top_bar.items), (0, 0));
        assert_eq!(
            collect_hwmon_sensor_options(ctx.snapshot, ctx.config),
            Vec::<HwmonSensorOption>::new()
        );
        let _el = view(&ctx);
    }

    #[test]
    fn truncate_chars_and_optional_text_handle_utf8_boundaries() {
        assert_eq!(truncate_chars("CPU Temp °C", 20), "CPU Temp °C");
        assert_eq!(truncate_chars("café-sensor°C", 6), "café-…");
        assert_eq!(truncate_chars("anything", 0), "");
        assert_eq!(optional_text_from_input(String::new()), None);
        assert_eq!(
            optional_text_from_input(String::from("CPU")),
            Some(String::from("CPU"))
        );
    }
}

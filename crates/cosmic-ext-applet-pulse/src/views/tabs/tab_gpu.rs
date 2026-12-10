// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Detailed GPU telemetry tab (NVIDIA `NVML` with `RTD3` `D3cold` guard + Intel/AMD `DRM` &
//! opt-in same-UID `/proc/<pid>/fdinfo` engine utilization).

use std::collections::HashMap;

use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertSeverity, ColorSpec, MetricThresholdInput, ModuleId, PulseConfig, ResolvedModuleColors,
    Rgba8, SizeStandard,
};
use pulse_telemetry::{
    DrmEngineUsage, DrmGpuSnapshot, DrmGtFreq, GpuPowerState, GpuVendor, HistoryPoint,
    NvidiaGpuSnapshot, SystemSnapshot,
};

use crate::applet::Message;
use crate::fl;
use crate::format::{fmt_fan_rpm, fmt_percent, fmt_temp, fmt_used_of_total, fmt_watts};
use crate::icons::PulseIcon;
use crate::sandbox::flatpak_banner;
use crate::views::tabs::{
    TabContext, empty_state_card, filter_pill_button, kv_row, mono_text, section_card,
    section_card_with_accent, section_header, tab_scroll, truncate_ellipsis,
};
use crate::widgets::charts::{
    AreaSparklineConfig, SparklineSeries, ThinProgressBarConfig, area_sparkline, thin_progress_bar,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

/// Maximum characters preserved in the GPU detail card title (`392 px` inner card width).
const MAX_GPU_TITLE_CHARS: usize = 36;

/// Maximum characters preserved in a per-GPU selector pill label.
const MAX_GPU_PILL_CHARS: usize = 22;

/// VRAM usage ratio at which the progress bar switches to warning tint.
const VRAM_WARN_RATIO: f32 = 0.80;

/// VRAM usage ratio at which the progress bar switches to critical tint.
const VRAM_CRIT_RATIO: f32 = 0.92;

/// Power draw ratio (vs. power limit) at which the power bar switches to warning tint.
const POWER_WARN_RATIO: f32 = 0.85;

/// Power draw ratio (vs. power limit) at which the power bar switches to critical tint.
const POWER_CRIT_RATIO: f32 = 0.98;

/// NVML `nvmlClocksThrottleReasonGpuIdle` bitmask (idle state, not active throttling).
const NVML_THROTTLE_GPU_IDLE: u64 = 0x0000_0000_0000_0001;
/// NVML `nvmlClocksThrottleReasonApplicationsClocksSetting` bitmask.
const NVML_THROTTLE_APP_CLOCKS: u64 = 0x0000_0000_0000_0002;
/// NVML `nvmlClocksThrottleReasonSwPowerCap` bitmask.
const NVML_THROTTLE_SW_POWER_CAP: u64 = 0x0000_0000_0000_0004;
/// NVML `nvmlClocksThrottleReasonHwSlowdown` bitmask.
const NVML_THROTTLE_HW_SLOWDOWN: u64 = 0x0000_0000_0000_0008;
/// NVML `nvmlClocksThrottleReasonSyncBoost` bitmask.
const NVML_THROTTLE_SYNC_BOOST: u64 = 0x0000_0000_0000_0010;
/// NVML `nvmlClocksThrottleReasonSwThermalSlowdown` bitmask.
const NVML_THROTTLE_SW_THERMAL: u64 = 0x0000_0000_0000_0020;
/// NVML `nvmlClocksThrottleReasonHwThermalSlowdown` bitmask.
const NVML_THROTTLE_HW_THERMAL: u64 = 0x0000_0000_0000_0040;
/// NVML `nvmlClocksThrottleReasonHwPowerBrakeSlowdown` bitmask.
const NVML_THROTTLE_HW_POWER_BRAKE: u64 = 0x0000_0000_0000_0080;
/// NVML `nvmlClocksThrottleReasonDisplayClockSetting` bitmask.
const NVML_THROTTLE_DISPLAY_CLOCK: u64 = 0x0000_0000_0000_0100;

/// Hardware slowdown / thermal / power-brake bitmask warranting critical severity.
const NVML_THROTTLE_CRITICAL_MASK: u64 =
    NVML_THROTTLE_HW_SLOWDOWN | NVML_THROTTLE_HW_THERMAL | NVML_THROTTLE_HW_POWER_BRAKE;

// ============================================================================
// Pure View Model Types
// ============================================================================

/// Selectable GPU pill item rendered in the top per-GPU selector strip.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GpuSelectorItem {
    key: String,
    label: String,
    a11y_description: String,
    selected: bool,
    power_state: GpuPowerState,
}

/// Borrowed reference to a discovered NVIDIA or DRM GPU entry.
#[derive(Debug, Clone, Copy)]
enum GpuRef<'a> {
    Nvidia(&'a NvidiaGpuSnapshot),
    Drm(&'a DrmGpuSnapshot),
}

/// Threshold-aware resolved colors computed from `ctx.module_colors(ModuleId::Gpu, ...)`.
#[derive(Debug, Clone, Copy)]
struct EvaluatedGpuColors {
    resolved: ResolvedModuleColors,
    icon: Rgba8,
    stroke: Rgba8,
    util_text: Rgba8,
    temp_badge: Rgba8,
    accent_border: Option<Rgba8>,
}

/// Decoded non-idle NVML clock throttling state.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ThrottleIndicator {
    severity: AlertSeverity,
    color: Rgba8,
    summary: String,
}

/// Visual parameters for a single-segment `thin_progress_bar`.
#[derive(Debug, Clone, PartialEq)]
struct BarSectionModel {
    summary_right: String,
    ratio: f32,
    fill_color: Rgba8,
    track_color: Rgba8,
}

/// Dedicated VRAM (or GTT fallback) breakdown section model.
#[derive(Debug, Clone, PartialEq)]
struct VramBreakdownModel {
    title: String,
    bar: BarSectionModel,
    used_text: String,
    free_text: String,
    total_text: String,
    gtt_summary: Option<String>,
    memory_util_text: Option<String>,
}

/// NVIDIA power draw, power limit bar, thermal, and optional fan section model.
#[derive(Debug, Clone, PartialEq)]
struct PowerSectionModel {
    summary_right: String,
    draw_text: String,
    limit_text: Option<String>,
    bar: Option<BarSectionModel>,
    unavailable_note: Option<String>,
    die_temp_text: String,
    hotspot_temp_text: Option<String>,
    fan_speed_text: Option<String>,
}

/// Pure view model for an active (`D0` / `Unknown`) NVIDIA GPU.
#[derive(Debug, Clone, PartialEq)]
struct ActiveNvidiaModel {
    title: String,
    metadata_subtitle: String,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    pstate_badge: Option<(String, Rgba8)>,
    temp_badge: (String, Rgba8),
    util_text: String,
    util_color: Rgba8,
    memory_util_inline: Option<String>,
    throttle: Option<ThrottleIndicator>,
    sparkline: Option<(SparklineSeries, AreaSparklineConfig)>,
    vram: Option<VramBreakdownModel>,
    power: PowerSectionModel,
    graphics_clock_text: String,
    memory_clock_text: String,
    sm_clock_text: Option<String>,
    pcie_tx_text: String,
    pcie_rx_text: String,
    encoder_util_text: String,
    decoder_util_text: String,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Single Tier-2 `/proc/<pid>/fdinfo` DRM engine utilization row.
#[derive(Debug, Clone, PartialEq)]
struct FdinfoEngineRow {
    label: String,
    busy_percent: f32,
    busy_text: String,
    fill_color: Rgba8,
}

/// State of the Tier-2 same-UID `fdinfo` engine utilization section on active DRM GPUs.
#[derive(Debug, Clone, PartialEq)]
enum FdinfoState {
    /// Pulse is inside a Flatpak sandbox where host `/proc/<pid>/fdinfo` is isolated.
    FlatpakIsolated,
    /// Native host with opt-in `enable_gpu_fdinfo` disabled.
    DisabledOptIn,
    /// Native host with `enable_gpu_fdinfo` enabled, but zero active DRM clients reported.
    EnabledIdle,
    /// Native host with `enable_gpu_fdinfo` enabled and per-engine utilization samples.
    EnabledEngines(Vec<FdinfoEngineRow>),
}

/// Pure view model for an active (`D0` / `Unknown`) Intel/AMD/other DRM GPU.
#[derive(Debug, Clone, PartialEq)]
struct ActiveDrmModel {
    title: String,
    metadata_subtitle: String,
    icon_color: Rgba8,
    accent_border: Option<Rgba8>,
    driver_badge: Option<(String, Rgba8)>,
    temp_badge: Option<(String, Rgba8)>,
    hero_value: String,
    hero_label: String,
    hero_color: Rgba8,
    hero_secondary: Option<String>,
    sparkline: Option<(SparklineSeries, AreaSparklineConfig)>,
    clock_rows: Vec<(String, String)>,
    sensor_rows: Vec<(String, String)>,
    metadata_rows: Vec<(String, String)>,
    vram: Option<VramBreakdownModel>,
    fdinfo_enabled: bool,
    fdinfo_state: FdinfoState,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Safe cached-identity-only view model for a `SuspendedD3` or `Transitioning` GPU.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SleepingGpuModel {
    title: String,
    badge_label: String,
    badge_color: Rgba8,
    status_headline: String,
    status_code: String,
    accent_border: Option<Rgba8>,
    icon_color: Rgba8,
    explanation: String,
    identity_rows: Vec<(String, String)>,
    primary_text: Rgba8,
    secondary_text: Rgba8,
}

/// Active display body for the GPU detail tab.
#[derive(Debug, Clone, PartialEq)]
enum GpuDetailBody {
    Empty {
        icon_color: Rgba8,
        secondary_text: Rgba8,
    },
    Sleeping(SleepingGpuModel),
    ActiveNvidia(Box<ActiveNvidiaModel>),
    ActiveDrm(Box<ActiveDrmModel>),
}

/// Complete, pure, unit-testable view model for `TabId::Gpu`.
#[derive(Debug, Clone, PartialEq)]
struct GpuTabModel {
    selectors: Vec<GpuSelectorItem>,
    selected_key: Option<String>,
    body: GpuDetailBody,
}

// ============================================================================
// Public Entry Point
// ============================================================================

/// Renders the detailed GPU telemetry tab (`TabId::Gpu`).
pub(crate) fn view<'a>(ctx: &TabContext<'a>) -> Element<'a, Message> {
    let model = build_gpu_tab_model(ctx);

    let mut col = widget::column::with_capacity(6)
        .spacing(8)
        .width(Length::Fill);

    if !model.selectors.is_empty() {
        col = col.push(render_gpu_selector_strip(&model.selectors));
    }

    match model.body {
        GpuDetailBody::Empty {
            icon_color,
            secondary_text,
        } => {
            col = col.push(empty_state_card(
                PulseIcon::Gpu,
                icon_color,
                fl!("tab-gpu-empty-title"),
                fl!("tab-gpu-empty-subtitle"),
                secondary_text,
            ));
        }
        GpuDetailBody::Sleeping(sleeping) => {
            col = col.push(render_sleeping_gpu_card(&sleeping));
        }
        GpuDetailBody::ActiveNvidia(nv) => {
            col = col.push(render_nvidia_hero_card(&nv, ctx));
            if let Some(ref vram) = nv.vram {
                col = col.push(render_vram_card(
                    vram,
                    nv.icon_color,
                    nv.primary_text,
                    nv.secondary_text,
                    &ctx.ui_state.caches.gpu_vram_bar,
                ));
            }
            col = col.push(render_nvidia_power_card(&nv, ctx));
            col = col.push(render_nvidia_clocks_pcie_card(&nv));
        }
        GpuDetailBody::ActiveDrm(drm) => {
            col = col.push(render_drm_hero_card(&drm, ctx));
            if let Some(ref vram) = drm.vram {
                col = col.push(render_vram_card(
                    vram,
                    drm.icon_color,
                    drm.primary_text,
                    drm.secondary_text,
                    &ctx.ui_state.caches.gpu_vram_bar,
                ));
            }
            col = col.push(render_drm_clocks_card(&drm));
            col = col.push(render_drm_fdinfo_card(&drm, ctx));
        }
    }

    tab_scroll(col)
}

// ============================================================================
// Rendering Helpers (Frosted-Glass-Safe COSMIC UI)
// ============================================================================

fn render_gpu_selector_strip<'a>(items: &[GpuSelectorItem]) -> Element<'a, Message> {
    let pills: Vec<Element<'a, Message>> = items
        .iter()
        .map(|item| {
            filter_pill_button(
                item.label.clone(),
                item.selected,
                item.a11y_description.clone(),
                Message::SelectGpu(item.key.clone()),
            )
        })
        .collect();

    widget::flex_row(pills)
        .column_spacing(6)
        .row_spacing(6)
        .width(Length::Fill)
        .into()
}

fn render_sleeping_gpu_card<'a>(model: &SleepingGpuModel) -> Element<'a, Message> {
    let badge = status_badge(model.badge_label.clone(), model.badge_color);
    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        Some(badge),
    );

    let status_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::title4(model.status_headline.clone())
                .size(18.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.badge_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(
            model.status_code.clone(),
            11.5,
            model.secondary_text,
        ));

    let note = muted_caption(model.explanation.clone(), model.secondary_text);

    let mut col = widget::column::with_capacity(4 + model.identity_rows.len())
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(status_row)
        .push(note);

    if !model.identity_rows.is_empty() {
        col = col.push(widget::divider::horizontal::default());
        for (label, value) in &model.identity_rows {
            col = col.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    section_card_with_accent(col, model.accent_border)
}

fn render_nvidia_hero_card<'a>(
    model: &ActiveNvidiaModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let mut badges = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4);
    if let Some((ref p_label, p_color)) = model.pstate_badge {
        badges = badges.push(status_badge(p_label.clone(), p_color));
    }
    badges = badges.push(status_badge(model.temp_badge.0.clone(), model.temp_badge.1));

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        Some(badges.into()),
    );

    let mut hero_row = widget::row::with_capacity(4)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::title4(model.util_text.clone())
                .size(24.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.util_color))),
        )
        .push(
            widget::text::caption(fl!("tab-gpu-hero-core"))
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref mem_inline) = model.memory_util_inline {
        hero_row = hero_row.push(mono_text(mem_inline.clone(), 11.5, model.secondary_text));
    }

    let mut content = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if !model.metadata_subtitle.is_empty() {
        content = content.push(single_line_caption(
            model.metadata_subtitle.clone(),
            10.5,
            model.secondary_text,
        ));
    }

    content = content.push(hero_row);

    if let Some(ref throttle) = model.throttle {
        let throttle_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(status_badge(fl!("tab-gpu-badge-throttled"), throttle.color))
            .push(
                widget::text::caption(throttle.summary.clone())
                    .size(10.5)
                    .font(font::semibold())
                    .class(theme::Text::Color(rgba8_to_color(throttle.color))),
            );
        content = content.push(throttle_row);
    }

    if let Some((ref series, ref cfg)) = model.sparkline {
        content = content.push(area_sparkline(
            series,
            cfg,
            &ctx.ui_state.caches.gpu_sparkline,
            Length::Fill,
            42.0,
        ));
    }

    section_card_with_accent(content, model.accent_border)
}

fn render_nvidia_power_card<'a>(
    model: &ActiveNvidiaModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let power = &model.power;
    let icon_color = power
        .bar
        .as_ref()
        .map_or(model.icon_color, |b| b.fill_color);
    let header = section_header(
        PulseIcon::Thermal,
        icon_color,
        fl!("tab-gpu-section-power-cooling"),
        Some(mono_text(
            power.summary_right.clone(),
            11.5,
            model.primary_text,
        )),
    );

    let mut content = widget::column::with_capacity(7)
        .spacing(5)
        .width(Length::Fill)
        .push(header);

    if let Some(ref bar) = power.bar {
        content = content.push(thin_progress_bar(
            ThinProgressBarConfig::simple(bar.ratio, bar.fill_color, bar.track_color),
            &ctx.ui_state.caches.gpu_power_bar,
            Length::Fill,
            6.0,
        ));
    }

    if let Some(ref note) = power.unavailable_note {
        content = content.push(muted_caption(note.clone(), model.secondary_text));
    }

    content = content.push(kv_row(
        fl!("tab-gpu-label-power-draw"),
        power.draw_text.clone(),
        model.secondary_text,
        model.primary_text,
    ));

    if let Some(ref limit) = power.limit_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-power-limit"),
            limit.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    content = content.push(kv_row(
        fl!("tab-gpu-label-die-temp"),
        power.die_temp_text.clone(),
        model.secondary_text,
        model.primary_text,
    ));

    if let Some(ref hotspot) = power.hotspot_temp_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-hotspot-temp"),
            hotspot.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    if let Some(ref fan) = power.fan_speed_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-fan-speed"),
            fan.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    section_card(content)
}

fn render_nvidia_clocks_pcie_card<'a>(model: &ActiveNvidiaModel) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        fl!("tab-gpu-section-clocks-pcie-media"),
        None,
    );

    let mut content = widget::column::with_capacity(11)
        .spacing(5)
        .width(Length::Fill)
        .push(header)
        .push(kv_row(
            fl!("tab-gpu-label-graphics-clock"),
            model.graphics_clock_text.clone(),
            model.secondary_text,
            model.primary_text,
        ))
        .push(kv_row(
            fl!("tab-gpu-label-memory-clock"),
            model.memory_clock_text.clone(),
            model.secondary_text,
            model.primary_text,
        ));

    if let Some(ref sm) = model.sm_clock_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-sm-clock"),
            sm.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    content = content
        .push(widget::divider::horizontal::default())
        .push(kv_row(
            fl!("tab-gpu-label-pcie-tx"),
            model.pcie_tx_text.clone(),
            model.secondary_text,
            model.primary_text,
        ))
        .push(kv_row(
            fl!("tab-gpu-label-pcie-rx"),
            model.pcie_rx_text.clone(),
            model.secondary_text,
            model.primary_text,
        ))
        .push(widget::divider::horizontal::default())
        .push(kv_row(
            fl!("tab-gpu-label-encoder-nvenc"),
            model.encoder_util_text.clone(),
            model.secondary_text,
            model.primary_text,
        ))
        .push(kv_row(
            fl!("tab-gpu-label-decoder-nvdec"),
            model.decoder_util_text.clone(),
            model.secondary_text,
            model.primary_text,
        ));

    section_card(content)
}

fn render_vram_card<'a>(
    vram: &VramBreakdownModel,
    icon_color: Rgba8,
    primary_text: Rgba8,
    secondary_text: Rgba8,
    cache: &'a cosmic::iced::widget::canvas::Cache,
) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Memory,
        icon_color,
        vram.title.clone(),
        Some(mono_text(
            vram.bar.summary_right.clone(),
            11.5,
            primary_text,
        )),
    );

    let stats_row = widget::row::with_capacity(3)
        .spacing(8)
        .width(Length::Fill)
        .push(render_stat_cell(
            fl!("tab-gpu-vram-used"),
            &vram.used_text,
            secondary_text,
            primary_text,
        ))
        .push(render_stat_cell(
            fl!("tab-gpu-vram-free"),
            &vram.free_text,
            secondary_text,
            primary_text,
        ))
        .push(render_stat_cell(
            fl!("tab-gpu-vram-total"),
            &vram.total_text,
            secondary_text,
            primary_text,
        ));

    let mut content = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(thin_progress_bar(
            ThinProgressBarConfig::simple(
                vram.bar.ratio,
                vram.bar.fill_color,
                vram.bar.track_color,
            ),
            cache,
            Length::Fill,
            6.0,
        ))
        .push(stats_row);

    if let Some(ref mem_util) = vram.memory_util_text {
        content = content.push(kv_row(
            fl!("tab-gpu-label-memory-controller"),
            mem_util.clone(),
            secondary_text,
            primary_text,
        ));
    }

    if let Some(ref gtt) = vram.gtt_summary {
        content = content.push(kv_row(
            fl!("tab-gpu-label-gtt-memory"),
            gtt.clone(),
            secondary_text,
            primary_text,
        ));
    }

    section_card(content)
}

fn render_stat_cell<'a>(
    label: impl Into<String>,
    value: &str,
    secondary_text: Rgba8,
    primary_text: Rgba8,
) -> Element<'a, Message> {
    widget::column::with_capacity(2)
        .spacing(1)
        .width(Length::FillPortion(1))
        .push(single_line_caption(label, 10.0, secondary_text))
        .push(mono_text(value.to_owned(), 11.5, primary_text))
        .into()
}

fn render_drm_hero_card<'a>(model: &ActiveDrmModel, ctx: &TabContext<'a>) -> Element<'a, Message> {
    let mut badges = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(4);
    if let Some((ref drv_label, drv_color)) = model.driver_badge {
        badges = badges.push(status_badge(drv_label.clone(), drv_color));
    }
    if let Some((ref temp_label, temp_color)) = model.temp_badge {
        badges = badges.push(status_badge(temp_label.clone(), temp_color));
    }

    let right_accessory =
        (model.driver_badge.is_some() || model.temp_badge.is_some()).then(|| Element::from(badges));

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        model.title.clone(),
        right_accessory,
    );

    let mut hero_row = widget::row::with_capacity(4)
        .align_y(Alignment::End)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::title4(model.hero_value.clone())
                .size(24.0)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.hero_color))),
        )
        .push(
            widget::text::caption(model.hero_label.clone())
                .size(11.0)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(model.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(ref secondary) = model.hero_secondary {
        hero_row = hero_row.push(mono_text(secondary.clone(), 11.5, model.secondary_text));
    }

    let mut content = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    if !model.metadata_subtitle.is_empty() {
        content = content.push(single_line_caption(
            model.metadata_subtitle.clone(),
            10.5,
            model.secondary_text,
        ));
    }

    content = content.push(hero_row);

    if let Some((ref series, ref cfg)) = model.sparkline {
        content = content.push(area_sparkline(
            series,
            cfg,
            &ctx.ui_state.caches.gpu_sparkline,
            Length::Fill,
            40.0,
        ));
    }

    section_card_with_accent(content, model.accent_border)
}

fn render_drm_clocks_card<'a>(model: &ActiveDrmModel) -> Element<'a, Message> {
    let header = section_header(
        PulseIcon::Thermal,
        model.icon_color,
        fl!("tab-gpu-section-clocks-device"),
        None,
    );

    let mut content = widget::column::with_capacity(
        3 + model.clock_rows.len() + model.sensor_rows.len() + model.metadata_rows.len(),
    )
    .spacing(5)
    .width(Length::Fill)
    .push(header);

    for (label, value) in &model.clock_rows {
        content = content.push(kv_row(
            label.clone(),
            value.clone(),
            model.secondary_text,
            model.primary_text,
        ));
    }

    if !model.sensor_rows.is_empty() {
        content = content.push(widget::divider::horizontal::default());
        for (label, value) in &model.sensor_rows {
            content = content.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    if !model.metadata_rows.is_empty() {
        content = content.push(widget::divider::horizontal::default());
        for (label, value) in &model.metadata_rows {
            content = content.push(kv_row(
                label.clone(),
                value.clone(),
                model.secondary_text,
                model.primary_text,
            ));
        }
    }

    section_card(content)
}

fn render_drm_fdinfo_card<'a>(
    model: &ActiveDrmModel,
    ctx: &TabContext<'a>,
) -> Element<'a, Message> {
    let toggle_label = if model.fdinfo_enabled {
        fl!("tab-gpu-fdinfo-on")
    } else {
        fl!("tab-gpu-fdinfo-off")
    };
    let toggle_desc = if model.fdinfo_enabled {
        fl!("tab-gpu-fdinfo-disable-desc")
    } else {
        fl!("tab-gpu-fdinfo-enable-desc")
    };
    let toggle_pill = filter_pill_button(
        toggle_label,
        model.fdinfo_enabled,
        toggle_desc,
        Message::ToggleGpuFdinfo(!model.fdinfo_enabled),
    );

    let header = section_header(
        PulseIcon::Gpu,
        model.icon_color,
        fl!("tab-gpu-section-fdinfo"),
        Some(toggle_pill),
    );

    let mut content = widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(header);

    match &model.fdinfo_state {
        FdinfoState::FlatpakIsolated => {
            let detail = fl!("tab-gpu-flatpak-fdinfo-detail");
            content = content.push(flatpak_banner(
                Some(detail.as_str()),
                &ctx.resolver,
                ctx.config,
            ));
        }
        FdinfoState::DisabledOptIn => {
            content = content.push(muted_caption(
                fl!("tab-gpu-fdinfo-disabled-note"),
                model.secondary_text,
            ));
        }
        FdinfoState::EnabledIdle => {
            content = content.push(muted_caption(
                fl!("tab-gpu-fdinfo-idle"),
                model.secondary_text,
            ));
        }
        FdinfoState::EnabledEngines(engines) => {
            let mut rows = widget::column::with_capacity(engines.len())
                .spacing(6)
                .width(Length::Fill);
            for engine in engines {
                rows = rows.push(render_fdinfo_engine_row(
                    engine,
                    model.primary_text,
                    model.secondary_text,
                ));
            }
            content = content.push(rows);
        }
    }

    section_card(content)
}

fn render_fdinfo_engine_row<'a>(
    engine: &FdinfoEngineRow,
    primary_text: Rgba8,
    secondary_text: Rgba8,
) -> Element<'a, Message> {
    let top = kv_row(
        engine.label.clone(),
        engine.busy_text.clone(),
        secondary_text,
        primary_text,
    );
    let bar = render_inline_ratio_bar(
        (engine.busy_percent / 100.0).clamp(0.0, 1.0),
        engine.fill_color,
        secondary_text,
    );

    widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(top)
        .push(bar)
        .into()
}

/// Renders a lightweight Frosted-Glass-safe horizontal pill bar without requiring a `canvas::Cache`.
fn render_inline_ratio_bar<'a>(
    ratio: f32,
    fill_rgba: Rgba8,
    track_rgba: Rgba8,
) -> Element<'a, Message> {
    let clamped = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let filled_parts = if clamped > 0.002 {
        ((clamped * 1_000.0).round() as u16).clamp(14, 1_000)
    } else {
        0
    };
    let remaining_parts = 1_000_u16.saturating_sub(filled_parts);

    let fill_color = rgba8_to_color(fill_rgba);
    let track_base = rgba8_to_color(track_rgba);
    let track_color = Color {
        a: (track_base.a * 0.24).clamp(0.12, 0.36),
        ..track_base
    };

    let mut inner = widget::row::with_capacity(2)
        .width(Length::Fill)
        .height(Length::Fixed(5.0));

    if filled_parts > 0 {
        let filled = widget::container(widget::space::horizontal().width(Length::Fill))
            .width(Length::FillPortion(filled_parts))
            .height(Length::Fixed(5.0))
            .class(theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(Background::Color(fill_color)),
                    border: Border {
                        radius: 2.5.into(),
                        ..Default::default()
                    },
                    snap: true,
                    ..Default::default()
                }
            }));
        inner = inner.push(filled);
    }

    if remaining_parts > 0 {
        inner = inner.push(widget::space::horizontal().width(Length::FillPortion(remaining_parts)));
    }

    widget::container(inner)
        .width(Length::Fill)
        .height(Length::Fixed(5.0))
        .padding(Padding::ZERO)
        .class(theme::Container::custom(move |_theme| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(track_color)),
                border: Border {
                    radius: 2.5.into(),
                    ..Default::default()
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn single_line_caption<'a>(
    text: impl Into<String>,
    size_px: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    widget::text::caption(text.into())
        .size(size_px)
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

// ============================================================================
// Pure View Model Builder
// ============================================================================

/// Builds the complete, pure [`GpuTabModel`] from the read-only [`TabContext`].
///
/// Strictly read-only: reads exclusively from `ctx.snapshot`, `ctx.history_60s`,
/// `ctx.config`, and `ctx.ui_state`, never triggering hardware or NVML calls.
fn build_gpu_tab_model(ctx: &TabContext<'_>) -> GpuTabModel {
    let entries = collect_gpu_entries(ctx.snapshot);
    if entries.is_empty() {
        let resolved = ctx.module_colors(ModuleId::Gpu, None);
        return GpuTabModel {
            selectors: Vec::new(),
            selected_key: None,
            body: GpuDetailBody::Empty {
                icon_color: resolved.icon,
                secondary_text: resolved.secondary_text,
            },
        };
    }

    let selected_idx =
        resolve_selected_gpu_index(&entries, ctx.ui_state.selected_gpu_key.as_deref());
    let history_source_idx = primary_history_gpu_index(&entries);
    let selectors = build_selector_items(&entries, selected_idx);
    let (selected_key, selected_gpu) = &entries[selected_idx];
    let is_history_source = history_source_idx == Some(selected_idx);

    let body = match *selected_gpu {
        GpuRef::Nvidia(nv) => match nv.power_state {
            GpuPowerState::Active | GpuPowerState::Unknown => GpuDetailBody::ActiveNvidia(
                Box::new(build_active_nvidia_model(ctx, nv, is_history_source)),
            ),
            GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning => {
                GpuDetailBody::Sleeping(build_sleeping_nvidia_model(ctx, nv))
            }
        },
        GpuRef::Drm(drm) => match drm.power_state {
            GpuPowerState::Active | GpuPowerState::Unknown => GpuDetailBody::ActiveDrm(Box::new(
                build_active_drm_model(ctx, drm, is_history_source),
            )),
            GpuPowerState::SuspendedD3 | GpuPowerState::Transitioning => {
                GpuDetailBody::Sleeping(build_sleeping_drm_model(ctx, drm))
            }
        },
    };

    GpuTabModel {
        selectors,
        selected_key: Some(selected_key.clone()),
        body,
    }
}

/// Collects every NVIDIA and DRM GPU into an ordered list with stable unique keys:
/// `nvml:<pci_bus_id>` for NVIDIA and `drm:<card_name>` for Intel/AMD/other DRM.
fn collect_gpu_entries(snap: &SystemSnapshot) -> Vec<(String, GpuRef<'_>)> {
    let mut entries = Vec::with_capacity(snap.nvidia_gpus.len() + snap.drm_gpus.len());
    for nv in &snap.nvidia_gpus {
        entries.push((nvidia_gpu_key(nv), GpuRef::Nvidia(nv)));
    }
    for (idx, drm) in snap.drm_gpus.iter().enumerate() {
        entries.push((drm_gpu_key(drm, idx), GpuRef::Drm(drm)));
    }
    entries
}

fn nvidia_gpu_key(nv: &NvidiaGpuSnapshot) -> String {
    let bdf = nv.pci_bus_id.trim();
    if bdf.is_empty() {
        format!("nvml:idx-{}", nv.index)
    } else {
        format!("nvml:{bdf}")
    }
}

fn drm_gpu_key(drm: &DrmGpuSnapshot, fallback_idx: usize) -> String {
    let card = drm.card_name.trim();
    if !card.is_empty() {
        format!("drm:{card}")
    } else if !drm.pci_bus_id.trim().is_empty() {
        format!("drm:{}", drm.pci_bus_id.trim())
    } else {
        format!("drm:idx-{fallback_idx}")
    }
}

/// Resolves the selected GPU index, honoring `selected_gpu_key` when present and valid,
/// or falling back cleanly to the active/primary GPU.
fn resolve_selected_gpu_index(
    entries: &[(String, GpuRef<'_>)],
    selected_key: Option<&str>,
) -> usize {
    if let Some(wanted) = selected_key
        && let Some(idx) = entries.iter().position(|(key, _)| key == wanted)
    {
        return idx;
    }

    // 1. First awake NVIDIA discrete GPU.
    if let Some(idx) = entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Nvidia(nv) if is_awake(nv.power_state)))
    {
        return idx;
    }

    // 2. First awake discrete DRM GPU with dedicated VRAM (e.g. AMD dGPU).
    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(
            gpu,
            GpuRef::Drm(drm) if is_awake(drm.power_state) && !is_integrated_drm(drm) && has_vram(drm)
        )
    }) {
        return idx;
    }

    // 3. First awake DRM GPU (e.g. Intel iGPU when NVIDIA dGPU is sleeping in D3cold).
    if let Some(idx) = entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Drm(drm) if is_awake(drm.power_state)))
    {
        return idx;
    }

    // 4. First transitioning NVIDIA GPU.
    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(gpu, GpuRef::Nvidia(nv) if nv.power_state == GpuPowerState::Transitioning)
    }) {
        return idx;
    }

    // 5. First transitioning DRM GPU.
    if let Some(idx) = entries.iter().position(|(_, gpu)| {
        matches!(gpu, GpuRef::Drm(drm) if drm.power_state == GpuPowerState::Transitioning)
    }) {
        return idx;
    }

    // 6. First NVIDIA GPU (even if SuspendedD3), else first DRM GPU.
    entries
        .iter()
        .position(|(_, gpu)| matches!(gpu, GpuRef::Nvidia(_)))
        .unwrap_or(0)
}

/// Identifies the GPU index whose utilization feeds `HistoryPoint::gpu_percent`
/// (matching `HistoryPoint::from_snapshot` in `pulse-telemetry`).
fn primary_history_gpu_index(entries: &[(String, GpuRef<'_>)]) -> Option<usize> {
    entries
        .iter()
        .position(|(_, gpu)| {
            matches!(gpu, GpuRef::Nvidia(nv) if nv.power_state != GpuPowerState::SuspendedD3)
        })
        .or_else(|| {
            entries.iter().position(|(_, gpu)| {
                matches!(gpu, GpuRef::Drm(drm) if drm.power_state != GpuPowerState::SuspendedD3)
            })
        })
}

fn build_selector_items(
    entries: &[(String, GpuRef<'_>)],
    selected_idx: usize,
) -> Vec<GpuSelectorItem> {
    let base_labels: Vec<String> = entries
        .iter()
        .map(|(_, gpu)| match *gpu {
            GpuRef::Nvidia(nv) => format_nvidia_pill_base_label(nv),
            GpuRef::Drm(drm) => format_drm_pill_base_label(drm),
        })
        .collect();

    let mut counts: HashMap<&str, usize> = HashMap::with_capacity(base_labels.len());
    for label in &base_labels {
        *counts.entry(label.as_str()).or_insert(0) += 1;
    }

    entries
        .iter()
        .enumerate()
        .map(|(idx, (key, gpu))| {
            let base = &base_labels[idx];
            let duplicate = counts.get(base.as_str()).copied().unwrap_or(0) > 1;
            let (power_state, disambig, full_desc_name) = match *gpu {
                GpuRef::Nvidia(nv) => {
                    let suffix = short_pci_bus(&nv.pci_bus_id)
                        .map_or_else(|| format!("#{}", nv.index), str::to_owned);
                    (nv.power_state, suffix, clean_nvidia_title(&nv.name))
                }
                GpuRef::Drm(drm) => {
                    let suffix = if drm.card_name.trim().is_empty() {
                        format!("#{idx}")
                    } else {
                        drm.card_name.trim().to_owned()
                    };
                    (drm.power_state, suffix, format_drm_title(drm))
                }
            };

            let state_tag = match power_state {
                GpuPowerState::SuspendedD3 => Some(fl!("tab-gpu-pill-state-d3")),
                GpuPowerState::Transitioning => Some(fl!("tab-gpu-pill-state-waking")),
                GpuPowerState::Active | GpuPowerState::Unknown => None,
            };
            let raw_name = if duplicate {
                format!("{base} ({disambig})")
            } else {
                base.clone()
            };
            let label = if let Some(state_tag) = state_tag {
                let suffix_overhead = fl!(
                    "tab-gpu-pill-with-state",
                    name = "",
                    state = state_tag.as_str()
                )
                .chars()
                .count();
                let max_name = MAX_GPU_PILL_CHARS.saturating_sub(suffix_overhead);
                fl!(
                    "tab-gpu-pill-with-state",
                    name = truncate_ellipsis(&raw_name, max_name),
                    state = state_tag,
                )
            } else {
                truncate_ellipsis(&raw_name, MAX_GPU_PILL_CHARS)
            };

            let selected = idx == selected_idx;
            let state_desc = match power_state {
                GpuPowerState::Active | GpuPowerState::Unknown => fl!("tab-gpu-state-active"),
                GpuPowerState::SuspendedD3 => fl!("tab-gpu-state-sleeping-d3"),
                GpuPowerState::Transitioning => fl!("tab-gpu-state-waking-d3"),
            };
            let a11y_description = if selected {
                fl!(
                    "tab-gpu-selector-selected-desc",
                    name = full_desc_name,
                    state = state_desc,
                )
            } else {
                fl!(
                    "tab-gpu-selector-select-desc",
                    name = full_desc_name,
                    state = state_desc,
                )
            };

            GpuSelectorItem {
                key: key.clone(),
                label,
                a11y_description,
                selected,
                power_state,
            }
        })
        .collect()
}

// ============================================================================
// Active NVIDIA Model Builder
// ============================================================================

fn build_active_nvidia_model(
    ctx: &TabContext<'_>,
    nv: &NvidiaGpuSnapshot,
    is_history_source: bool,
) -> ActiveNvidiaModel {
    let title = truncate_ellipsis(&clean_nvidia_title(&nv.name), MAX_GPU_TITLE_CHARS);
    #[allow(clippy::cast_precision_loss)]
    let util_pct = nv.gpu_util_percent.map(|v| (v as f32).clamp(0.0, 100.0));
    let temp_c = nv.temperature_celsius.filter(|v| v.is_finite());

    let eval = evaluate_gpu_colors(ctx, util_pct, temp_c);
    let throttle = decode_throttle_indicator(nv.throttle_reasons, &eval.resolved);

    let accent_border = eval.accent_border.or_else(|| {
        throttle.as_ref().map(|t| match t.severity {
            AlertSeverity::Critical => eval.resolved.critical,
            AlertSeverity::Warn | AlertSeverity::Normal => eval.resolved.warn,
        })
    });

    let pstate_badge = nv.pstate.map(|p| {
        let color = if p == 0 {
            eval.resolved.icon
        } else {
            eval.resolved.secondary_text
        };
        (format!("P{p}"), color)
    });

    let temp_str = fmt_temp(temp_c, ctx.config.units.temp, 0).to_string();
    let temp_badge = (
        temp_str,
        if temp_c.is_some() {
            eval.temp_badge
        } else {
            eval.resolved.secondary_text
        },
    );

    let metadata_subtitle = build_nvidia_subtitle(nv);
    let util_text = fmt_percent(util_pct, 0).to_string();
    #[allow(clippy::cast_precision_loss)]
    let memory_util_inline = nv.memory_util_percent.map(|m| {
        fl!(
            "tab-gpu-mem-util-inline",
            percent = fmt_percent(Some(m as f32), 0).to_string(),
        )
    });

    let sparkline = build_gpu_sparkline(
        ctx.history_60s,
        util_pct,
        is_history_source,
        eval.resolved,
        eval.stroke,
    );

    let vram = build_nvidia_vram_model(nv, ctx.config.units.size_standard, &eval);
    let power = build_nvidia_power_model(nv, ctx.config, &eval);

    #[allow(clippy::cast_precision_loss)]
    let encoder_util_text = fmt_percent(nv.encoder_util_percent.map(|v| v as f32), 0).to_string();
    #[allow(clippy::cast_precision_loss)]
    let decoder_util_text = fmt_percent(nv.decoder_util_percent.map(|v| v as f32), 0).to_string();

    ActiveNvidiaModel {
        title,
        metadata_subtitle,
        icon_color: eval.icon,
        accent_border,
        pstate_badge,
        temp_badge,
        util_text,
        util_color: eval.util_text,
        memory_util_inline,
        throttle,
        sparkline,
        vram,
        power,
        graphics_clock_text: format_clock_mhz(nv.graphics_clock_mhz),
        memory_clock_text: format_clock_mhz(nv.memory_clock_mhz),
        sm_clock_text: nv.sm_clock_mhz.map(|mhz| format!("{mhz} MHz")),
        pcie_tx_text: format_pcie_kib_per_sec(nv.pcie_tx_kib_per_sec),
        pcie_rx_text: format_pcie_kib_per_sec(nv.pcie_rx_kib_per_sec),
        encoder_util_text,
        decoder_util_text,
        primary_text: eval.resolved.primary_text,
        secondary_text: eval.resolved.secondary_text,
    }
}

fn build_nvidia_subtitle(nv: &NvidiaGpuSnapshot) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    if let Some(ref drv) = nv.driver_version {
        let trimmed = drv.trim();
        if !trimmed.is_empty() {
            parts.push(fl!("tab-gpu-subtitle-driver", version = trimmed));
        }
    }
    let bdf = nv.pci_bus_id.trim();
    if !bdf.is_empty() {
        parts.push(fl!("tab-gpu-subtitle-pci", bdf = bdf));
    }
    parts.join(" · ")
}

fn build_nvidia_vram_model(
    nv: &NvidiaGpuSnapshot,
    standard: SizeStandard,
    eval: &EvaluatedGpuColors,
) -> Option<VramBreakdownModel> {
    let total = nv.vram_total_bytes.filter(|&t| t > 0)?;
    let used = nv.vram_used_bytes;
    let free = nv
        .vram_free_bytes
        .or_else(|| used.map(|u| total.saturating_sub(u)));

    let ratio = compute_ratio_u64(used, Some(total));
    let fill_color = vram_bar_color(ratio, eval.stroke, &eval.resolved);

    let summary_right = match used {
        Some(u) => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let pct = (ratio * 100.0).round() as u32;
            format!("{} ({pct}%)", fmt_used_of_total(u, total, standard, 1))
        }
        None => format!("-- / {}", standard.format_bytes(total, 1)),
    };

    #[allow(clippy::cast_precision_loss)]
    let memory_util_text = nv
        .memory_util_percent
        .map(|m| fmt_percent(Some(m as f32), 0).to_string());

    Some(VramBreakdownModel {
        title: fl!("tab-gpu-section-vram"),
        bar: BarSectionModel {
            summary_right,
            ratio,
            fill_color,
            track_color: eval.resolved.secondary_text,
        },
        used_text: used.map_or_else(|| String::from("--"), |u| standard.format_bytes(u, 1)),
        free_text: free.map_or_else(|| String::from("--"), |f| standard.format_bytes(f, 1)),
        total_text: standard.format_bytes(total, 1),
        gtt_summary: None,
        memory_util_text,
    })
}

fn build_nvidia_power_model(
    nv: &NvidiaGpuSnapshot,
    config: &PulseConfig,
    eval: &EvaluatedGpuColors,
) -> PowerSectionModel {
    let draw = nv.power_draw_watts.filter(|v| v.is_finite() && *v >= 0.0);
    let limit = nv.power_limit_watts.filter(|v| v.is_finite() && *v > 0.0);

    let draw_text = fmt_watts(draw, 1).to_string();
    let limit_text = limit.map(|l| fmt_watts(Some(l), 0).to_string());

    let (summary_right, bar, unavailable_note) = match (draw, limit) {
        (Some(d), Some(l)) => {
            let ratio = (d / l).clamp(0.0, 1.0);
            let fill_color = power_bar_color(ratio, eval.stroke, &eval.resolved);
            let summary = format!("{} / {}", fmt_watts(Some(d), 1), fmt_watts(Some(l), 0));
            (
                summary.clone(),
                Some(BarSectionModel {
                    summary_right: summary,
                    ratio,
                    fill_color,
                    track_color: eval.resolved.secondary_text,
                }),
                None,
            )
        }
        (None, Some(l)) => {
            // Gracefully handle post-wake power spike filtering or unavailable draw readings.
            let summary = format!("--W / {}", fmt_watts(Some(l), 0));
            (
                summary.clone(),
                Some(BarSectionModel {
                    summary_right: summary,
                    ratio: 0.0,
                    fill_color: eval.resolved.secondary_text,
                    track_color: eval.resolved.secondary_text,
                }),
                Some(fl!("tab-gpu-power-pending-after-wake")),
            )
        }
        (Some(d), None) => (fmt_watts(Some(d), 1).to_string(), None, None),
        (None, None) => (String::from("--W"), None, None),
    };

    let die_temp_text = fmt_temp(
        nv.temperature_celsius.filter(|v| v.is_finite()),
        config.units.temp,
        1,
    )
    .to_string();
    let hotspot_temp_text = nv
        .hotspot_temp_celsius
        .filter(|v| v.is_finite())
        .map(|t| fmt_temp(Some(t), config.units.temp, 1).to_string());
    #[allow(clippy::cast_precision_loss)]
    let fan_speed_text = nv
        .fan_speed_percent
        .map(|pct| fmt_percent(Some(pct as f32), 0).to_string());

    PowerSectionModel {
        summary_right,
        draw_text,
        limit_text,
        bar,
        unavailable_note,
        die_temp_text,
        hotspot_temp_text,
        fan_speed_text,
    }
}

// ============================================================================
// Active DRM Model Builder (Intel iGPU / AMD dGPU / Other DRM)
// ============================================================================

fn build_active_drm_model(
    ctx: &TabContext<'_>,
    drm: &DrmGpuSnapshot,
    is_history_source: bool,
) -> ActiveDrmModel {
    let title = truncate_ellipsis(&format_drm_title(drm), MAX_GPU_TITLE_CHARS);
    let busy_pct = drm.gpu_busy_percent.filter(|v| v.is_finite());
    let temp_c = drm.temperature_celsius.filter(|v| v.is_finite());
    let eval = evaluate_gpu_colors(ctx, busy_pct, temp_c);

    let driver_badge = (!drm.driver.trim().is_empty())
        .then(|| (drm.driver.trim().to_owned(), eval.resolved.secondary_text));
    let temp_badge = temp_c.map(|c| {
        (
            fmt_temp(Some(c), ctx.config.units.temp, 0).to_string(),
            eval.temp_badge,
        )
    });

    let active_clock = drm.act_freq_mhz.or(drm.cur_freq_mhz);
    let power_w = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0);

    let (hero_value, hero_label, hero_color, hero_secondary) = if let Some(pct) = busy_pct {
        let secondary = active_clock
            .map(|mhz| format!("{mhz} MHz"))
            .or_else(|| power_w.map(|w| fmt_watts(Some(w), 1).to_string()));
        (
            fmt_percent(Some(pct), 0).to_string(),
            fl!("tab-gpu-hero-busy"),
            eval.util_text,
            secondary,
        )
    } else if let Some(mhz) = active_clock {
        let secondary = power_w.map(|w| fmt_watts(Some(w), 1).to_string());
        (
            format!("{mhz} MHz"),
            fl!("tab-gpu-hero-clock"),
            eval.resolved.primary_text,
            secondary,
        )
    } else {
        (
            fl!("common-active"),
            fl!("tab-gpu-hero-state"),
            eval.resolved.primary_text,
            power_w.map(|w| fmt_watts(Some(w), 1).to_string()),
        )
    };

    let sparkline = if busy_pct.is_some() {
        build_gpu_sparkline(
            ctx.history_60s,
            busy_pct,
            is_history_source,
            eval.resolved,
            eval.stroke,
        )
    } else {
        None
    };

    let clock_rows = build_drm_clock_rows(drm);
    let sensor_rows = build_drm_sensor_rows(drm, ctx.config);
    let metadata_rows = build_drm_metadata_rows(drm);
    let vram = build_drm_vram_model(drm, ctx.config.units.size_standard, &eval);
    let fdinfo_state = build_fdinfo_state(
        ctx.in_flatpak,
        ctx.config.enable_gpu_fdinfo,
        &drm.fdinfo_engines,
        &eval,
    );

    ActiveDrmModel {
        title,
        metadata_subtitle: build_drm_subtitle(drm),
        icon_color: eval.icon,
        accent_border: eval.accent_border,
        driver_badge,
        temp_badge,
        hero_value,
        hero_label,
        hero_color,
        hero_secondary,
        sparkline,
        clock_rows,
        sensor_rows,
        metadata_rows,
        vram,
        fdinfo_enabled: ctx.config.enable_gpu_fdinfo,
        fdinfo_state,
        primary_text: eval.resolved.primary_text,
        secondary_text: eval.resolved.secondary_text,
    }
}

fn build_drm_subtitle(drm: &DrmGpuSnapshot) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(3);
    parts.push(drm_vendor_name(drm.vendor).to_owned());
    let card = drm.card_name.trim();
    if !card.is_empty() {
        parts.push(card.to_owned());
    }
    let bdf = drm.pci_bus_id.trim();
    if !bdf.is_empty() {
        parts.push(fl!("tab-gpu-subtitle-pci", bdf = bdf));
    }
    parts.join(" · ")
}

fn build_drm_clock_rows(drm: &DrmGpuSnapshot) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(4 + drm.gt_freqs.len());

    if let Some(act) = drm.act_freq_mhz {
        rows.push((fl!("tab-gpu-label-actual-clock"), format!("{act} MHz")));
    }
    if let Some(cur) = drm.cur_freq_mhz {
        rows.push((fl!("tab-gpu-label-current-clock"), format!("{cur} MHz")));
    }
    match (drm.min_freq_mhz, drm.max_freq_mhz) {
        (Some(min), Some(max)) => {
            rows.push((
                fl!("tab-gpu-label-min-max-clock"),
                format!("{min} – {max} MHz"),
            ));
        }
        (Some(min), None) => {
            rows.push((fl!("tab-gpu-label-min-clock"), format!("{min} MHz")));
        }
        (None, Some(max)) => {
            rows.push((fl!("tab-gpu-label-max-clock"), format!("{max} MHz")));
        }
        (None, None) => {}
    }

    if drm.gt_freqs.len() > 1 {
        for gt in &drm.gt_freqs {
            rows.push(format_gt_freq_row(*gt));
        }
    }

    if rows.is_empty() {
        rows.push((fl!("tab-gpu-label-clock"), String::from("-- MHz")));
    }

    rows
}

fn format_gt_freq_row(gt: DrmGtFreq) -> (String, String) {
    let label = match gt.gt_index {
        0 => fl!("tab-gpu-gt0-render"),
        1 => fl!("tab-gpu-gt1-media"),
        n => fl!("tab-gpu-gt-generic", index = n.to_string()),
    };
    let live = gt.act_freq_mhz.or(gt.cur_freq_mhz);
    let value = match (live, gt.max_freq_mhz) {
        (Some(cur), Some(max)) => format!("{cur} / {max} MHz"),
        (Some(cur), None) => format!("{cur} MHz"),
        (None, Some(max)) => format!("-- / {max} MHz"),
        (None, None) => String::from("-- MHz"),
    };
    (label, value)
}

fn build_drm_sensor_rows(drm: &DrmGpuSnapshot, config: &PulseConfig) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(3);
    if let Some(temp) = drm.temperature_celsius.filter(|v| v.is_finite()) {
        rows.push((
            fl!("tab-gpu-label-temperature"),
            fmt_temp(Some(temp), config.units.temp, 1).to_string(),
        ));
    }
    if let Some(watts) = drm.power_watts.filter(|v| v.is_finite() && *v >= 0.0) {
        rows.push((
            fl!("tab-gpu-label-power-draw"),
            fmt_watts(Some(watts), 1).to_string(),
        ));
    }
    if let Some(rpm) = drm.fan_rpm {
        rows.push((
            fl!("tab-gpu-label-fan-speed"),
            fmt_fan_rpm(Some(rpm)).to_string(),
        ));
    }
    rows
}

fn build_drm_metadata_rows(drm: &DrmGpuSnapshot) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(4);
    let vendor_val = if drm.vendor_id != 0 || drm.device_id != 0 {
        format!(
            "{} ({:04x}:{:04x})",
            drm_vendor_name(drm.vendor),
            drm.vendor_id,
            drm.device_id
        )
    } else {
        drm_vendor_name(drm.vendor).to_owned()
    };
    rows.push((fl!("tab-gpu-label-vendor"), vendor_val));

    if !drm.driver.trim().is_empty() {
        rows.push((fl!("tab-gpu-label-driver"), drm.driver.trim().to_owned()));
    }
    if !drm.card_name.trim().is_empty() {
        rows.push((
            fl!("tab-gpu-label-drm-card"),
            drm.card_name.trim().to_owned(),
        ));
    }
    if !drm.pci_bus_id.trim().is_empty() {
        rows.push((
            fl!("tab-gpu-label-pci-address"),
            drm.pci_bus_id.trim().to_owned(),
        ));
    }
    rows
}

fn build_drm_vram_model(
    drm: &DrmGpuSnapshot,
    standard: SizeStandard,
    eval: &EvaluatedGpuColors,
) -> Option<VramBreakdownModel> {
    let gtt_summary = match (drm.gtt_used_bytes, drm.gtt_total_bytes) {
        (Some(u), Some(t)) if t > 0 => Some(fmt_used_of_total(u, t, standard, 1).to_string()),
        (None, Some(t)) if t > 0 => Some(format!("-- / {}", standard.format_bytes(t, 1))),
        _ => None,
    };

    if let Some(total) = drm.vram_total_bytes.filter(|&t| t > 0) {
        let used = drm.vram_used_bytes;
        let free = used.map(|u| total.saturating_sub(u));
        let ratio = compute_ratio_u64(used, Some(total));
        let fill_color = vram_bar_color(ratio, eval.stroke, &eval.resolved);
        let summary_right = match used {
            Some(u) => {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let pct = (ratio * 100.0).round() as u32;
                format!("{} ({pct}%)", fmt_used_of_total(u, total, standard, 1))
            }
            None => format!("-- / {}", standard.format_bytes(total, 1)),
        };

        return Some(VramBreakdownModel {
            title: fl!("tab-gpu-section-vram"),
            bar: BarSectionModel {
                summary_right,
                ratio,
                fill_color,
                track_color: eval.resolved.secondary_text,
            },
            used_text: used.map_or_else(|| String::from("--"), |u| standard.format_bytes(u, 1)),
            free_text: free.map_or_else(|| String::from("--"), |f| standard.format_bytes(f, 1)),
            total_text: standard.format_bytes(total, 1),
            gtt_summary,
            memory_util_text: None,
        });
    }

    if let Some(total) = drm.gtt_total_bytes.filter(|&t| t > 0) {
        let used = drm.gtt_used_bytes;
        let free = used.map(|u| total.saturating_sub(u));
        let ratio = compute_ratio_u64(used, Some(total));
        let fill_color = vram_bar_color(ratio, eval.stroke, &eval.resolved);
        let summary_right = match used {
            Some(u) => fmt_used_of_total(u, total, standard, 1).to_string(),
            None => format!("-- / {}", standard.format_bytes(total, 1)),
        };

        return Some(VramBreakdownModel {
            title: fl!("tab-gpu-label-gtt-memory"),
            bar: BarSectionModel {
                summary_right,
                ratio,
                fill_color,
                track_color: eval.resolved.secondary_text,
            },
            used_text: used.map_or_else(|| String::from("--"), |u| standard.format_bytes(u, 1)),
            free_text: free.map_or_else(|| String::from("--"), |f| standard.format_bytes(f, 1)),
            total_text: standard.format_bytes(total, 1),
            gtt_summary: None,
            memory_util_text: None,
        });
    }

    None
}

fn build_fdinfo_state(
    in_flatpak: bool,
    enable_gpu_fdinfo: bool,
    engines: &[DrmEngineUsage],
    eval: &EvaluatedGpuColors,
) -> FdinfoState {
    if in_flatpak {
        return FdinfoState::FlatpakIsolated;
    }
    if !enable_gpu_fdinfo {
        return FdinfoState::DisabledOptIn;
    }
    if engines.is_empty() {
        return FdinfoState::EnabledIdle;
    }

    let mut ordered: Vec<&DrmEngineUsage> = engines.iter().collect();
    ordered.sort_by(|a, b| {
        drm_engine_sort_rank(&a.name)
            .cmp(&drm_engine_sort_rank(&b.name))
            .then_with(|| a.name.cmp(&b.name))
    });

    let rows = ordered
        .into_iter()
        .map(|eng| {
            let busy = if eng.busy_percent.is_finite() {
                eng.busy_percent.clamp(0.0, 100.0)
            } else {
                0.0
            };
            let fill_color = if busy >= 90.0 {
                eval.resolved.critical
            } else if busy >= 75.0 {
                eval.resolved.warn
            } else {
                eval.stroke
            };
            FdinfoEngineRow {
                label: format_drm_engine_name(&eng.name),
                busy_percent: busy,
                busy_text: fmt_percent(Some(busy), 1).to_string(),
                fill_color,
            }
        })
        .collect();

    FdinfoState::EnabledEngines(rows)
}

// ============================================================================
// Sleeping (D3) / Transitioning Safe Model Builders
// ============================================================================

/// Builds the strictly safe cached-identity view for a suspended (`D3cold`) or waking NVIDIA GPU.
///
/// Intentionally ignores all dynamic fields (clocks, power, temp, utilization, `PCIe`, throttle)
/// so stale or garbage readings are never displayed as active.
fn build_sleeping_nvidia_model(ctx: &TabContext<'_>, nv: &NvidiaGpuSnapshot) -> SleepingGpuModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let is_transitioning = nv.power_state == GpuPowerState::Transitioning;

    let mut identity_rows = Vec::with_capacity(6);
    let display_name = clean_nvidia_title(&nv.name);
    identity_rows.push((fl!("tab-gpu-label-gpu"), display_name.clone()));

    if !nv.pci_bus_id.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-pci-address"),
            nv.pci_bus_id.trim().to_owned(),
        ));
    }
    if let Some(ref drv) = nv.driver_version {
        let trimmed = drv.trim();
        if !trimmed.is_empty() {
            identity_rows.push((fl!("tab-gpu-label-driver"), format!("NVIDIA {trimmed}")));
        }
    }
    if let Some(total) = nv.vram_total_bytes.filter(|&t| t > 0) {
        identity_rows.push((
            fl!("tab-gpu-label-vram-capacity"),
            ctx.config.units.size_standard.format_bytes(total, 0),
        ));
    }
    identity_rows.push((
        fl!("tab-gpu-label-rtd3-guard"),
        if ctx.config.rtd3_sleep_guard {
            fl!("common-active")
        } else {
            fl!("common-disabled")
        },
    ));
    identity_rows.push((
        fl!("tab-gpu-label-runtime-pm"),
        if is_transitioning {
            fl!("tab-gpu-pm-transitioning")
        } else {
            fl!("tab-gpu-pm-suspended-d3")
        },
    ));

    let (
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
    ) = if is_transitioning {
        (
            fl!("tab-gpu-status-waking"),
            resolved.warn,
            fl!("tab-gpu-status-waking"),
            fl!("tab-gpu-status-code-transitioning"),
            Some(resolved.warn),
            resolved.warn,
            fl!("tab-gpu-nvidia-waking-note"),
        )
    } else {
        (
            fl!("tab-gpu-status-sleeping-d3"),
            resolved.secondary_text,
            fl!("tab-gpu-status-standby"),
            fl!("tab-gpu-status-code-d3cold"),
            None,
            resolved.secondary_text,
            fl!("tab-gpu-nvidia-d3-note"),
        )
    };

    SleepingGpuModel {
        title: truncate_ellipsis(&display_name, MAX_GPU_TITLE_CHARS),
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
        identity_rows,
        primary_text: resolved.primary_text,
        secondary_text: resolved.secondary_text,
    }
}

/// Builds the strictly safe cached-identity view for a suspended (`D3cold`) or waking DRM GPU.
fn build_sleeping_drm_model(ctx: &TabContext<'_>, drm: &DrmGpuSnapshot) -> SleepingGpuModel {
    let resolved = ctx.module_colors(ModuleId::Gpu, None);
    let is_transitioning = drm.power_state == GpuPowerState::Transitioning;
    let display_name = format_drm_title(drm);

    let mut identity_rows = Vec::with_capacity(6);
    identity_rows.push((fl!("tab-gpu-label-gpu"), display_name.clone()));

    if !drm.card_name.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-drm-card"),
            drm.card_name.trim().to_owned(),
        ));
    }
    if !drm.pci_bus_id.trim().is_empty() {
        identity_rows.push((
            fl!("tab-gpu-label-pci-address"),
            drm.pci_bus_id.trim().to_owned(),
        ));
    }
    if !drm.driver.trim().is_empty() {
        identity_rows.push((fl!("tab-gpu-label-driver"), drm.driver.trim().to_owned()));
    }
    if let Some(total) = drm.vram_total_bytes.filter(|&t| t > 0) {
        identity_rows.push((
            fl!("tab-gpu-label-vram-capacity"),
            ctx.config.units.size_standard.format_bytes(total, 0),
        ));
    }
    identity_rows.push((
        fl!("tab-gpu-label-runtime-pm"),
        if is_transitioning {
            fl!("tab-gpu-pm-transitioning")
        } else {
            fl!("tab-gpu-pm-suspended-d3")
        },
    ));

    let (
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
    ) = if is_transitioning {
        (
            fl!("tab-gpu-status-waking"),
            resolved.warn,
            fl!("tab-gpu-status-waking"),
            fl!("tab-gpu-status-code-transitioning"),
            Some(resolved.warn),
            resolved.warn,
            fl!("tab-gpu-drm-waking-note"),
        )
    } else {
        (
            fl!("tab-gpu-status-sleeping-d3"),
            resolved.secondary_text,
            fl!("tab-gpu-status-standby"),
            fl!("tab-gpu-status-code-d3cold"),
            None,
            resolved.secondary_text,
            fl!("tab-gpu-drm-d3-note"),
        )
    };

    SleepingGpuModel {
        title: truncate_ellipsis(&display_name, MAX_GPU_TITLE_CHARS),
        badge_label,
        badge_color,
        status_headline,
        status_code,
        accent_border,
        icon_color,
        explanation,
        identity_rows,
        primary_text: resolved.primary_text,
        secondary_text: resolved.secondary_text,
    }
}

// ============================================================================
// Pure Formatting, Thresholding & Classification Helpers
// ============================================================================

const fn is_awake(state: GpuPowerState) -> bool {
    matches!(state, GpuPowerState::Active | GpuPowerState::Unknown)
}

fn is_integrated_drm(gpu: &DrmGpuSnapshot) -> bool {
    matches!(gpu.driver.as_str(), "i915" | "xe")
}

fn has_vram(gpu: &DrmGpuSnapshot) -> bool {
    gpu.vram_total_bytes.is_some_and(|total| total > 0)
}

/// Evaluates GPU utilization and temperature thresholds (always in °C) via `ctx.module_colors`.
fn evaluate_gpu_colors(
    ctx: &TabContext<'_>,
    util_pct: Option<f32>,
    temp_c: Option<f32>,
) -> EvaluatedGpuColors {
    let safe_util = util_pct.filter(|v| v.is_finite());
    let safe_temp = temp_c.filter(|v| v.is_finite());

    let util_sev = safe_util.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.gpu_usage.evaluate_high(v)
    });
    let temp_sev = safe_temp.map_or(AlertSeverity::Normal, |v| {
        ctx.config.alerts.gpu_temp_c.evaluate_high(v)
    });
    let overall_sev = util_sev.max(temp_sev);

    let util_metric = safe_util.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.gpu_usage.warn,
            ctx.config.alerts.gpu_usage.critical,
        )
    });
    let temp_metric = safe_temp.map(|v| {
        MetricThresholdInput::new(
            v,
            ctx.config.alerts.gpu_temp_c.warn,
            ctx.config.alerts.gpu_temp_c.critical,
        )
    });

    let primary_metric = if temp_sev > util_sev || util_metric.is_none() {
        temp_metric
    } else {
        util_metric
    };

    let merged_ov = ctx
        .config
        .theme
        .module_overrides
        .get(&ModuleId::Gpu)
        .map_or_else(
            || ctx.config.theme.global_override.clone(),
            |ov| ov.merge_over(&ctx.config.theme.global_override),
        );
    let icon_custom_thresh = matches!(merged_ov.icon, Some(ColorSpec::Threshold { .. }));
    let stroke_custom_thresh = matches!(merged_ov.graph_stroke, Some(ColorSpec::Threshold { .. }));
    let text_custom_thresh = matches!(merged_ov.primary_text, Some(ColorSpec::Threshold { .. }));

    let resolved = ctx.module_colors(ModuleId::Gpu, primary_metric);

    let icon = if icon_custom_thresh {
        resolved.icon
    } else {
        severity_color(resolved.icon, &resolved, overall_sev)
    };
    let stroke = if stroke_custom_thresh {
        resolved.graph_stroke
    } else {
        severity_color(resolved.graph_stroke, &resolved, overall_sev)
    };
    let util_text = if text_custom_thresh {
        if primary_metric == util_metric {
            resolved.primary_text
        } else {
            ctx.module_colors(ModuleId::Gpu, util_metric).primary_text
        }
    } else {
        severity_color(resolved.primary_text, &resolved, util_sev)
    };
    let temp_badge = if text_custom_thresh {
        if primary_metric == temp_metric {
            resolved.primary_text
        } else {
            ctx.module_colors(ModuleId::Gpu, temp_metric).primary_text
        }
    } else if icon_custom_thresh {
        if primary_metric == temp_metric {
            resolved.icon
        } else {
            ctx.module_colors(ModuleId::Gpu, temp_metric).icon
        }
    } else {
        severity_color(resolved.icon, &resolved, temp_sev)
    };
    let accent_border = match overall_sev {
        AlertSeverity::Normal => None,
        AlertSeverity::Warn => Some(resolved.warn),
        AlertSeverity::Critical => Some(resolved.critical),
    };

    EvaluatedGpuColors {
        resolved,
        icon,
        stroke,
        util_text,
        temp_badge,
        accent_border,
    }
}

const fn severity_color(
    base: Rgba8,
    resolved: &ResolvedModuleColors,
    severity: AlertSeverity,
) -> Rgba8 {
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => resolved.warn,
        AlertSeverity::Critical => resolved.critical,
    }
}

fn vram_bar_color(ratio: f32, default_stroke: Rgba8, resolved: &ResolvedModuleColors) -> Rgba8 {
    if ratio >= VRAM_CRIT_RATIO {
        resolved.critical
    } else if ratio >= VRAM_WARN_RATIO {
        resolved.warn
    } else {
        default_stroke
    }
}

fn power_bar_color(ratio: f32, default_stroke: Rgba8, resolved: &ResolvedModuleColors) -> Rgba8 {
    if ratio >= POWER_CRIT_RATIO {
        resolved.critical
    } else if ratio >= POWER_WARN_RATIO {
        resolved.warn
    } else {
        default_stroke
    }
}

fn compute_ratio_u64(used: Option<u64>, total: Option<u64>) -> f32 {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            {
                (u as f64 / t as f64).clamp(0.0, 1.0) as f32
            }
        }
        _ => 0.0,
    }
}

fn build_gpu_sparkline(
    history_60s: &[HistoryPoint],
    live_util_pct: Option<f32>,
    is_history_source: bool,
    resolved: ResolvedModuleColors,
    stroke: Rgba8,
) -> Option<(SparklineSeries, AreaSparklineConfig)> {
    let series = if is_history_source
        && history_60s
            .iter()
            .any(|pt| pt.gpu_percent.is_some_and(f32::is_finite))
    {
        SparklineSeries::from_iter_normalized(
            history_60s
                .iter()
                .map(|pt| pt.gpu_percent.filter(|v| v.is_finite()).unwrap_or(0.0)),
            100.0,
        )
    } else {
        let live = live_util_pct.filter(|v| v.is_finite())?;
        SparklineSeries::from_iter_normalized([live], 100.0)
    };

    let mut cfg = AreaSparklineConfig::from_module_colors(resolved);
    cfg.stroke = stroke;
    Some((series, cfg))
}

/// Decodes active non-idle NVML clock throttle reason bitmask flags.
///
/// Ignores `NVML_THROTTLE_GPU_IDLE` (`0x1`) so idle GPUs never trigger a false throttle warning.
fn decode_throttle_indicator(
    bits: Option<u64>,
    resolved: &ResolvedModuleColors,
) -> Option<ThrottleIndicator> {
    let active = bits? & !NVML_THROTTLE_GPU_IDLE;
    if active == 0 {
        return None;
    }

    let mut reasons: Vec<String> = Vec::with_capacity(4);
    if (active & NVML_THROTTLE_HW_THERMAL) != 0 {
        reasons.push(fl!("tab-gpu-throttle-hw-thermal"));
    }
    if (active & NVML_THROTTLE_HW_POWER_BRAKE) != 0 {
        reasons.push(fl!("tab-gpu-throttle-power-brake"));
    }
    if (active & NVML_THROTTLE_HW_SLOWDOWN) != 0 {
        reasons.push(fl!("tab-gpu-throttle-hw-slowdown"));
    }
    if (active & NVML_THROTTLE_SW_THERMAL) != 0 {
        reasons.push(fl!("tab-gpu-throttle-sw-thermal"));
    }
    if (active & NVML_THROTTLE_SW_POWER_CAP) != 0 {
        reasons.push(fl!("tab-gpu-throttle-power-cap"));
    }
    if (active & NVML_THROTTLE_SYNC_BOOST) != 0 {
        reasons.push(fl!("tab-gpu-throttle-sync-boost"));
    }
    if (active & NVML_THROTTLE_APP_CLOCKS) != 0 {
        reasons.push(fl!("tab-gpu-throttle-app-clocks"));
    }
    if (active & NVML_THROTTLE_DISPLAY_CLOCK) != 0 {
        reasons.push(fl!("tab-gpu-throttle-display-clock"));
    }
    if reasons.is_empty() {
        reasons.push(fl!("tab-gpu-throttle-flags", hex = format!("{active:x}")));
    }

    let severity = if (active & NVML_THROTTLE_CRITICAL_MASK) != 0 {
        AlertSeverity::Critical
    } else {
        AlertSeverity::Warn
    };
    let color = match severity {
        AlertSeverity::Critical => resolved.critical,
        AlertSeverity::Warn | AlertSeverity::Normal => resolved.warn,
    };

    Some(ThrottleIndicator {
        severity,
        color,
        summary: reasons.join(" · "),
    })
}

/// Formats a `PCIe` throughput value in `KiB/s` cleanly as `KiB/s`, `MiB/s`, or `GiB/s`.
fn format_pcie_kib_per_sec(kib_per_sec: Option<u32>) -> String {
    let Some(kib) = kib_per_sec else {
        return String::from("-- KiB/s");
    };
    if kib < 1_024 {
        return format!("{kib} KiB/s");
    }
    let mib = f64::from(kib) / 1_024.0;
    if mib < 1_023.95 {
        return format!("{mib:.1} MiB/s");
    }
    let gib = mib / 1_024.0;
    format!("{gib:.2} GiB/s")
}

fn format_clock_mhz(mhz: Option<u32>) -> String {
    mhz.map_or_else(|| String::from("-- MHz"), |m| format!("{m} MHz"))
}

fn drm_vendor_name(vendor: GpuVendor) -> &'static str {
    match vendor {
        GpuVendor::Intel => "Intel",
        GpuVendor::Amd => "AMD",
        GpuVendor::Nvidia => "NVIDIA",
        GpuVendor::Other(_) => "DRM",
    }
}

/// Builds a readable full title for a DRM GPU (e.g. `"Intel Integrated GPU"`, `"AMD Discrete GPU"`).
fn format_drm_title(drm: &DrmGpuSnapshot) -> String {
    match drm.vendor {
        GpuVendor::Intel if !has_vram(drm) => fl!("tab-gpu-drm-title-intel-igpu"),
        GpuVendor::Intel => fl!("tab-gpu-drm-title-intel"),
        GpuVendor::Amd if has_vram(drm) => fl!("tab-gpu-drm-title-amd-dgpu"),
        GpuVendor::Amd => fl!("tab-gpu-drm-title-amd"),
        GpuVendor::Nvidia => fl!("tab-gpu-drm-title-nvidia"),
        GpuVendor::Other(_) => {
            if drm.driver.trim().is_empty() {
                fl!("tab-gpu-drm-title-generic")
            } else {
                fl!("tab-gpu-drm-title-driver", driver = drm.driver.trim())
            }
        }
    }
}

/// Short pill label for a DRM GPU distinguishing Intel iGPU vs AMD dGPU cleanly.
fn format_drm_pill_base_label(drm: &DrmGpuSnapshot) -> String {
    match drm.vendor {
        GpuVendor::Intel if !has_vram(drm) => fl!("tab-gpu-pill-intel-igpu"),
        GpuVendor::Intel => fl!("tab-gpu-pill-intel-dgpu"),
        GpuVendor::Amd if has_vram(drm) => fl!("tab-gpu-pill-amd-dgpu"),
        GpuVendor::Amd => fl!("tab-gpu-pill-amd"),
        GpuVendor::Nvidia => fl!("tab-gpu-pill-nvidia-drm"),
        GpuVendor::Other(_) => {
            if !drm.driver.trim().is_empty() {
                drm.driver.trim().to_owned()
            } else if !drm.card_name.trim().is_empty() {
                drm.card_name.trim().to_owned()
            } else {
                fl!("tab-gpu-pill-drm-generic")
            }
        }
    }
}

/// Strips trademark markers and collapses whitespace from a raw NVML GPU name.
fn clean_nvidia_raw(raw: &str) -> String {
    let stripped = raw
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("(C)", "")
        .replace(['®', '™'], "");
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cleans NVIDIA marketing names for the detail card header while preserving model identity.
fn clean_nvidia_title(raw: &str) -> String {
    let collapsed = clean_nvidia_raw(raw);
    if collapsed.is_empty() {
        fl!("tab-gpu-nvidia-default-title")
    } else {
        collapsed
    }
}

/// Short pill label for an NVIDIA GPU (e.g. `"RTX 5090"`, `"RTX 5070 Ti Laptop"`).
fn format_nvidia_pill_base_label(nv: &NvidiaGpuSnapshot) -> String {
    let full = clean_nvidia_raw(&nv.name);
    if full.is_empty() || full.eq_ignore_ascii_case("NVIDIA GPU") {
        return fl!("tab-gpu-pill-nvidia-dgpu");
    }

    let mut s = full.as_str();
    if let Some(rest) = strip_prefix_ascii_ci(s, "NVIDIA ")
        && !rest.is_empty()
    {
        s = rest;
    }
    if let Some(rest) = strip_prefix_ascii_ci(s, "GeForce ")
        && (starts_with_ascii_ci(rest, "RTX ") || starts_with_ascii_ci(rest, "GTX "))
    {
        s = rest;
    }
    if let Some(prefix) = strip_suffix_ascii_ci(s, " Laptop GPU")
        && !prefix.is_empty()
    {
        return prefix.to_owned();
    }
    if let Some(prefix) = strip_suffix_ascii_ci(s, " GPU")
        && !prefix.is_empty()
        && !prefix.eq_ignore_ascii_case("NVIDIA")
    {
        return prefix.to_owned();
    }
    s.to_owned()
}

fn short_pci_bus(bdf: &str) -> Option<&str> {
    let trimmed = bdf.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.strip_prefix("0000:").or(Some(trimmed))
}

fn starts_with_ascii_ci(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(needle))
}

fn strip_prefix_ascii_ci<'a>(haystack: &'a str, prefix: &str) -> Option<&'a str> {
    if starts_with_ascii_ci(haystack, prefix) {
        haystack.get(prefix.len()..)
    } else {
        None
    }
}

fn strip_suffix_ascii_ci<'a>(haystack: &'a str, suffix: &str) -> Option<&'a str> {
    let start = haystack.len().checked_sub(suffix.len())?;
    let tail = haystack.get(start..)?;
    if tail.eq_ignore_ascii_case(suffix) {
        haystack.get(..start)
    } else {
        None
    }
}

/// Stable display sort rank for DRM `fdinfo` engine names so rows never jump on 1 Hz ticks.
fn drm_engine_sort_rank(raw: &str) -> u8 {
    match raw.trim().to_ascii_lowercase().as_str() {
        "render" | "rcs" => 0,
        "gfx" => 1,
        "compute" | "ccs" => 2,
        "video" | "vcs" | "vcn" | "uvd" => 3,
        "video-enhance" | "vecs" => 4,
        "enc" | "vcn_enc" | "vce" => 5,
        "dec" | "vcn_dec" => 6,
        "jpeg" | "vcn_jpeg" => 7,
        "copy" | "bcs" | "dma" | "sdma" => 8,
        _ => 9,
    }
}

/// Formats a raw kernel `drm-engine-<name>` identifier into a readable display label.
fn format_drm_engine_name(raw: &str) -> String {
    let trimmed = raw.trim();
    match trimmed.to_ascii_lowercase().as_str() {
        "render" | "rcs" => fl!("tab-gpu-engine-render"),
        "gfx" => fl!("tab-gpu-engine-graphics"),
        "compute" | "ccs" => fl!("tab-gpu-engine-compute"),
        "video" | "vcs" => fl!("tab-gpu-engine-video"),
        "video-enhance" | "vecs" => fl!("tab-gpu-engine-video-enhance"),
        "copy" | "bcs" => fl!("tab-gpu-engine-copy"),
        "dma" | "sdma" => fl!("tab-gpu-engine-dma-copy"),
        "enc" | "vcn_enc" => fl!("tab-gpu-engine-encode"),
        "dec" | "vcn_dec" => fl!("tab-gpu-engine-decode"),
        "jpeg" | "vcn_jpeg" => fl!("tab-gpu-engine-jpeg"),
        "vcn" => fl!("tab-gpu-engine-video-vcn"),
        "uvd" => fl!("tab-gpu-engine-video-uvd"),
        "vce" => fl!("tab-gpu-engine-encode-vce"),
        _ => {
            let mut out = String::with_capacity(trimmed.len());
            for word in trimmed.split(['-', '_']).filter(|w| !w.is_empty()) {
                if !out.is_empty() {
                    out.push(' ');
                }
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    for up in first.to_uppercase() {
                        out.push(up);
                    }
                    out.push_str(chars.as_str());
                }
            }
            if out.is_empty() {
                fl!("tab-gpu-engine-generic")
            } else {
                out
            }
        }
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use pulse_config::{ColorResolver, SizeStandard, TempUnit, ThemeContext};

    use super::*;
    use crate::views::tabs::TabUiState;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn make_ctx<'a>(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        history_60s: &'a [HistoryPoint],
        ui_state: &'a TabUiState,
        in_flatpak: bool,
    ) -> TabContext<'a> {
        TabContext::new(
            config,
            snapshot,
            history_60s,
            &[],
            ThemeContext::cosmic_dark(),
            ui_state,
            false,
            in_flatpak,
        )
    }

    fn sample_active_nvidia() -> NvidiaGpuSnapshot {
        NvidiaGpuSnapshot {
            index: 0,
            pci_bus_id: String::from("0000:02:00.0"),
            name: String::from("NVIDIA GeForce RTX 5090"),
            uuid: Some(String::from("GPU-test-uuid")),
            driver_version: Some(String::from("595.45.04")),
            power_state: GpuPowerState::Active,
            gpu_util_percent: Some(72),
            memory_util_percent: Some(45),
            encoder_util_percent: Some(18),
            decoder_util_percent: Some(6),
            vram_used_bytes: Some(12 * GIB),
            vram_total_bytes: Some(32 * GIB),
            vram_free_bytes: Some(20 * GIB),
            temperature_celsius: Some(68.0),
            hotspot_temp_celsius: Some(77.5),
            power_draw_watts: Some(315.4),
            power_limit_watts: Some(450.0),
            graphics_clock_mhz: Some(2520),
            memory_clock_mhz: Some(14001),
            sm_clock_mhz: Some(2520),
            fan_speed_percent: Some(54),
            pstate: Some(0),
            pcie_tx_kib_per_sec: Some(12_800),
            pcie_rx_kib_per_sec: Some(1_572_864),
            throttle_reasons: Some(NVML_THROTTLE_GPU_IDLE),
        }
    }

    fn sample_sleeping_nvidia() -> NvidiaGpuSnapshot {
        NvidiaGpuSnapshot {
            index: 0,
            pci_bus_id: String::from("0000:02:00.0"),
            name: String::from("NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
            uuid: Some(String::from("GPU-laptop-d3")),
            driver_version: Some(String::from("595.45.04")),
            power_state: GpuPowerState::SuspendedD3,
            vram_total_bytes: Some(12 * GIB),
            // Deliberately inject stale dynamic fields to verify the D3 safe view ignores them!
            gpu_util_percent: Some(99),
            temperature_celsius: Some(91.0),
            power_draw_watts: Some(140.0),
            power_limit_watts: Some(140.0),
            graphics_clock_mhz: Some(2400),
            memory_clock_mhz: Some(9000),
            sm_clock_mhz: Some(2400),
            pcie_tx_kib_per_sec: Some(50_000),
            pcie_rx_kib_per_sec: Some(50_000),
            throttle_reasons: Some(NVML_THROTTLE_HW_THERMAL),
            ..Default::default()
        }
    }

    fn sample_intel_igpu() -> DrmGpuSnapshot {
        DrmGpuSnapshot {
            card_name: String::from("card1"),
            pci_bus_id: String::from("0000:00:02.0"),
            vendor: GpuVendor::Intel,
            vendor_id: 0x8086,
            device_id: 0x7d55,
            driver: String::from("i915"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: None,
            cur_freq_mhz: Some(450),
            act_freq_mhz: Some(400),
            min_freq_mhz: Some(300),
            max_freq_mhz: Some(2350),
            gt_freqs: vec![
                DrmGtFreq {
                    gt_index: 0,
                    act_freq_mhz: Some(400),
                    cur_freq_mhz: Some(450),
                    min_freq_mhz: Some(300),
                    max_freq_mhz: Some(2350),
                    boost_freq_mhz: Some(2350),
                },
                DrmGtFreq {
                    gt_index: 1,
                    act_freq_mhz: Some(300),
                    cur_freq_mhz: Some(300),
                    min_freq_mhz: Some(300),
                    max_freq_mhz: Some(1600),
                    boost_freq_mhz: None,
                },
            ],
            temperature_celsius: Some(44.0),
            power_watts: Some(4.2),
            ..Default::default()
        }
    }

    fn sample_amd_dgpu() -> DrmGpuSnapshot {
        DrmGpuSnapshot {
            card_name: String::from("card2"),
            pci_bus_id: String::from("0000:03:00.0"),
            vendor: GpuVendor::Amd,
            vendor_id: 0x1002,
            device_id: 0x744c,
            driver: String::from("amdgpu"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(61.5),
            cur_freq_mhz: Some(2210),
            act_freq_mhz: Some(2180),
            min_freq_mhz: Some(500),
            max_freq_mhz: Some(2615),
            vram_used_bytes: Some(8 * GIB),
            vram_total_bytes: Some(24 * GIB),
            gtt_used_bytes: Some(512 * 1024 * 1024),
            gtt_total_bytes: Some(16 * GIB),
            temperature_celsius: Some(63.0),
            power_watts: Some(188.5),
            fan_rpm: Some(1650),
            ..Default::default()
        }
    }

    #[test]
    fn empty_state_when_no_gpus_detected() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot::default();
        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &[], &ui, false);

        let model = build_gpu_tab_model(&ctx);
        assert_eq!(model.selectors, Vec::new());
        assert_eq!(model.selected_key, None);
        assert!(matches!(model.body, GpuDetailBody::Empty { .. }));

        // Smoke-test iced widget construction.
        let _el = view(&ctx);
    }

    #[test]
    fn multi_gpu_selector_stable_keys_selection_and_stale_fallback() {
        let config = PulseConfig::default();
        let snap = SystemSnapshot {
            nvidia_gpus: vec![sample_active_nvidia()],
            drm_gpus: vec![sample_intel_igpu(), sample_amd_dgpu()],
            ..Default::default()
        };

        // 1. Default (`selected_gpu_key = None`) selects active primary NVIDIA GPU.
        let mut ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &[], &ui, false);
        let model = build_gpu_tab_model(&ctx);
        assert_eq!(model.selectors.len(), 3);
        assert_eq!(model.selectors[0].key, "nvml:0000:02:00.0");
        assert_eq!(model.selectors[0].label, "RTX 5090");
        assert!(model.selectors[0].selected);
        assert_eq!(model.selectors[1].key, "drm:card1");
        assert_eq!(model.selectors[1].label, "Intel iGPU");
        assert!(!model.selectors[1].selected);
        assert_eq!(model.selectors[2].key, "drm:card2");
        assert_eq!(model.selectors[2].label, "AMD dGPU");
        assert!(!model.selectors[2].selected);
        assert_eq!(model.selected_key.as_deref(), Some("nvml:0000:02:00.0"));
        assert!(matches!(model.body, GpuDetailBody::ActiveNvidia(_)));

        // 2. Selecting Intel iGPU explicitly honors `selected_gpu_key`.
        ui.selected_gpu_key = Some(String::from("drm:card1"));
        let ctx_intel = make_ctx(&config, &snap, &[], &ui, false);
        let model_intel = build_gpu_tab_model(&ctx_intel);
        assert_eq!(model_intel.selected_key.as_deref(), Some("drm:card1"));
        assert!(model_intel.selectors[1].selected);
        assert!(matches!(model_intel.body, GpuDetailBody::ActiveDrm(_)));

        // 3. Selecting AMD dGPU explicitly honors `selected_gpu_key`.
        ui.selected_gpu_key = Some(String::from("drm:card2"));
        let ctx_amd = make_ctx(&config, &snap, &[], &ui, false);
        let model_amd = build_gpu_tab_model(&ctx_amd);
        assert_eq!(model_amd.selected_key.as_deref(), Some("drm:card2"));
        assert!(model_amd.selectors[2].selected);
        assert!(matches!(model_amd.body, GpuDetailBody::ActiveDrm(_)));

        // 4. Stale key falls back cleanly to active/primary GPU.
        ui.selected_gpu_key = Some(String::from("nvml:0000:99:00.0"));
        let ctx_stale = make_ctx(&config, &snap, &[], &ui, false);
        let model_stale = build_gpu_tab_model(&ctx_stale);
        assert_eq!(
            model_stale.selected_key.as_deref(),
            Some("nvml:0000:02:00.0")
        );

        // 5. Hybrid host with sleeping NVIDIA + active Intel iGPU defaults to active Intel iGPU,
        //    while preserving clickable D3 NVIDIA selector pill.
        let hybrid_snap = SystemSnapshot {
            nvidia_gpus: vec![sample_sleeping_nvidia()],
            drm_gpus: vec![sample_intel_igpu()],
            ..Default::default()
        };
        ui.selected_gpu_key = None;
        let ctx_hybrid = make_ctx(&config, &hybrid_snap, &[], &ui, false);
        let model_hybrid = build_gpu_tab_model(&ctx_hybrid);
        assert_eq!(model_hybrid.selected_key.as_deref(), Some("drm:card1"));
        assert!(model_hybrid.selectors[0].label.contains("D3"));
        assert!(matches!(model_hybrid.body, GpuDetailBody::ActiveDrm(_)));

        // Selecting the sleeping NVIDIA pill shows the safe D3 view.
        ui.selected_gpu_key = Some(String::from("nvml:0000:02:00.0"));
        let ctx_hybrid_d3 = make_ctx(&config, &hybrid_snap, &[], &ui, false);
        let model_hybrid_d3 = build_gpu_tab_model(&ctx_hybrid_d3);
        assert_eq!(
            model_hybrid_d3.selected_key.as_deref(),
            Some("nvml:0000:02:00.0")
        );
        assert!(matches!(model_hybrid_d3.body, GpuDetailBody::Sleeping(_)));

        let _el = view(&ctx_hybrid_d3);
    }

    #[test]
    fn active_nvidia_renders_hero_clocks_pcie_power_bar_vram_media_and_throttle() {
        let mut config = PulseConfig::default();
        config.units.temp = TempUnit::Fahrenheit;
        config.units.size_standard = SizeStandard::Iec;

        let mut nv = sample_active_nvidia();
        nv.throttle_reasons =
            Some(NVML_THROTTLE_GPU_IDLE | NVML_THROTTLE_SW_POWER_CAP | NVML_THROTTLE_HW_THERMAL);

        let snap = SystemSnapshot {
            nvidia_gpus: vec![nv],
            ..Default::default()
        };
        let history = vec![
            HistoryPoint {
                gpu_percent: Some(40.0),
                ..Default::default()
            },
            HistoryPoint {
                gpu_percent: Some(72.0),
                ..Default::default()
            },
        ];
        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &history, &ui, false);
        let model = build_gpu_tab_model(&ctx);

        let GpuDetailBody::ActiveNvidia(m) = model.body else {
            panic!("expected ActiveNvidia model");
        };
        assert_eq!(m.title, "NVIDIA GeForce RTX 5090");
        assert_eq!(m.util_text, "72%");
        assert_eq!(m.temp_badge.0, "154°F");
        assert_eq!(m.pstate_badge.as_ref().map(|(s, _)| s.as_str()), Some("P0"));
        assert!(m.metadata_subtitle.contains("595.45.04"));
        assert!(m.metadata_subtitle.contains("0000:02:00.0"));

        let throttle = m.throttle.expect("non-idle throttle flags decoded");
        assert_eq!(throttle.severity, AlertSeverity::Critical);
        assert!(throttle.summary.contains("HW Thermal"));
        assert!(throttle.summary.contains("Power Cap"));

        assert_eq!(m.graphics_clock_text, "2520 MHz");
        assert_eq!(m.memory_clock_text, "14001 MHz");
        assert_eq!(m.sm_clock_text.as_deref(), Some("2520 MHz"));
        assert_eq!(m.pcie_tx_text, "12.5 MiB/s");
        assert_eq!(m.pcie_rx_text, "1.50 GiB/s");
        assert_eq!(m.encoder_util_text, "18%");
        assert_eq!(m.decoder_util_text, "6%");

        let power_bar = m.power.bar.expect("power limit bar present");
        assert!((power_bar.ratio - (315.4 / 450.0)).abs() < 1e-3);
        assert_eq!(m.power.summary_right, "315.4W / 450W");
        assert_eq!(m.power.fan_speed_text.as_deref(), Some("54%"));
        assert!(m.power.hotspot_temp_text.is_some());
        assert!(m.power.unavailable_note.is_none());

        let vram = m.vram.expect("VRAM breakdown present");
        assert_eq!(vram.used_text, "12.0 GiB");
        assert_eq!(vram.free_text, "20.0 GiB");
        assert_eq!(vram.total_text, "32.0 GiB");
        assert!((vram.bar.ratio - 0.375).abs() < 1e-3);
        assert!(m.sparkline.is_some());

        let _el = view(&ctx);
    }

    #[test]
    fn active_nvidia_handles_post_wake_filtered_power_and_idle_throttle_cleanly() {
        let config = PulseConfig::default();
        let mut nv = sample_active_nvidia();
        nv.power_draw_watts = None;
        nv.power_limit_watts = Some(175.0);
        nv.sm_clock_mhz = None;
        nv.fan_speed_percent = None;
        nv.throttle_reasons = Some(NVML_THROTTLE_GPU_IDLE);

        let snap = SystemSnapshot {
            nvidia_gpus: vec![nv],
            ..Default::default()
        };
        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &snap, &[], &ui, false);
        let model = build_gpu_tab_model(&ctx);

        let GpuDetailBody::ActiveNvidia(m) = model.body else {
            panic!("expected ActiveNvidia model");
        };
        assert!(m.throttle.is_none(), "GPU_IDLE bit must not warn");
        assert!(m.sm_clock_text.is_none());
        assert!(m.power.fan_speed_text.is_none());
        assert_eq!(m.power.draw_text, "--W");
        assert_eq!(m.power.summary_right, "--W / 175W");
        assert!(m.power.unavailable_note.is_some());
        let bar = m
            .power
            .bar
            .expect("power bar track retained when limit known");
        assert!(bar.ratio.abs() < f32::EPSILON);

        let _el = view(&ctx);
    }

    #[test]
    fn sleeping_d3_and_transitioning_views_never_expose_stale_dynamic_metrics() {
        let config = PulseConfig::default();
        let ui = TabUiState::new();

        // 1. NVIDIA SuspendedD3 with deliberately polluted dynamic fields.
        let snap_d3 = SystemSnapshot {
            nvidia_gpus: vec![sample_sleeping_nvidia()],
            ..Default::default()
        };
        let ctx_d3 = make_ctx(&config, &snap_d3, &[], &ui, false);
        let model_d3 = build_gpu_tab_model(&ctx_d3);
        let GpuDetailBody::Sleeping(s) = model_d3.body else {
            panic!("expected Sleeping safe view for SuspendedD3 NVIDIA GPU");
        };
        assert_eq!(s.badge_label, "Sleeping (D3)");
        assert_eq!(s.status_code, "D3cold");
        assert!(s.explanation.contains("Zero NVML queries"));
        assert!(
            s.identity_rows
                .iter()
                .any(|(k, v)| k == "PCI Address" && v == "0000:02:00.0")
        );
        assert!(
            s.identity_rows
                .iter()
                .any(|(k, v)| k == "VRAM Capacity" && v == "12 GiB")
        );
        assert!(
            !s.identity_rows
                .iter()
                .any(|(k, _)| k.contains("Clock") || k.contains("Power"))
        );
        let _el_d3 = view(&ctx_d3);

        // 2. NVIDIA Transitioning (`Waking…`).
        let mut waking_nv = sample_sleeping_nvidia();
        waking_nv.power_state = GpuPowerState::Transitioning;
        let snap_waking = SystemSnapshot {
            nvidia_gpus: vec![waking_nv],
            ..Default::default()
        };
        let ctx_waking = make_ctx(&config, &snap_waking, &[], &ui, false);
        let model_waking = build_gpu_tab_model(&ctx_waking);
        let GpuDetailBody::Sleeping(w) = model_waking.body else {
            panic!("expected Sleeping/Waking safe view for Transitioning NVIDIA GPU");
        };
        assert_eq!(w.badge_label, "Waking…");
        assert!(w.accent_border.is_some());
        let _el_waking = view(&ctx_waking);

        // 3. DRM SuspendedD3.
        let mut sleeping_amd = sample_amd_dgpu();
        sleeping_amd.power_state = GpuPowerState::SuspendedD3;
        let snap_drm_d3 = SystemSnapshot {
            drm_gpus: vec![sleeping_amd],
            ..Default::default()
        };
        let ctx_drm_d3 = make_ctx(&config, &snap_drm_d3, &[], &ui, false);
        let model_drm_d3 = build_gpu_tab_model(&ctx_drm_d3);
        let GpuDetailBody::Sleeping(drm_s) = model_drm_d3.body else {
            panic!("expected Sleeping safe view for SuspendedD3 DRM GPU");
        };
        assert_eq!(drm_s.badge_label, "Sleeping (D3)");
        assert!(
            drm_s
                .identity_rows
                .iter()
                .any(|(k, v)| k == "DRM Card" && v == "card2")
        );
        assert!(
            drm_s
                .identity_rows
                .iter()
                .any(|(k, v)| k == "VRAM Capacity" && v == "24 GiB")
        );
        let _el_drm_d3 = view(&ctx_drm_d3);
    }

    #[test]
    fn active_drm_intel_amd_fdinfo_opt_in_and_flatpak_banner_states() {
        let ui = TabUiState::new();

        // 1. Intel iGPU with fdinfo disabled (`!in_flatpak`).
        let mut config = PulseConfig {
            enable_gpu_fdinfo: false,
            ..Default::default()
        };
        let snap_intel = SystemSnapshot {
            drm_gpus: vec![sample_intel_igpu()],
            ..Default::default()
        };
        let ctx_off = make_ctx(&config, &snap_intel, &[], &ui, false);
        let model_off = build_gpu_tab_model(&ctx_off);
        let GpuDetailBody::ActiveDrm(m_off) = model_off.body else {
            panic!("expected ActiveDrm model");
        };
        assert!(!m_off.fdinfo_enabled);
        assert_eq!(m_off.fdinfo_state, FdinfoState::DisabledOptIn);
        assert_eq!(m_off.hero_value, "400 MHz");
        assert!(
            m_off
                .clock_rows
                .iter()
                .any(|(k, v)| k == "Actual Clock" && v == "400 MHz")
        );
        assert!(
            m_off
                .clock_rows
                .iter()
                .any(|(k, v)| k == "Current Clock" && v == "450 MHz")
        );
        assert!(
            m_off
                .clock_rows
                .iter()
                .any(|(k, v)| k == "Min / Max Clock" && v == "300 – 2350 MHz")
        );
        assert!(m_off.clock_rows.iter().any(|(k, _)| k == "GT0 (Render)"));
        assert!(m_off.clock_rows.iter().any(|(k, _)| k == "GT1 (Media)"));
        let _ = view(&ctx_off);

        // 2. Intel iGPU with fdinfo enabled but idle (zero active DRM clients).
        config.enable_gpu_fdinfo = true;
        let ctx_idle = make_ctx(&config, &snap_intel, &[], &ui, false);
        let model_idle = build_gpu_tab_model(&ctx_idle);
        let GpuDetailBody::ActiveDrm(m_idle) = model_idle.body else {
            panic!("expected ActiveDrm model");
        };
        assert!(m_idle.fdinfo_enabled);
        assert_eq!(m_idle.fdinfo_state, FdinfoState::EnabledIdle);
        let _ = view(&ctx_idle);

        // 3. AMD dGPU with fdinfo enabled + multiple engines + VRAM/GTT breakdown.
        let mut amd = sample_amd_dgpu();
        amd.fdinfo_engines = vec![
            DrmEngineUsage {
                name: String::from("copy"),
                busy_percent: 4.5,
            },
            DrmEngineUsage {
                name: String::from("render"),
                busy_percent: 62.0,
            },
            DrmEngineUsage {
                name: String::from("video"),
                busy_percent: 15.2,
            },
            DrmEngineUsage {
                name: String::from("compute"),
                busy_percent: 28.0,
            },
        ];
        let snap_amd = SystemSnapshot {
            drm_gpus: vec![amd],
            ..Default::default()
        };
        let ctx_amd = make_ctx(&config, &snap_amd, &[], &ui, false);
        let model_amd = build_gpu_tab_model(&ctx_amd);
        let GpuDetailBody::ActiveDrm(m_amd) = model_amd.body else {
            panic!("expected ActiveDrm model for AMD dGPU");
        };
        assert_eq!(m_amd.hero_value, "62%");
        let vram = m_amd.vram.expect("AMD VRAM bar present");
        assert_eq!(vram.used_text, "8.0 GiB");
        assert_eq!(vram.free_text, "16.0 GiB");
        assert_eq!(vram.total_text, "24.0 GiB");
        assert!(vram.gtt_summary.is_some());

        let FdinfoState::EnabledEngines(engines) = m_amd.fdinfo_state else {
            panic!("expected EnabledEngines");
        };
        let labels: Vec<&str> = engines.iter().map(|e| e.label.as_str()).collect();
        assert_eq!(labels, vec!["Render", "Compute", "Video", "Copy"]);
        assert_eq!(engines[0].busy_text, "62.0%");
        let _el_amd = view(&ctx_amd);

        // 4. Flatpak sandbox overrides fdinfo body with Flatpak isolation banner.
        let ctx_flatpak = make_ctx(&config, &snap_amd, &[], &ui, true);
        let model_flatpak = build_gpu_tab_model(&ctx_flatpak);
        let GpuDetailBody::ActiveDrm(m_fp) = model_flatpak.body else {
            panic!("expected ActiveDrm model in Flatpak");
        };
        assert_eq!(m_fp.fdinfo_state, FdinfoState::FlatpakIsolated);
        let _el_fp = view(&ctx_flatpak);
    }

    #[test]
    fn pcie_formatting_throttle_decoding_and_duplicate_gpu_disambiguation() {
        assert_eq!(format_pcie_kib_per_sec(None), "-- KiB/s");
        assert_eq!(format_pcie_kib_per_sec(Some(0)), "0 KiB/s");
        assert_eq!(format_pcie_kib_per_sec(Some(1023)), "1023 KiB/s");
        assert_eq!(format_pcie_kib_per_sec(Some(1024)), "1.0 MiB/s");
        assert_eq!(format_pcie_kib_per_sec(Some(12_800)), "12.5 MiB/s");
        assert_eq!(format_pcie_kib_per_sec(Some(1_048_576)), "1.00 GiB/s");

        let config = PulseConfig::default();
        let resolved = ColorResolver::from_theme_config(ThemeContext::cosmic_dark(), &config.theme)
            .resolve_module(ModuleId::Gpu, &config.theme, None);
        assert!(decode_throttle_indicator(None, &resolved).is_none());
        assert!(decode_throttle_indicator(Some(0), &resolved).is_none());
        assert!(decode_throttle_indicator(Some(NVML_THROTTLE_GPU_IDLE), &resolved).is_none());

        let power_cap =
            decode_throttle_indicator(Some(NVML_THROTTLE_SW_POWER_CAP), &resolved).expect("warn");
        assert_eq!(power_cap.severity, AlertSeverity::Warn);
        assert_eq!(power_cap.summary, "Power Cap");

        let power_brake = decode_throttle_indicator(Some(NVML_THROTTLE_HW_POWER_BRAKE), &resolved)
            .expect("critical");
        assert_eq!(power_brake.severity, AlertSeverity::Critical);
        assert_eq!(power_brake.summary, "Power Brake");

        let unknown = decode_throttle_indicator(Some(1 << 20), &resolved).expect("unknown bit");
        assert_eq!(unknown.severity, AlertSeverity::Warn);
        assert_eq!(unknown.summary, "Flags 0x100000");

        // Dual identical NVIDIA GPUs disambiguate selector pills by PCI BDF.
        let mut gpu2 = sample_active_nvidia();
        gpu2.index = 1;
        gpu2.pci_bus_id = String::from("0000:05:00.0");
        let dual_snap = SystemSnapshot {
            nvidia_gpus: vec![sample_active_nvidia(), gpu2],
            ..Default::default()
        };
        let ui = TabUiState::new();
        let ctx = make_ctx(&config, &dual_snap, &[], &ui, false);
        let model = build_gpu_tab_model(&ctx);
        assert_eq!(model.selectors.len(), 2);
        assert_ne!(model.selectors[0].key, model.selectors[1].key);
        assert_ne!(model.selectors[0].label, model.selectors[1].label);
        assert!(model.selectors[0].label.contains("02:00.0"));
        assert!(model.selectors[1].label.contains("05:00.0"));
    }

    #[test]
    fn units_thresholds_long_d3_pill_suffix_gtt_fallback_and_engine_names() {
        // 1. SI units & critical thermal/utilization alert elevation on NVIDIA.
        let mut config = PulseConfig::default();
        config.units.size_standard = SizeStandard::Si;
        config.units.temp = TempUnit::Celsius;
        let mut hot_nv = sample_active_nvidia();
        hot_nv.temperature_celsius = Some(92.0);
        hot_nv.gpu_util_percent = Some(98);
        hot_nv.vram_used_bytes = Some(10_000_000_000);
        hot_nv.vram_total_bytes = Some(32_000_000_000);
        hot_nv.vram_free_bytes = None;
        let snap_hot = SystemSnapshot {
            nvidia_gpus: vec![hot_nv],
            ..Default::default()
        };
        let ui = TabUiState::new();
        let ctx_hot = make_ctx(&config, &snap_hot, &[], &ui, false);
        let model_hot = build_gpu_tab_model(&ctx_hot);
        let GpuDetailBody::ActiveNvidia(m_hot) = model_hot.body else {
            panic!("expected ActiveNvidia");
        };
        assert_eq!(m_hot.temp_badge.0, "92°C");
        assert!(m_hot.accent_border.is_some());
        let vram = m_hot.vram.expect("VRAM breakdown");
        assert_eq!(vram.used_text, "10.0 GB");
        assert_eq!(vram.free_text, "22.0 GB");
        assert_eq!(vram.total_text, "32.0 GB");
        let _ = view(&ctx_hot);

        // 2. Very long sleeping GPU name preserves `" · D3"` and `" · Waking"` suffixes cleanly.
        let mut long_d3 = sample_sleeping_nvidia();
        long_d3.name = String::from("NVIDIA RTX 6000 Ada Generation Workstation Edition");
        let mut long_waking = long_d3.clone();
        long_waking.index = 1;
        long_waking.pci_bus_id = String::from("0000:04:00.0");
        long_waking.power_state = GpuPowerState::Transitioning;
        let snap_long = SystemSnapshot {
            nvidia_gpus: vec![long_d3, long_waking],
            ..Default::default()
        };
        let ctx_long = make_ctx(&config, &snap_long, &[], &ui, false);
        let model_long = build_gpu_tab_model(&ctx_long);
        assert!(model_long.selectors[0].label.ends_with(" · D3"));
        assert!(model_long.selectors[0].label.chars().count() <= MAX_GPU_PILL_CHARS);
        assert!(model_long.selectors[1].label.ends_with(" · Waking"));
        assert!(model_long.selectors[1].label.chars().count() <= MAX_GPU_PILL_CHARS);

        // 3. DRM GPU with GTT only (no dedicated VRAM) renders GTT Memory breakdown card.
        let mut gtt_only = sample_intel_igpu();
        gtt_only.gtt_used_bytes = Some(2 * GIB);
        gtt_only.gtt_total_bytes = Some(16 * GIB);
        let snap_gtt = SystemSnapshot {
            drm_gpus: vec![gtt_only],
            ..Default::default()
        };
        let ctx_gtt = make_ctx(&config, &snap_gtt, &[], &ui, false);
        let model_gtt = build_gpu_tab_model(&ctx_gtt);
        let GpuDetailBody::ActiveDrm(m_gtt) = model_gtt.body else {
            panic!("expected ActiveDrm");
        };
        let gtt_vram = m_gtt.vram.expect("GTT fallback card present");
        assert_eq!(gtt_vram.title, "GTT Memory");
        assert!(gtt_vram.gtt_summary.is_none());
        let _ = view(&ctx_gtt);

        // 4. Engine display name formatting covers standard and custom hyphen/underscore names.
        assert_eq!(format_drm_engine_name("video-enhance"), "Video Enhance");
        assert_eq!(format_drm_engine_name("sdma"), "DMA Copy");
        assert_eq!(format_drm_engine_name("vcn_dec"), "Decode");
        assert_eq!(format_drm_engine_name("custom_media-0"), "Custom Media 0");
    }
}

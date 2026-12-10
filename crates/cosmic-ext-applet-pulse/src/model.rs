// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Quantized panel view model, `PanelRenderKey` dirty-gate, and `ColorResolver`
//! bridge transforming [`SystemSnapshot`] + [`RingBuffer<HistoryPoint>`] +
//! [`PulseConfig`] into zero-wobble top-bar pills with minimal heap traffic.

use std::sync::Arc;

use pulse_config::{
    AlertSeverity, BatteryPillConfig, ColorResolver, ColorSpec, CpuPillConfig, CpuTempDisplay,
    D3SleepMode, FanSensorPillConfig, FanSensorTarget, GpuPillConfig, GpuSelector,
    MemoryDisplayMode, MemoryPillConfig, MetricThresholdInput, ModuleColorOverride, ModuleId,
    NetworkPillConfig, PillVisual, PresetSwatch, PulseConfig, ResolvedModuleColors, Rgba8,
    SeparatorStyle, SizeStandard, StoragePillConfig, TabId, ThemeConfig, ThemeContext, TopBarItem,
    auto_adjust_contrast,
};
use pulse_telemetry::{
    BatteryStatus, DrmGpuSnapshot, GpuPowerState, HistoryPoint, NvidiaGpuSnapshot, RingBuffer,
    SensorKind, SystemSnapshot,
};

use crate::fl;
use crate::format::{
    A11yStr, PanelStr, fmt_all_fans, fmt_bytes_compact, fmt_cpu_freq_mhz, fmt_duration_short,
    fmt_fan_rpm, fmt_gpu_freq_mhz, fmt_hwmon_sensor, fmt_load_avg, fmt_net_rate, fmt_percent,
    fmt_storage_rate, fmt_swap_compact, fmt_temp, fmt_used_of_total, fmt_watts, fmt_zram_ratio,
};
use crate::icons::PulseIcon;

/// Number of quantized horizontal history samples rendered in panel sparklines.
pub(crate) const SPARKLINE_BINS: usize = 18;

/// Maximum per-core equalizer mini-bars rendered inside a compact panel slot.
pub(crate) const MAX_CORE_BARS: usize = 16;

/// Maximum text segments inside a single top-bar pill (supports `GpuSelector::Both` with all 5 metrics).
pub(crate) const MAX_PILL_SEGMENTS: usize = 10;

/// Maximum quantization level for sparkline and per-core mini-bar heights (`0..=16`).
const SPARKLINE_LEVELS: f32 = 16.0;

/// Maximum quantization level for bars and radial rings (`0..=64`).
const LEVEL_STEPS: f32 = 64.0;

/// Compact copyable dirty bitmask telling the UI which per-pill `canvas::Cache`s to clear.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DirtyVisualMask {
    bits: u64,
    overflow_dirty: bool,
}

impl DirtyVisualMask {
    /// Marks every pill visual as dirty (e.g. after config or theme change).
    pub(crate) const ALL: Self = Self {
        bits: u64::MAX,
        overflow_dirty: true,
    };

    /// No pill visuals need redrawing.
    pub(crate) const NONE: Self = Self {
        bits: 0,
        overflow_dirty: false,
    };

    /// Marks visual slot `index` as dirty.
    pub(crate) fn mark(&mut self, index: usize) {
        if index < 64 {
            self.bits |= 1_u64 << index;
        } else {
            self.overflow_dirty = true;
        }
    }

    /// Returns `true` if visual slot `index` needs its `canvas::Cache` cleared.
    pub(crate) const fn is_dirty(self, index: usize) -> bool {
        if index < 64 {
            (self.bits & (1_u64 << index)) != 0
        } else {
            self.overflow_dirty
        }
    }
}

/// Quantized visual signature for one top-bar item used for dirty-gate & cache invalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum VisualRenderKey {
    /// No inline canvas visual.
    None,
    /// Single level visual (`Bar` or `RadialRing`), quantized `0..=64`.
    Level {
        kind: PillVisual,
        level: u8,
        stroke: Rgba8,
        track: Rgba8,
    },
    /// Sparkline (`SparklineArea` or `SparklineLine`) with quantized `0..=16` bins.
    Sparkline {
        area: bool,
        len: u8,
        bins: [u8; SPARKLINE_BINS],
        stroke: Rgba8,
        fill_alpha_u8: u8,
    },
    /// Per-core equalizer bars with up to `MAX_CORE_BARS` quantized `0..=16` bins.
    PerCoreBars {
        len: u8,
        bins: [u8; MAX_CORE_BARS],
        stroke: Rgba8,
        track: Rgba8,
    },
}

/// Fixed-capacity stack list of formatted colored text segments inside a pill.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) struct PillSegment {
    pub(crate) text: PanelStr,
    pub(crate) color: Rgba8,
}

/// Quantized key for a single top-bar item; identical keys guarantee zero visual change.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ItemRenderKey {
    pub(crate) visible: bool,
    pub(crate) icon: Option<(PulseIcon, Rgba8)>,
    pub(crate) label: Option<(PanelStr, Rgba8)>,
    pub(crate) segment_count: u8,
    pub(crate) segments: [PillSegment; MAX_PILL_SEGMENTS],
    pub(crate) pill_bg: Rgba8,
    pub(crate) pill_border: Rgba8,
    pub(crate) visual: VisualRenderKey,
}

/// Complete quantized top-bar render key evaluated by the poller dirty-gate.
///
/// While the popover is closed, if two consecutive sweeps yield equal
/// `PanelRenderKey` values, `pulse-poller` emits NO UI message at all —
/// preventing every `tiny-skia` rasterization, `softbuffer` blit, and Wayland commit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PanelRenderKey {
    pub(crate) generation: u64,
    pub(crate) unified_bg: Rgba8,
    pub(crate) unified_border: Rgba8,
    pub(crate) separator_color: Rgba8,
    pub(crate) items: Vec<ItemRenderKey>,
}

/// Ready-to-render visual payload consumed by [`crate::visuals`] canvas programs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum VisualData {
    None,
    Bar {
        ratio: f32,
        stroke: Rgba8,
        track: Rgba8,
    },
    RadialRing {
        ratio: f32,
        stroke: Rgba8,
        track: Rgba8,
    },
    Sparkline {
        area: bool,
        len: usize,
        values: [f32; SPARKLINE_BINS],
        stroke: Rgba8,
        fill_alpha: f32,
    },
    PerCoreMiniBars {
        len: usize,
        values: [f32; MAX_CORE_BARS],
        stroke: Rgba8,
        track: Rgba8,
    },
}

/// Ready-to-render item inside [`PanelFrame`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PanelEntry {
    Pill(Box<PanelPillModel>),
    Separator(SeparatorStyle),
}

/// Pre-formatted, color-resolved data for one clickable telemetry pill on the top bar.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PanelPillModel {
    /// Stable index in `config.top_bar.items` (also indexes `canvas::Cache` and `active_pill`).
    pub(crate) item_index: usize,
    /// Target popover tab when clicked under `ClickBehavior::JumpToTab`.
    pub(crate) target_tab: TabId,
    /// Whether this pill is currently visible (honors hide-when-zero / D3 / auto-hide).
    pub(crate) visible: bool,
    /// Optional symbolic icon and its resolved tint color.
    pub(crate) icon: Option<(PulseIcon, Rgba8)>,
    /// Optional short label prefix and color.
    pub(crate) label: Option<(PanelStr, Rgba8)>,
    /// Number of active formatted readout segments (`0..=MAX_PILL_SEGMENTS`).
    pub(crate) segment_count: usize,
    /// Formatted readout segments stored inline on the stack.
    pub(crate) segments: [PillSegment; MAX_PILL_SEGMENTS],
    /// Whether to stack secondary readouts in a compact 2-line column.
    pub(crate) stacked_two_line: bool,
    /// Resolved pill container background (used in `Individual` mode).
    pub(crate) pill_bg: Rgba8,
    /// Resolved pill container border (used in `Individual` mode).
    pub(crate) pill_border: Rgba8,
    /// Inline graphical micro-visual payload.
    pub(crate) visual: VisualData,
    /// Accessible concise label for screen readers / tooltips.
    pub(crate) a11y_summary: A11yStr,
}

impl PanelPillModel {
    /// Returns the slice of active formatted text segments.
    pub(crate) fn active_segments(&self) -> &[PillSegment] {
        &self.segments[..self.segment_count]
    }
}

/// Complete pre-formatted top-bar frame delivered from `pulse-poller` to the UI thread.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PanelFrame {
    pub(crate) generation: u64,
    pub(crate) config: Arc<PulseConfig>,
    pub(crate) unified_bg: Rgba8,
    pub(crate) unified_border: Rgba8,
    pub(crate) separator_color: Rgba8,
    pub(crate) entries: Vec<PanelEntry>,
}

impl Default for PanelFrame {
    fn default() -> Self {
        Self {
            generation: 0,
            config: Arc::new(PulseConfig::default()),
            unified_bg: Rgba8::TRANSPARENT,
            unified_border: Rgba8::TRANSPARENT,
            separator_color: Rgba8::rgb(128, 128, 128),
            entries: Vec::new(),
        }
    }
}

/// Builds a [`PanelFrame`] and its quantized [`PanelRenderKey`] + per-item [`VisualRenderKey`]s
/// from the latest telemetry snapshot, 60s history ring, configuration, and COSMIC theme context.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_panel_frame(
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &Arc<PulseConfig>,
    theme_ctx: ThemeContext,
    generation: u64,
) -> (PanelFrame, PanelRenderKey, Vec<VisualRenderKey>) {
    let resolver = ColorResolver::from_theme_config(theme_ctx, &config.theme);
    let palette = resolver.palette();

    // Unified bar surface/border strictly follows global overrides + palette defaults
    // (never hijacked by a single module's `module_overrides[Cpu]` entry).
    let unified_bg = resolver.resolve(
        &config
            .theme
            .global_override
            .pill_bg
            .unwrap_or(ColorSpec::Preset(PresetSwatch::Surface)),
        None,
    );
    let unified_border = resolver.resolve(
        &config
            .theme
            .global_override
            .pill_border
            .unwrap_or(ColorSpec::Preset(PresetSwatch::Border)),
        None,
    );
    let separator_color = palette.border;

    let item_count = config.top_bar.items.len();
    let mut entries = Vec::with_capacity(item_count);
    let mut item_keys = Vec::with_capacity(item_count);
    let mut visual_keys = Vec::with_capacity(item_count);

    for (idx, item) in config.top_bar.items.iter().enumerate() {
        match item {
            TopBarItem::Separator(style) => {
                entries.push(PanelEntry::Separator(*style));
                item_keys.push(ItemRenderKey {
                    visible: true,
                    icon: None,
                    label: None,
                    segment_count: 0,
                    segments: [PillSegment::default(); MAX_PILL_SEGMENTS],
                    pill_bg: Rgba8::TRANSPARENT,
                    pill_border: Rgba8::TRANSPARENT,
                    visual: VisualRenderKey::None,
                });
                visual_keys.push(VisualRenderKey::None);
            }
            TopBarItem::Cpu(cfg) => {
                let (pill, key) =
                    build_cpu_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Gpu(cfg) => {
                let (pill, key) =
                    build_gpu_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Memory(cfg) => {
                let (pill, key) =
                    build_memory_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::FanSensor(cfg) => {
                let (pill, key) = build_fan_sensor_pill(idx, cfg, snapshot, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Storage(cfg) => {
                let (pill, key) =
                    build_storage_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Network(cfg) => {
                let (pill, key) =
                    build_network_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Battery(cfg) => {
                let (pill, key) =
                    build_battery_pill(idx, cfg, snapshot, history_60s, config, &resolver);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
        }
    }

    let frame = PanelFrame {
        generation,
        config: Arc::clone(config),
        unified_bg,
        unified_border,
        separator_color,
        entries,
    };
    let render_key = PanelRenderKey {
        generation,
        unified_bg,
        unified_border,
        separator_color,
        items: item_keys,
    };

    (frame, render_key, visual_keys)
}

/// Computes the [`DirtyVisualMask`] between previous and new per-item [`VisualRenderKey`] slices.
pub(crate) fn diff_visual_keys(
    prev: &[VisualRenderKey],
    next: &[VisualRenderKey],
    generation_changed: bool,
) -> DirtyVisualMask {
    if generation_changed || prev.len() != next.len() {
        return DirtyVisualMask::ALL;
    }
    let mut mask = DirtyVisualMask::NONE;
    for (idx, (a, b)) in prev.iter().zip(next.iter()).enumerate() {
        if a != b {
            mask.mark(idx);
        }
    }
    mask
}

// ============================================================================
// Per-Module Pill Builders
// ============================================================================

fn push_segment(
    segments: &mut [PillSegment; MAX_PILL_SEGMENTS],
    count: &mut usize,
    text: PanelStr,
    color: Rgba8,
) {
    if *count < MAX_PILL_SEGMENTS {
        segments[*count] = PillSegment { text, color };
        *count += 1;
    }
}

fn merged_override(theme: &ThemeConfig, module: ModuleId) -> ModuleColorOverride {
    theme.module_overrides.get(&module).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

const fn is_threshold_spec(spec: Option<&ColorSpec>) -> bool {
    matches!(spec, Some(ColorSpec::Threshold { .. }))
}

fn severity_text_color(
    colors: &ResolvedModuleColors,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return colors.primary_text;
    }
    match severity {
        AlertSeverity::Normal => colors.primary_text,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

fn severity_accent_color(
    colors: &ResolvedModuleColors,
    base: Rgba8,
    severity: AlertSeverity,
    custom_threshold: bool,
) -> Rgba8 {
    if custom_threshold {
        return base;
    }
    match severity {
        AlertSeverity::Normal => base,
        AlertSeverity::Warn => colors.warn,
        AlertSeverity::Critical => colors.critical,
    }
}

fn parse_label(label: Option<&str>, color: Rgba8) -> Option<(PanelStr, Rgba8)> {
    label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| (PanelStr::from_str_trunc(s), color))
}

/// Builds an accessible screen-reader summary strictly from fields already quantized
/// into [`ItemRenderKey`] (`label`, `segments`, `visual`) so dirty-gate skipping remains exact.
fn build_a11y_summary(
    prefix: &str,
    label: Option<&(PanelStr, Rgba8)>,
    segments: &[PillSegment],
    visual: VisualData,
) -> A11yStr {
    let mut out = A11yStr::new();
    let head = label.map_or(prefix, |(lbl, _)| lbl.as_str());

    if !segments.is_empty() {
        out.push_str_trunc(head);
        for seg in segments {
            out.push_str_trunc(" ");
            out.push_str_trunc(seg.text.as_str());
        }
    } else if let VisualData::Bar { ratio, .. } | VisualData::RadialRing { ratio, .. } = visual {
        out.push_str_trunc(head);
        out.push_str_trunc(" ");
        let pct = fmt_percent(Some(ratio * 100.0), 0);
        out.push_str_trunc(pct.as_str());
    } else {
        out.push_str_trunc(&fl!("panel-a11y-telemetry", prefix = head));
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn finalize_pill(
    item_index: usize,
    target_tab: TabId,
    visible: bool,
    icon: Option<(PulseIcon, Rgba8)>,
    label: Option<(PanelStr, Rgba8)>,
    segment_count: usize,
    segments: &[PillSegment; MAX_PILL_SEGMENTS],
    stacked_two_line: bool,
    colors: &ResolvedModuleColors,
    visual: VisualData,
    visual_key: VisualRenderKey,
    a11y_prefix: &str,
) -> (PanelPillModel, ItemRenderKey) {
    let a11y_summary = build_a11y_summary(
        a11y_prefix,
        label.as_ref(),
        &segments[..segment_count],
        visual,
    );

    #[allow(clippy::cast_possible_truncation)]
    let key = ItemRenderKey {
        visible,
        icon: visible.then_some(icon).flatten(),
        label: visible.then_some(label).flatten(),
        segment_count: if visible { segment_count as u8 } else { 0 },
        segments: if visible {
            *segments
        } else {
            [PillSegment::default(); MAX_PILL_SEGMENTS]
        },
        pill_bg: if visible {
            colors.pill_bg
        } else {
            Rgba8::TRANSPARENT
        },
        pill_border: if visible {
            colors.pill_border
        } else {
            Rgba8::TRANSPARENT
        },
        visual: if visible {
            visual_key
        } else {
            VisualRenderKey::None
        },
    };

    let pill = PanelPillModel {
        item_index,
        target_tab,
        visible,
        icon,
        label,
        segment_count,
        segments: *segments,
        stacked_two_line,
        pill_bg: if visible {
            colors.pill_bg
        } else {
            Rgba8::TRANSPARENT
        },
        pill_border: if visible {
            colors.pill_border
        } else {
            Rgba8::TRANSPARENT
        },
        visual,
        a11y_summary,
    };

    (pill, key)
}

fn disabled_pill(
    idx: usize,
    target_tab: TabId,
    stacked_two_line: bool,
    a11y_prefix: &str,
) -> (PanelPillModel, ItemRenderKey) {
    let a11y_summary = A11yStr::from_str_trunc(&fl!("panel-a11y-disabled", prefix = a11y_prefix));

    let key = ItemRenderKey {
        visible: false,
        icon: None,
        label: None,
        segment_count: 0,
        segments: [PillSegment::default(); MAX_PILL_SEGMENTS],
        pill_bg: Rgba8::TRANSPARENT,
        pill_border: Rgba8::TRANSPARENT,
        visual: VisualRenderKey::None,
    };
    let pill = PanelPillModel {
        item_index: idx,
        target_tab,
        visible: false,
        icon: None,
        label: None,
        segment_count: 0,
        segments: [PillSegment::default(); MAX_PILL_SEGMENTS],
        stacked_two_line,
        pill_bg: Rgba8::TRANSPARENT,
        pill_border: Rgba8::TRANSPARENT,
        visual: VisualData::None,
        a11y_summary,
    };
    (pill, key)
}

#[allow(clippy::too_many_lines)]
fn build_cpu_pill(
    idx: usize,
    cfg: &CpuPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Cpu,
            cfg.stacked_two_line,
            &fl!("panel-pill-cpu"),
        );
    }
    let usage = snapshot.cpu.usage_percent;
    let temp_c = match cfg.temp_mode {
        CpuTempDisplay::Off => None,
        CpuTempDisplay::Package => snapshot.cpu.coretemp.package_celsius,
        CpuTempDisplay::MaxCore => snapshot
            .cpu
            .coretemp
            .core_temps
            .iter()
            .map(|r| r.celsius)
            .filter(|v| v.is_finite())
            .reduce(f32::max)
            .or(snapshot.cpu.coretemp.package_celsius),
    };

    let usage_sev = usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.cpu_usage.evaluate_high(v)
    });
    let temp_sev = temp_c.map_or(AlertSeverity::Normal, |v| {
        config.alerts.cpu_temp_c.evaluate_high(v)
    });
    let overall_sev = usage_sev.max(temp_sev);

    let usage_metric = usage.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.cpu_usage.warn,
            config.alerts.cpu_usage.critical,
        )
    });
    let temp_metric = temp_c.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.cpu_temp_c.warn,
            config.alerts.cpu_temp_c.critical,
        )
    });
    let metric_input = if cfg.show_usage || cfg.temp_mode == CpuTempDisplay::Off {
        usage_metric
    } else {
        temp_metric
    };

    let ov = merged_override(&config.theme, ModuleId::Cpu);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(ModuleId::Cpu, &config.theme, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, overall_sev, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, overall_sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_usage {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(usage, cfg.decimal_places),
            severity_text_color(&colors, usage_sev, text_threshold),
        );
    }
    if cfg.temp_mode != CpuTempDisplay::Off {
        let temp_color = if text_threshold && cfg.show_usage {
            resolver
                .resolve_module(ModuleId::Cpu, &config.theme, temp_metric)
                .primary_text
        } else {
            severity_text_color(&colors, temp_sev, text_threshold)
        };
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_temp(temp_c, config.units.temp, cfg.decimal_places),
            temp_color,
        );
    }
    if cfg.show_freq {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_cpu_freq_mhz(snapshot.cpu.avg_freq_mhz),
            colors.secondary_text,
        );
    }
    if cfg.show_load {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_load_avg(snapshot.cpu.load_avg.map(|l| l.one)),
            colors.secondary_text,
        );
    }

    let ratio = if cfg.show_usage || cfg.temp_mode == CpuTempDisplay::Off {
        usage.unwrap_or(0.0) / 100.0
    } else {
        temp_c.unwrap_or(0.0) / 100.0
    };

    let (visual, visual_key) = match cfg.visual {
        PillVisual::PerCoreMiniBars => {
            build_per_core_visual(&snapshot.cpu.cores, stroke_color, colors.pill_border)
        }
        PillVisual::SparklineArea | PillVisual::SparklineLine => {
            let use_temp = !cfg.show_usage && cfg.temp_mode != CpuTempDisplay::Off;
            build_percent_sparkline(
                history_60s,
                cfg.visual == PillVisual::SparklineArea,
                stroke_color,
                colors.graph_fill_alpha,
                |pt| {
                    if use_temp {
                        pt.cpu_temp_celsius.map(|t| t / 100.0)
                    } else {
                        pt.cpu_percent.map(|p| p / 100.0)
                    }
                },
            )
        }
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Cpu,
        true,
        cfg.show_icon.then_some((PulseIcon::Cpu, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-cpu"),
    )
}

/// Normalized single-GPU reading extracted from either NVIDIA NVML or DRM sysfs.
struct SelectedGpu {
    suspended_d3: bool,
    usage_pct: Option<f32>,
    temp_c: Option<f32>,
    vram_used: Option<u64>,
    power_w: Option<f32>,
    freq_mhz: Option<u32>,
}

impl SelectedGpu {
    fn from_nvidia(gpu: &NvidiaGpuSnapshot) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let usage_pct = gpu.gpu_util_percent.map(|v| v as f32);
        Self {
            suspended_d3: gpu.power_state == GpuPowerState::SuspendedD3,
            usage_pct,
            temp_c: gpu.temperature_celsius,
            vram_used: gpu.vram_used_bytes,
            power_w: gpu.power_draw_watts,
            freq_mhz: gpu.graphics_clock_mhz,
        }
    }

    fn from_drm(gpu: &DrmGpuSnapshot) -> Self {
        Self {
            suspended_d3: gpu.power_state == GpuPowerState::SuspendedD3,
            usage_pct: gpu.gpu_busy_percent,
            temp_c: gpu.temperature_celsius,
            vram_used: gpu.vram_used_bytes,
            power_w: gpu.power_watts,
            freq_mhz: gpu.act_freq_mhz.or(gpu.cur_freq_mhz),
        }
    }
}

fn is_integrated_drm_driver(driver: &str) -> bool {
    driver == "i915" || driver == "xe"
}

fn find_dgpu(snapshot: &SystemSnapshot) -> Option<SelectedGpu> {
    if let Some(nv) = snapshot.nvidia_gpus.first() {
        return Some(SelectedGpu::from_nvidia(nv));
    }
    // Fall back to a discrete DRM GPU (e.g., dedicated AMD Radeon / Intel Arc with VRAM),
    // never misclassifying a lone Intel integrated iGPU as a discrete GPU.
    snapshot
        .drm_gpus
        .iter()
        .find(|g| !is_integrated_drm_driver(&g.driver) && g.vram_total_bytes.is_some_and(|v| v > 0))
        .or_else(|| {
            if snapshot.drm_gpus.len() > 1 {
                snapshot
                    .drm_gpus
                    .iter()
                    .find(|g| !is_integrated_drm_driver(&g.driver))
            } else {
                None
            }
        })
        .map(SelectedGpu::from_drm)
}

fn find_igpu(snapshot: &SystemSnapshot) -> Option<SelectedGpu> {
    snapshot
        .drm_gpus
        .iter()
        .find(|g| is_integrated_drm_driver(&g.driver) || g.vram_total_bytes.is_none())
        .or_else(|| snapshot.drm_gpus.first())
        .map(SelectedGpu::from_drm)
}

#[allow(clippy::too_many_arguments)]
fn append_gpu_segments(
    segments: &mut [PillSegment; MAX_PILL_SEGMENTS],
    seg_count: &mut usize,
    cfg: &GpuPillConfig,
    gpu: &SelectedGpu,
    config: &PulseConfig,
    colors: &ResolvedModuleColors,
    resolver: &ColorResolver,
    text_threshold: bool,
) {
    let has_text_fields =
        cfg.show_usage || cfg.show_temp || cfg.show_vram || cfg.show_power || cfg.show_freq;
    if gpu.suspended_d3 {
        if has_text_fields {
            push_segment(
                segments,
                seg_count,
                PanelStr::from_str_trunc(&fl!("panel-gpu-sleeping")),
                colors.secondary_text,
            );
        }
        return;
    }

    if cfg.show_usage {
        let sev = gpu.usage_pct.map_or(AlertSeverity::Normal, |v| {
            config.alerts.gpu_usage.evaluate_high(v)
        });
        let color = if text_threshold {
            let metric = gpu.usage_pct.map(|v| {
                MetricThresholdInput::new(
                    v,
                    config.alerts.gpu_usage.warn,
                    config.alerts.gpu_usage.critical,
                )
            });
            resolver
                .resolve_module(ModuleId::Gpu, &config.theme, metric)
                .primary_text
        } else {
            severity_text_color(colors, sev, false)
        };
        push_segment(
            segments,
            seg_count,
            fmt_percent(gpu.usage_pct, cfg.decimal_places),
            color,
        );
    }
    if cfg.show_temp {
        let sev = gpu.temp_c.map_or(AlertSeverity::Normal, |v| {
            config.alerts.gpu_temp_c.evaluate_high(v)
        });
        let color = if text_threshold {
            let metric = gpu.temp_c.map(|v| {
                MetricThresholdInput::new(
                    v,
                    config.alerts.gpu_temp_c.warn,
                    config.alerts.gpu_temp_c.critical,
                )
            });
            resolver
                .resolve_module(ModuleId::Gpu, &config.theme, metric)
                .primary_text
        } else {
            severity_text_color(colors, sev, false)
        };
        push_segment(
            segments,
            seg_count,
            fmt_temp(gpu.temp_c, config.units.temp, cfg.decimal_places),
            color,
        );
    }
    if cfg.show_vram {
        let missing = match config.units.size_standard {
            SizeStandard::Iec => "--GiB",
            SizeStandard::Si => "--GB",
        };
        let txt = gpu.vram_used.map_or_else(
            || PanelStr::from_str_trunc(missing),
            |b| fmt_bytes_compact(b, config.units.size_standard, cfg.decimal_places),
        );
        push_segment(segments, seg_count, txt, colors.secondary_text);
    }
    if cfg.show_power {
        push_segment(
            segments,
            seg_count,
            fmt_watts(gpu.power_w, cfg.decimal_places),
            colors.secondary_text,
        );
    }
    if cfg.show_freq {
        push_segment(
            segments,
            seg_count,
            fmt_gpu_freq_mhz(gpu.freq_mhz),
            colors.secondary_text,
        );
    }
}

#[allow(clippy::too_many_lines)]
fn build_gpu_pill(
    idx: usize,
    cfg: &GpuPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Gpu,
            cfg.stacked_two_line,
            &fl!("panel-pill-gpu"),
        );
    }
    let dgpu = find_dgpu(snapshot);
    let igpu = find_igpu(snapshot);

    let mut visible = true;
    let mut is_dimmed_sleep = false;
    let primary_gpu: Option<SelectedGpu>;
    let secondary_gpu: Option<SelectedGpu>;

    match cfg.selector {
        GpuSelector::Igpu => {
            primary_gpu = igpu;
            secondary_gpu = None;
        }
        GpuSelector::Dgpu | GpuSelector::Auto => {
            match dgpu {
                Some(d) if d.suspended_d3 => match cfg.d3_sleep_mode {
                    D3SleepMode::HidePill => {
                        visible = false;
                        primary_gpu = None;
                    }
                    D3SleepMode::DimZzz => {
                        is_dimmed_sleep = true;
                        primary_gpu = Some(d);
                    }
                    D3SleepMode::ShowIgpu => {
                        if let Some(i) = igpu {
                            primary_gpu = Some(i);
                        } else {
                            is_dimmed_sleep = true;
                            primary_gpu = Some(d);
                        }
                    }
                },
                Some(d) => primary_gpu = Some(d),
                None => {
                    primary_gpu = if cfg.selector == GpuSelector::Auto {
                        igpu
                    } else {
                        None
                    };
                }
            }
            secondary_gpu = None;
        }
        GpuSelector::Both => {
            if let Some(d) = dgpu {
                primary_gpu = Some(d);
                secondary_gpu = igpu;
            } else {
                // Single-iGPU host: avoid rendering the same iGPU twice.
                primary_gpu = igpu;
                secondary_gpu = None;
            }
        }
    }

    let usage_pct = primary_gpu
        .as_ref()
        .and_then(|g| g.usage_pct)
        .or_else(|| secondary_gpu.as_ref().and_then(|g| g.usage_pct));
    let temp_c = primary_gpu
        .as_ref()
        .and_then(|g| g.temp_c)
        .or_else(|| secondary_gpu.as_ref().and_then(|g| g.temp_c));

    let max_usage = [
        primary_gpu.as_ref().and_then(|g| g.usage_pct),
        secondary_gpu.as_ref().and_then(|g| g.usage_pct),
    ]
    .into_iter()
    .flatten()
    .reduce(f32::max);
    let max_temp = [
        primary_gpu.as_ref().and_then(|g| g.temp_c),
        secondary_gpu.as_ref().and_then(|g| g.temp_c),
    ]
    .into_iter()
    .flatten()
    .reduce(f32::max);

    let usage_sev = max_usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.gpu_usage.evaluate_high(v)
    });
    let temp_sev = max_temp.map_or(AlertSeverity::Normal, |v| {
        config.alerts.gpu_temp_c.evaluate_high(v)
    });
    let overall_sev = usage_sev.max(temp_sev);

    let metric_input = if cfg.show_usage || !cfg.show_temp {
        max_usage.map(|v| {
            MetricThresholdInput::new(
                v,
                config.alerts.gpu_usage.warn,
                config.alerts.gpu_usage.critical,
            )
        })
    } else {
        max_temp.map(|v| {
            MetricThresholdInput::new(
                v,
                config.alerts.gpu_temp_c.warn,
                config.alerts.gpu_temp_c.critical,
            )
        })
    };

    let ov = merged_override(&config.theme, ModuleId::Gpu);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(ModuleId::Gpu, &config.theme, metric_input);
    let icon_color = if is_dimmed_sleep {
        colors.secondary_text
    } else {
        severity_accent_color(&colors, colors.icon, overall_sev, icon_threshold)
    };
    let stroke_color = if is_dimmed_sleep {
        colors.secondary_text
    } else {
        severity_accent_color(&colors, colors.graph_stroke, overall_sev, stroke_threshold)
    };

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if let Some(ref primary) = primary_gpu {
        append_gpu_segments(
            &mut segments,
            &mut seg_count,
            cfg,
            primary,
            config,
            &colors,
            resolver,
            text_threshold,
        );
    } else if cfg.show_usage || cfg.show_temp || cfg.show_vram || cfg.show_power || cfg.show_freq {
        push_segment(
            &mut segments,
            &mut seg_count,
            PanelStr::from_str_trunc("--"),
            colors.secondary_text,
        );
    }

    if let Some(ref second) = secondary_gpu {
        append_gpu_segments(
            &mut segments,
            &mut seg_count,
            cfg,
            second,
            config,
            &colors,
            resolver,
            text_threshold,
        );
    }

    let ratio = if is_dimmed_sleep {
        0.0
    } else if cfg.show_usage || !cfg.show_temp {
        usage_pct.unwrap_or(0.0) / 100.0
    } else {
        temp_c.unwrap_or(0.0) / 100.0
    };

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.gpu_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Gpu,
        visible,
        cfg.show_icon.then_some((PulseIcon::Gpu, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-gpu"),
    )
}

#[allow(clippy::too_many_lines)]
fn build_memory_pill(
    idx: usize,
    cfg: &MemoryPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Memory,
            cfg.stacked_two_line,
            &fl!("panel-pill-memory"),
        );
    }
    let mem = &snapshot.memory;
    let has_mem = mem.total_kib > 0;
    let pct = has_mem.then_some(mem.usage_percent);
    let sev = pct.map_or(AlertSeverity::Normal, |v| {
        config.alerts.memory_usage.evaluate_high(v)
    });

    let metric_input = pct.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.memory_usage.warn,
            config.alerts.memory_usage.critical,
        )
    });
    let ov = merged_override(&config.theme, ModuleId::Memory);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(ModuleId::Memory, &config.theme, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, sev, icon_threshold);
    let stroke_color = severity_accent_color(&colors, colors.graph_stroke, sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    let used_bytes = mem.used_kib.saturating_mul(1024);
    let total_bytes = mem.total_kib.saturating_mul(1024);
    let avail_bytes = mem.available_kib.saturating_mul(1024);
    let primary_text_color = severity_text_color(&colors, sev, text_threshold);

    match cfg.display_mode {
        MemoryDisplayMode::Off => {}
        MemoryDisplayMode::Percent => {
            push_segment(
                &mut segments,
                &mut seg_count,
                fmt_percent(pct, cfg.decimal_places),
                primary_text_color,
            );
        }
        MemoryDisplayMode::UsedAmount => {
            let missing = match config.units.size_standard {
                SizeStandard::Iec => "--GiB",
                SizeStandard::Si => "--GB",
            };
            let txt = if has_mem {
                fmt_bytes_compact(used_bytes, config.units.size_standard, cfg.decimal_places)
            } else {
                PanelStr::from_str_trunc(missing)
            };
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
        MemoryDisplayMode::UsedOfTotal => {
            let txt = fmt_used_of_total(
                used_bytes,
                total_bytes,
                config.units.size_standard,
                cfg.decimal_places,
            );
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
        MemoryDisplayMode::AvailableAmount => {
            let missing = match config.units.size_standard {
                SizeStandard::Iec => "--GiB",
                SizeStandard::Si => "--GB",
            };
            let txt = if has_mem {
                fmt_bytes_compact(avail_bytes, config.units.size_standard, cfg.decimal_places)
            } else {
                PanelStr::from_str_trunc(missing)
            };
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
    }

    if cfg.show_swap && mem.swap_total_kib > 0 {
        let swap_sev = config
            .alerts
            .swap_usage
            .evaluate_high(mem.swap_usage_percent);
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_swap_compact(mem.swap_used_kib, config.units.size_standard),
            match swap_sev {
                AlertSeverity::Normal => colors.secondary_text,
                AlertSeverity::Warn => colors.warn,
                AlertSeverity::Critical => colors.critical,
            },
        );
    }

    if cfg.show_zram && !mem.zram_devices.is_empty() {
        let orig: u64 = mem
            .zram_devices
            .iter()
            .map(|z| z.orig_data_size_bytes)
            .sum();
        let compr: u64 = mem
            .zram_devices
            .iter()
            .map(|z| z.compr_data_size_bytes)
            .sum();
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let ratio = (compr > 0).then(|| (orig as f64 / compr as f64) as f32);
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_zram_ratio(ratio),
            colors.secondary_text,
        );
    }

    let ratio = pct.unwrap_or(0.0) / 100.0;
    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.memory_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Memory,
        true,
        cfg.show_icon.then_some((PulseIcon::Memory, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-memory"),
    )
}

#[allow(clippy::too_many_lines)]
fn build_fan_sensor_pill(
    idx: usize,
    cfg: &FanSensorPillConfig,
    snapshot: &SystemSnapshot,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        let prefix = match &cfg.target {
            FanSensorTarget::SpecificSensor(k) if k.contains("/temp") => fl!("panel-pill-sensor"),
            _ => fl!("panel-pill-fan"),
        };
        return disabled_pill(idx, TabId::Sensors, cfg.stacked_two_line, &prefix);
    }
    let mut visible = true;
    let mut icon_kind = PulseIcon::Fan;
    let mut module_id = ModuleId::Fan;
    let mut severity = AlertSeverity::Normal;
    let mut metric_input = None;
    let mut ratio = 0.0_f32;
    let mut primary_text = PanelStr::from_str_trunc("--RPM");
    let mut pwm_percent: Option<f32> = None;

    match &cfg.target {
        FanSensorTarget::MaxFan => {
            if let Some(fastest) = snapshot.hwmon.fans.iter().max_by_key(|f| f.rpm) {
                if cfg.hide_when_zero && fastest.rpm == 0 {
                    visible = false;
                }
                primary_text = fmt_fan_rpm(Some(fastest.rpm));
                pwm_percent = fastest.pwm_percent;
                let max_ref = fastest.max_rpm.unwrap_or(5_000).max(1);
                #[allow(clippy::cast_precision_loss)]
                {
                    ratio = (fastest.rpm as f32 / max_ref as f32).clamp(0.0, 1.0);
                }
            } else if cfg.hide_when_zero {
                visible = false;
            }
        }
        FanSensorTarget::AllFans => {
            let mut rpms = [0_u32; 8];
            let mut count = 0_usize;
            for fan in snapshot.hwmon.fans.iter().take(rpms.len()) {
                rpms[count] = fan.rpm;
                count += 1;
            }
            if cfg.hide_when_zero && (count == 0 || rpms[..count].iter().all(|&r| r == 0)) {
                visible = false;
            }
            primary_text = fmt_all_fans(&rpms[..count]);
            pwm_percent = snapshot.hwmon.fans.iter().find_map(|f| f.pwm_percent);
            if let Some(&max_r) = rpms[..count].iter().max() {
                #[allow(clippy::cast_precision_loss)]
                {
                    ratio = (max_r as f32 / 5_000.0).clamp(0.0, 1.0);
                }
            }
        }
        FanSensorTarget::SpecificSensor(canonical_key) => {
            let matched = snapshot.hwmon.chips.iter().find_map(|chip| {
                chip.sensors
                    .iter()
                    .find(|s| s.id.canonical_key() == *canonical_key)
            });

            if let Some(sensor) = matched {
                if sensor.id.kind == SensorKind::Temperature {
                    icon_kind = PulseIcon::Thermal;
                    module_id = ModuleId::Thermal;
                } else if sensor.id.kind == SensorKind::Fan {
                    pwm_percent = snapshot
                        .hwmon
                        .fans
                        .iter()
                        .find(|f| f.id.canonical_key() == *canonical_key)
                        .and_then(|f| f.pwm_percent);
                }
                if cfg.hide_when_zero && sensor.value <= 0.0 {
                    visible = false;
                }
                primary_text = fmt_hwmon_sensor(
                    sensor.id.kind,
                    sensor.value,
                    config.units.temp,
                    cfg.decimal_places,
                );
                if let Some(rule) = config.alerts.sensor_overrides.get(canonical_key) {
                    severity = rule.evaluate_high(sensor.value);
                    metric_input = Some(MetricThresholdInput::new(
                        sensor.value,
                        rule.warn,
                        rule.critical,
                    ));
                }
                ratio = match sensor.id.kind {
                    SensorKind::Temperature | SensorKind::Pwm => {
                        (sensor.value / 100.0).clamp(0.0, 1.0)
                    }
                    SensorKind::Fan => (sensor.value / 5_000.0).clamp(0.0, 1.0),
                    SensorKind::Power => (sensor.value / 250.0).clamp(0.0, 1.0),
                    SensorKind::Voltage | SensorKind::Current => {
                        (sensor.value / 20.0).clamp(0.0, 1.0)
                    }
                };
            } else {
                if canonical_key.contains("/temp") {
                    icon_kind = PulseIcon::Thermal;
                    module_id = ModuleId::Thermal;
                }
                primary_text = PanelStr::from_str_trunc("--");
                if cfg.hide_when_zero {
                    visible = false;
                }
            }
        }
    }

    let ov = merged_override(&config.theme, module_id);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(module_id, &config.theme, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, severity, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, severity, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;
    push_segment(
        &mut segments,
        &mut seg_count,
        primary_text,
        severity_text_color(&colors, severity, text_threshold),
    );
    if cfg.show_pwm_percent {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(pwm_percent, 0),
            colors.secondary_text,
        );
    }

    let (visual, visual_key) =
        build_level_visual(cfg.visual, ratio, stroke_color, colors.pill_border);

    let a11y_prefix = if icon_kind == PulseIcon::Thermal {
        fl!("panel-pill-sensor")
    } else {
        fl!("panel-pill-fan")
    };
    finalize_pill(
        idx,
        TabId::Sensors,
        visible,
        cfg.show_icon.then_some((icon_kind, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &a11y_prefix,
    )
}

#[allow(clippy::too_many_lines)]
fn build_storage_pill(
    idx: usize,
    cfg: &StoragePillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Storage,
            cfg.stacked_two_line,
            &fl!("panel-pill-storage"),
        );
    }
    let (read_bps, write_bps) = if let Some(ref dev) = cfg.device_filter {
        snapshot
            .storage
            .disks
            .iter()
            .find(|d| d.name == *dev)
            .map_or((0.0, 0.0), |d| {
                (d.read_bytes_per_sec, d.write_bytes_per_sec)
            })
    } else {
        snapshot.storage.disks.iter().fold((0.0, 0.0), |(r, w), d| {
            (r + d.read_bytes_per_sec, w + d.write_bytes_per_sec)
        })
    };

    let mount_usage = cfg
        .show_mount_usage
        .then(|| {
            let target_mp = cfg.mount_point.as_deref().unwrap_or("/");
            snapshot
                .storage
                .mounts
                .iter()
                .find(|m| m.mount_point == target_mp)
                .or_else(|| snapshot.storage.mounts.first())
                .map(|m| m.usage_percent)
        })
        .flatten();

    let mount_sev = mount_usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.disk_usage.evaluate_high(v)
    });
    let metric_input = mount_usage.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.disk_usage.warn,
            config.alerts.disk_usage.critical,
        )
    });

    let ov = merged_override(&config.theme, ModuleId::Storage);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(ModuleId::Storage, &config.theme, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, mount_sev, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, mount_sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_read {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_storage_rate(
                '↓',
                read_bps,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            colors.primary_text,
        );
    }
    if cfg.show_write {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_storage_rate(
                '↑',
                write_bps,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            colors.secondary_text,
        );
    }
    if cfg.show_mount_usage {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(mount_usage, 0),
            severity_text_color(&colors, mount_sev, text_threshold),
        );
    }

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_autoscale_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.disk_read_bytes_per_sec + pt.disk_write_bytes_per_sec,
        ),
        other => {
            let ratio = if let Some(mp) = mount_usage {
                mp / 100.0
            } else {
                // Soft log scale against 1 GiB/s peak for compact bar/ring visualization.
                let total = (read_bps + write_bps).max(0.0);
                #[allow(clippy::cast_possible_truncation)]
                let r = ((1.0 + total).ln() / (1.0 + 1024.0 * 1024.0 * 1024.0_f64).ln()) as f32;
                r.clamp(0.0, 1.0)
            };
            build_level_visual(other, ratio, stroke_color, colors.pill_border)
        }
    };

    finalize_pill(
        idx,
        TabId::Storage,
        true,
        cfg.show_icon.then_some((PulseIcon::Storage, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-storage"),
    )
}

#[allow(clippy::too_many_lines)]
fn build_network_pill(
    idx: usize,
    cfg: &NetworkPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Network,
            cfg.stacked_two_line,
            &fl!("panel-pill-network"),
        );
    }
    let (rx_bps, tx_bps, wifi_signal) = if let Some(ref nic) = cfg.nic_filter {
        snapshot
            .network
            .interfaces
            .iter()
            .find(|i| i.name == *nic)
            .map_or((0.0, 0.0, None), |i| {
                (
                    i.rx_bytes_per_sec,
                    i.tx_bytes_per_sec,
                    i.wifi.as_ref().and_then(|w| w.signal_percent),
                )
            })
    } else {
        let wifi = snapshot
            .network
            .interfaces
            .iter()
            .filter(|i| !i.is_virtual)
            .find_map(|i| i.wifi.as_ref().and_then(|w| w.signal_percent));
        (
            snapshot.network.total_rx_bytes_per_sec,
            snapshot.network.total_tx_bytes_per_sec,
            wifi,
        )
    };

    let visible = cfg
        .effective_auto_hide_below_kbs()
        .is_none_or(|thresh_kbs| (rx_bps + tx_bps) / 1_000.0 >= f64::from(thresh_kbs));

    let ov = merged_override(&config.theme, ModuleId::Network);
    let colors = resolver.resolve_module(ModuleId::Network, &config.theme, None);
    let effective_bg = colors.pill_bg.alpha_blend_over(resolver.theme().bg_base);
    let min_ratio = f64::from(config.theme.effective_min_contrast_ratio());

    // Respect explicit user global/module text overrides; otherwise default to the
    // distinct palette NetworkDown / NetworkUp swatches with WCAG contrast guard.
    let down_color = if ov.primary_text.is_some() {
        colors.primary_text
    } else {
        let raw_down = resolver.palette().swatch(PresetSwatch::NetworkDown);
        if config.theme.contrast_guard_enabled {
            auto_adjust_contrast(raw_down, effective_bg, min_ratio)
        } else {
            raw_down
        }
    };
    let up_color = if ov.secondary_text.is_some() {
        colors.secondary_text
    } else {
        let raw_up = resolver.palette().swatch(PresetSwatch::NetworkUp);
        if config.theme.contrast_guard_enabled {
            auto_adjust_contrast(raw_up, effective_bg, min_ratio)
        } else {
            raw_up
        }
    };

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_down {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_net_rate(
                '↓',
                rx_bps,
                config.units.net,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            down_color,
        );
    }
    if cfg.show_up {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_net_rate(
                '↑',
                tx_bps,
                config.units.net,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            up_color,
        );
    }
    if cfg.show_wifi_signal {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(wifi_signal.map(f32::from), 0),
            colors.secondary_text,
        );
    }

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_autoscale_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            colors.graph_stroke,
            colors.graph_fill_alpha,
            |pt| pt.net_rx_bytes_per_sec + pt.net_tx_bytes_per_sec,
        ),
        other => {
            let total = (rx_bps + tx_bps).max(0.0);
            #[allow(clippy::cast_possible_truncation)]
            let ratio = ((1.0 + total).ln() / (1.0 + 125_000_000.0_f64).ln()) as f32;
            build_level_visual(
                other,
                ratio.clamp(0.0, 1.0),
                colors.graph_stroke,
                colors.pill_border,
            )
        }
    };

    finalize_pill(
        idx,
        TabId::Network,
        visible,
        cfg.show_icon.then_some((PulseIcon::Network, colors.icon)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-network"),
    )
}

#[allow(clippy::too_many_lines)]
fn build_battery_pill(
    idx: usize,
    cfg: &BatteryPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    resolver: &ColorResolver,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Power,
            cfg.stacked_two_line,
            &fl!("panel-pill-battery"),
        );
    }
    let Some(bat) = snapshot.power.batteries.first() else {
        let colors = resolver.resolve_module(ModuleId::Battery, &config.theme, None);
        return finalize_pill(
            idx,
            TabId::Power,
            false,
            None,
            None,
            0,
            &[PillSegment::default(); MAX_PILL_SEGMENTS],
            cfg.stacked_two_line,
            &colors,
            VisualData::None,
            VisualRenderKey::None,
            &fl!("panel-pill-battery"),
        );
    };

    let ac_online = snapshot.power.ac_online == Some(true);
    let is_full_on_ac = ac_online
        && (bat.status == BatteryStatus::Full || bat.capacity_percent.is_some_and(|c| c >= 99.5));
    let visible = !(cfg.hide_when_full_on_ac && is_full_on_ac);

    let discharging = !ac_online && bat.status != BatteryStatus::Charging;
    let sev = bat.capacity_percent.map_or(AlertSeverity::Normal, |cap| {
        if discharging {
            config.alerts.battery_low.evaluate_low(cap)
        } else {
            AlertSeverity::Normal
        }
    });
    let metric_input = bat.capacity_percent.and_then(|cap| {
        discharging.then(|| {
            MetricThresholdInput::new(
                cap,
                config.alerts.battery_low.warn,
                config.alerts.battery_low.critical,
            )
        })
    });

    let ov = merged_override(&config.theme, ModuleId::Battery);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = resolver.resolve_module(ModuleId::Battery, &config.theme, metric_input);
    let icon_kind = if bat.status == BatteryStatus::Charging {
        PulseIcon::BatteryCharging
    } else {
        PulseIcon::Battery
    };
    let icon_color = severity_accent_color(&colors, colors.icon, sev, icon_threshold);
    let stroke_color = severity_accent_color(&colors, colors.graph_stroke, sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_percent {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(bat.capacity_percent, 0),
            severity_text_color(&colors, sev, text_threshold),
        );
    }
    if cfg.show_watts {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_watts(bat.power_watts, cfg.decimal_places),
            colors.secondary_text,
        );
    }
    if cfg.show_time_remaining {
        let eta = if bat.status == BatteryStatus::Charging {
            bat.time_to_full_secs
        } else {
            bat.time_to_empty_secs
        };
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_duration_short(eta),
            colors.secondary_text,
        );
    }

    let ratio = bat.capacity_percent.unwrap_or(0.0) / 100.0;
    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.battery_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Power,
        visible,
        cfg.show_icon.then_some((icon_kind, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        &fl!("panel-pill-battery"),
    )
}

// ============================================================================
// Quantized Visual Builders
// ============================================================================

fn quantize_unit(ratio: f32, steps: f32) -> u8 {
    if !ratio.is_finite() {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (ratio.clamp(0.0, 1.0) * steps).round() as u8
    }
}

fn build_level_visual(
    kind: PillVisual,
    ratio: f32,
    stroke: Rgba8,
    track: Rgba8,
) -> (VisualData, VisualRenderKey) {
    let clamped = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = quantize_unit(clamped, LEVEL_STEPS);
    let q_ratio = f32::from(q) / LEVEL_STEPS;

    match kind {
        PillVisual::None => (VisualData::None, VisualRenderKey::None),
        PillVisual::RadialRing => (
            VisualData::RadialRing {
                ratio: q_ratio,
                stroke,
                track,
            },
            VisualRenderKey::Level {
                kind: PillVisual::RadialRing,
                level: q,
                stroke,
                track,
            },
        ),
        PillVisual::Bar
        | PillVisual::PerCoreMiniBars
        | PillVisual::SparklineArea
        | PillVisual::SparklineLine => (
            VisualData::Bar {
                ratio: q_ratio,
                stroke,
                track,
            },
            VisualRenderKey::Level {
                kind: PillVisual::Bar,
                level: q,
                stroke,
                track,
            },
        ),
    }
}

fn build_percent_sparkline<F>(
    history_60s: &RingBuffer<HistoryPoint>,
    area: bool,
    stroke: Rgba8,
    fill_alpha: f32,
    extract: F,
) -> (VisualData, VisualRenderKey)
where
    F: Fn(&HistoryPoint) -> Option<f32>,
{
    let total = history_60s.len();
    let skip = total.saturating_sub(SPARKLINE_BINS);
    let mut values = [0.0_f32; SPARKLINE_BINS];
    let mut bins = [0_u8; SPARKLINE_BINS];
    let mut len = 0_usize;

    for pt in history_60s.iter().skip(skip).take(SPARKLINE_BINS) {
        let norm = extract(pt)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let q = quantize_unit(norm, SPARKLINE_LEVELS);
        bins[len] = q;
        values[len] = f32::from(q) / SPARKLINE_LEVELS;
        len += 1;
    }

    let fill_alpha_clamped = if fill_alpha.is_finite() {
        fill_alpha.clamp(0.0, 1.0)
    } else {
        0.22
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fill_alpha_u8 = (fill_alpha_clamped * 255.0).round() as u8;

    #[allow(clippy::cast_possible_truncation)]
    let key = VisualRenderKey::Sparkline {
        area,
        len: len as u8,
        bins,
        stroke,
        fill_alpha_u8,
    };

    let data = VisualData::Sparkline {
        area,
        len,
        values,
        stroke,
        fill_alpha: fill_alpha_clamped,
    };

    (data, key)
}

fn build_autoscale_sparkline<F>(
    history_60s: &RingBuffer<HistoryPoint>,
    area: bool,
    stroke: Rgba8,
    fill_alpha: f32,
    extract: F,
) -> (VisualData, VisualRenderKey)
where
    F: Fn(&HistoryPoint) -> f64,
{
    let total = history_60s.len();
    let skip = total.saturating_sub(SPARKLINE_BINS);
    let mut raw = [0.0_f64; SPARKLINE_BINS];
    let mut len = 0_usize;
    let mut peak = 1_024.0_f64; // Floor at 1 KiB/s so tiny background noise stays flat.

    for pt in history_60s.iter().skip(skip).take(SPARKLINE_BINS) {
        let v = extract(pt);
        let safe = if v.is_finite() && v > 0.0 { v } else { 0.0 };
        raw[len] = safe;
        if safe > peak {
            peak = safe;
        }
        len += 1;
    }

    let mut values = [0.0_f32; SPARKLINE_BINS];
    let mut bins = [0_u8; SPARKLINE_BINS];
    for i in 0..len {
        #[allow(clippy::cast_possible_truncation)]
        let norm = (raw[i] / peak).clamp(0.0, 1.0) as f32;
        let q = quantize_unit(norm, SPARKLINE_LEVELS);
        bins[i] = q;
        values[i] = f32::from(q) / SPARKLINE_LEVELS;
    }

    let fill_alpha_clamped = if fill_alpha.is_finite() {
        fill_alpha.clamp(0.0, 1.0)
    } else {
        0.22
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fill_alpha_u8 = (fill_alpha_clamped * 255.0).round() as u8;

    #[allow(clippy::cast_possible_truncation)]
    let key = VisualRenderKey::Sparkline {
        area,
        len: len as u8,
        bins,
        stroke,
        fill_alpha_u8,
    };

    let data = VisualData::Sparkline {
        area,
        len,
        values,
        stroke,
        fill_alpha: fill_alpha_clamped,
    };

    (data, key)
}

fn build_per_core_visual(
    cores: &[pulse_telemetry::CoreSnapshot],
    stroke: Rgba8,
    track: Rgba8,
) -> (VisualData, VisualRenderKey) {
    let mut values = [0.0_f32; MAX_CORE_BARS];
    let mut bins = [0_u8; MAX_CORE_BARS];

    let core_count = cores.len();
    let bucket_count = core_count.min(MAX_CORE_BARS);

    if bucket_count > 0 {
        for b in 0..bucket_count {
            let start = (b * core_count) / bucket_count;
            let end = (((b + 1) * core_count) / bucket_count).max(start + 1);
            let mut sum = 0.0_f32;
            let mut n = 0_u32;
            for core in &cores[start..end.min(core_count)] {
                if let Some(u) = core.usage_percent.filter(|v| v.is_finite()) {
                    sum += u.clamp(0.0, 100.0);
                    n += 1;
                }
            }
            #[allow(clippy::cast_precision_loss)]
            let avg_ratio = if n > 0 { (sum / n as f32) / 100.0 } else { 0.0 };
            let q = quantize_unit(avg_ratio, SPARKLINE_LEVELS);
            bins[b] = q;
            values[b] = f32::from(q) / SPARKLINE_LEVELS;
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    let key = VisualRenderKey::PerCoreBars {
        len: bucket_count as u8,
        bins,
        stroke,
        track,
    };
    let data = VisualData::PerCoreMiniBars {
        len: bucket_count,
        values,
        stroke,
        track,
    };
    (data, key)
}

#[cfg(test)]
mod tests {
    use pulse_config::{LayoutPreset, PaletteId, TopBarConfig};
    use pulse_telemetry::{
        BatterySnapshot, CoreSnapshot, DrmGpuSnapshot, FanReading, HwmonChip, HwmonSensor, SensorId,
    };

    use super::*;

    fn sample_snapshot(cpu_pct: f32, cpu_temp: f32, mem_pct: f32) -> SystemSnapshot {
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(cpu_pct);
        snap.cpu.coretemp.package_celsius = Some(cpu_temp);
        snap.cpu.avg_freq_mhz = Some(3_800.0);
        snap.cpu.cores = (0..24)
            .map(|i| CoreSnapshot {
                core_id: i,
                usage_percent: Some(cpu_pct),
                online: true,
                ..Default::default()
            })
            .collect();
        snap.memory.total_kib = 32 * 1024 * 1024;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        {
            snap.memory.available_kib =
                (((100.0 - mem_pct).max(0.0) / 100.0) * snap.memory.total_kib as f32) as u64;
        }
        snap.memory.used_kib = snap.memory.total_kib - snap.memory.available_kib;
        snap.memory.usage_percent = mem_pct;
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::SuspendedD3,
            name: String::from("RTX 5090"),
            ..Default::default()
        });
        snap.drm_gpus.push(DrmGpuSnapshot {
            driver: String::from("i915"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(12.0),
            temperature_celsius: Some(41.0),
            act_freq_mhz: Some(600),
            ..Default::default()
        });
        snap.power.ac_online = Some(true);
        snap.power.batteries.push(BatterySnapshot {
            name: String::from("BAT0"),
            present: true,
            status: BatteryStatus::Full,
            capacity_percent: Some(100.0),
            power_watts: Some(0.0),
            ..Default::default()
        });
        snap
    }

    #[test]
    fn dirty_gate_produces_identical_render_key_for_sub_quantization_jitter() {
        let config = Arc::new(PulseConfig::default());
        let theme = ThemeContext::cosmic_dark();
        let mut ring = RingBuffer::new_60s();
        for _ in 0..SPARKLINE_BINS {
            ring.push(HistoryPoint {
                cpu_percent: Some(4.1),
                memory_percent: Some(50.1),
                ..Default::default()
            });
        }

        let snap1 = sample_snapshot(4.1, 45.1, 50.1);
        let (_, key1, vis1) = build_panel_frame(&snap1, &ring, &config, theme, 1);

        // Tiny sub-unit jitter (4.1 -> 4.3%, 45.1 -> 45.3°C, 50.1 -> 50.2%):
        // formatted strings ("4%", "45°C", "50%") and quantized bins must stay identical!
        let snap2 = sample_snapshot(4.3, 45.3, 50.2);
        ring.push(HistoryPoint {
            cpu_percent: Some(4.3),
            memory_percent: Some(50.2),
            ..Default::default()
        });
        let (_, key2, vis2) = build_panel_frame(&snap2, &ring, &config, theme, 1);

        assert_eq!(
            key1, key2,
            "sub-quantization idle noise must not trigger dirty render"
        );
        assert_eq!(diff_visual_keys(&vis1, &vis2, false), DirtyVisualMask::NONE);

        // Material CPU jump must mark CPU dirty and leave Memory clean!
        let snap3 = sample_snapshot(48.0, 45.3, 50.2);
        ring.push(HistoryPoint {
            cpu_percent: Some(48.0),
            memory_percent: Some(50.2),
            ..Default::default()
        });
        let (_, key3, vis3) = build_panel_frame(&snap3, &ring, &config, theme, 1);

        assert_ne!(key2, key3);
        let dirty = diff_visual_keys(&vis2, &vis3, false);
        assert!(dirty.is_dirty(0), "CPU sparkline slot 0 should be dirty");
        assert!(!dirty.is_dirty(4), "Memory bar slot 4 should stay cached");
    }

    #[test]
    fn gpu_d3_sleep_modes_and_custom_hwmon_sensor_pills_work() {
        let mut snap = sample_snapshot(10.0, 45.0, 40.0);
        let dimm_id = SensorId {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            kind: SensorKind::Temperature,
            channel: 1,
        };
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("spd5118"),
            device_id: String::from("10-0050"),
            sensors: vec![HwmonSensor {
                id: dimm_id.clone(),
                label: String::from("DIMM0"),
                value: 38.5,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.fans.push(FanReading {
            id: SensorId {
                chip_name: String::from("acpi_fan"),
                device_id: String::from("INTC1063:00"),
                kind: SensorKind::Fan,
                channel: 1,
            },
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            label: String::from("Fan 1"),
            rpm: 0,
            min_rpm: None,
            max_rpm: Some(5000),
            pwm_percent: None,
        });

        let cfg = Arc::new(PulseConfig {
            top_bar: TopBarConfig {
                items: vec![
                    TopBarItem::Gpu(GpuPillConfig {
                        d3_sleep_mode: D3SleepMode::DimZzz,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::Gpu(GpuPillConfig {
                        d3_sleep_mode: D3SleepMode::HidePill,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::Gpu(GpuPillConfig {
                        d3_sleep_mode: D3SleepMode::ShowIgpu,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::FanSensor(FanSensorPillConfig {
                        hide_when_zero: true,
                        target: FanSensorTarget::MaxFan,
                        ..FanSensorPillConfig::default()
                    }),
                    TopBarItem::FanSensor(FanSensorPillConfig {
                        target: FanSensorTarget::from_sensor_id(&dimm_id),
                        decimal_places: 1,
                        ..FanSensorPillConfig::default()
                    }),
                    TopBarItem::Battery(BatteryPillConfig {
                        hide_when_full_on_ac: true,
                        ..BatteryPillConfig::default()
                    }),
                ],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        });

        let ring = RingBuffer::new_60s();
        let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);

        let pill = |i: usize| match &frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };

        assert!(pill(0).visible);
        assert_eq!(pill(0).active_segments()[0].text.as_str(), "Zzz");
        assert!(!pill(1).visible, "HidePill must hide suspended dGPU");
        assert!(pill(2).visible);
        assert_eq!(pill(2).active_segments()[0].text.as_str(), "12%");
        assert!(!pill(3).visible, "hide_when_zero must hide 0 RPM fan");
        assert!(pill(4).visible);
        assert_eq!(pill(4).active_segments()[0].text.as_str(), "38.5°C");
        assert_eq!(pill(4).icon.map(|(i, _)| i), Some(PulseIcon::Thermal));
        assert!(
            !pill(5).visible,
            "hide_when_full_on_ac must hide 100% AC battery"
        );
    }

    #[test]
    fn all_presets_and_palettes_build_without_panicking() {
        let snap = sample_snapshot(35.0, 62.0, 58.0);
        let mut ring = RingBuffer::new_60s();
        ring.push(HistoryPoint::from_snapshot(&snap));

        for preset in LayoutPreset::ALL {
            for palette in PaletteId::ALL {
                let mut cfg = PulseConfig::default();
                cfg.top_bar.apply_preset(preset);
                cfg.theme.palette = palette;
                let cfg = Arc::new(cfg);
                let (frame, key, vis) =
                    build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 7);
                assert_eq!(frame.entries.len(), cfg.top_bar.items.len());
                assert_eq!(key.items.len(), cfg.top_bar.items.len());
                assert_eq!(vis.len(), cfg.top_bar.items.len());
            }
        }
    }

    #[test]
    fn edge_cases_network_autohide_max_core_temp_gpu_both_and_dirty_overflow() {
        let mut snap = sample_snapshot(55.0, 60.0, 72.0);
        snap.cpu.coretemp.core_temps = vec![
            pulse_telemetry::CoreTempReading {
                index: 2,
                label: String::from("Core 0"),
                celsius: 58.0,
                max_celsius: None,
                crit_celsius: None,
            },
            pulse_telemetry::CoreTempReading {
                index: 46,
                label: String::from("Core 44"),
                celsius: 84.0,
                max_celsius: None,
                crit_celsius: None,
            },
        ];
        snap.network.total_rx_bytes_per_sec = 500.0; // 0.5 KB/s
        snap.network.total_tx_bytes_per_sec = 200.0; // total 0.7 KB/s < 1.0 KB/s threshold
        snap.storage.disks.push(pulse_telemetry::DiskIoSnapshot {
            name: String::from("nvme0n1"),
            read_bytes_per_sec: 10.0 * 1024.0 * 1024.0,
            write_bytes_per_sec: 2.0 * 1024.0 * 1024.0,
            ..Default::default()
        });
        snap.storage.mounts.push(pulse_telemetry::MountSnapshot {
            mount_point: String::from("/"),
            usage_percent: 68.0,
            ..Default::default()
        });
        // Low discharging battery triggers alert severity.
        snap.power.ac_online = Some(false);
        snap.power.batteries[0].status = BatteryStatus::Discharging;
        snap.power.batteries[0].capacity_percent = Some(8.0);
        snap.power.batteries[0].time_to_empty_secs = Some(1500);

        let cfg = Arc::new(PulseConfig {
            top_bar: TopBarConfig {
                items: vec![
                    TopBarItem::Cpu(CpuPillConfig {
                        show_usage: false,
                        temp_mode: CpuTempDisplay::MaxCore,
                        visual: PillVisual::PerCoreMiniBars,
                        ..CpuPillConfig::default()
                    }),
                    TopBarItem::Gpu(GpuPillConfig {
                        selector: GpuSelector::Both,
                        show_usage: true,
                        show_temp: false,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::Network(NetworkPillConfig {
                        auto_hide_below_kbs: Some(1.0),
                        ..NetworkPillConfig::default()
                    }),
                    TopBarItem::Storage(StoragePillConfig {
                        device_filter: Some(String::from("nvme0n1")),
                        show_mount_usage: true,
                        mount_point: Some(String::from("/")),
                        ..StoragePillConfig::default()
                    }),
                    TopBarItem::Battery(BatteryPillConfig {
                        show_time_remaining: true,
                        ..BatteryPillConfig::default()
                    }),
                ],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        });

        let ring = RingBuffer::new_60s();
        let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
        let pill = |i: usize| match &frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };

        // CPU MaxCore picks 84°C over 60°C package and buckets 24 cores -> 16 bars.
        assert_eq!(pill(0).active_segments()[0].text.as_str(), "84°C");
        assert!(matches!(
            pill(0).visual,
            VisualData::PerCoreMiniBars { len: 16, .. }
        ));

        // GPU Both shows dGPU ("Zzz") + iGPU ("12%").
        assert_eq!(pill(1).active_segments()[0].text.as_str(), "Zzz");
        assert_eq!(pill(1).active_segments()[1].text.as_str(), "12%");

        // Network auto-hidden below 1.0 KB/s.
        assert!(!pill(2).visible);

        // Storage filtered to nvme0n1 + mount "/".
        assert_eq!(pill(3).active_segments()[0].text.as_str(), "↓10.0 MiB/s");
        assert_eq!(pill(3).active_segments()[2].text.as_str(), "68%");

        // Battery critical discharging + ETA.
        assert!(pill(4).visible);
        assert_eq!(pill(4).active_segments()[0].text.as_str(), "8%");
        assert_eq!(pill(4).active_segments()[2].text.as_str(), "25m");

        // DirtyVisualMask handles >= 64 indices safely via overflow bit.
        let mut mask = DirtyVisualMask::NONE;
        assert!(!mask.is_dirty(64));
        mask.mark(70);
        assert!(mask.is_dirty(64));
        assert!(mask.is_dirty(70));
        assert!(!mask.is_dirty(0));
    }

    #[test]
    fn threshold_gradients_network_overrides_and_unified_bg_are_preserved() {
        use pulse_config::ThresholdMode;

        // CPU 82.5% = midpoint between warn 75 & crit 90; Battery 15% = midpoint between warn 20 & crit 10.
        let mut snap = sample_snapshot(82.5, 45.0, 50.0);
        snap.power.ac_online = Some(false);
        snap.power.batteries[0].status = BatteryStatus::Discharging;
        snap.power.batteries[0].capacity_percent = Some(15.0);

        let custom_normal = Rgba8::rgb(0x40, 0xE0, 0x80);
        let custom_warn = Rgba8::rgb(0xFF, 0x80, 0xFF);
        let custom_crit = Rgba8::rgb(0xFF, 0x20, 0x20);
        let cpu_bg_override = Rgba8::rgb(0x44, 0x11, 0x22);
        let net_down_override = Rgba8::rgb(0x88, 0xEE, 0xFF);
        let net_up_override = Rgba8::rgb(0xFF, 0xCC, 0x77);

        let mut cfg = PulseConfig {
            top_bar: TopBarConfig {
                items: vec![
                    TopBarItem::Cpu(CpuPillConfig {
                        visual: PillVisual::Bar,
                        ..CpuPillConfig::default()
                    }),
                    TopBarItem::Battery(BatteryPillConfig {
                        visual: PillVisual::Bar,
                        ..BatteryPillConfig::default()
                    }),
                    TopBarItem::Network(NetworkPillConfig::default()),
                ],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        };
        cfg.theme.contrast_guard_enabled = false;
        let grad_spec = ColorSpec::Threshold {
            normal: custom_normal,
            warn: custom_warn,
            critical: custom_crit,
            mode: ThresholdMode::SmoothGradient,
        };
        cfg.theme.module_overrides.insert(
            ModuleId::Cpu,
            ModuleColorOverride {
                pill_bg: Some(ColorSpec::CustomHex(cpu_bg_override)),
                primary_text: Some(grad_spec),
                graph_stroke: Some(grad_spec),
                ..Default::default()
            },
        );
        cfg.theme.module_overrides.insert(
            ModuleId::Battery,
            ModuleColorOverride {
                primary_text: Some(grad_spec),
                ..Default::default()
            },
        );
        cfg.theme.module_overrides.insert(
            ModuleId::Network,
            ModuleColorOverride {
                primary_text: Some(ColorSpec::CustomHex(net_down_override)),
                secondary_text: Some(ColorSpec::CustomHex(net_up_override)),
                ..Default::default()
            },
        );

        let cfg = Arc::new(cfg);
        let ring = RingBuffer::new_60s();
        let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
        let pill = |i: usize| match &frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };

        // Unified bar background must NOT be hijacked by ModuleId::Cpu's pill_bg override.
        assert_ne!(frame.unified_bg, cpu_bg_override);
        assert_eq!(pill(0).pill_bg, cpu_bg_override);

        // CPU 82.5% SmoothGradient stays at midpoint; CPU temp 45°C stays custom_normal.
        let expected_mid = custom_warn.lerp(custom_crit, 0.5);
        assert_eq!(pill(0).active_segments()[0].color, expected_mid);
        assert_eq!(pill(0).active_segments()[1].color, custom_normal);
        assert!(matches!(
            pill(0).visual,
            VisualData::Bar { stroke, .. } if stroke == expected_mid
        ));

        // Battery 15% discharging evaluates inverted SmoothGradient to midpoint.
        assert_eq!(pill(1).active_segments()[0].color, expected_mid);

        // Network down/up honor explicit module text overrides.
        assert_eq!(pill(2).active_segments()[0].color, net_down_override);
        assert_eq!(pill(2).active_segments()[1].color, net_up_override);
    }

    #[test]
    fn gpu_both_ten_segments_igpu_only_dedup_and_specific_fan_pwm_work() {
        let mut snap = sample_snapshot(30.0, 45.0, 50.0);
        snap.nvidia_gpus[0].power_state = GpuPowerState::Active;
        snap.nvidia_gpus[0].gpu_util_percent = Some(40);
        snap.nvidia_gpus[0].temperature_celsius = Some(55.0);
        snap.nvidia_gpus[0].vram_used_bytes = Some(4 * 1024_u64.pow(3));
        snap.nvidia_gpus[0].power_draw_watts = Some(80.0);
        snap.nvidia_gpus[0].graphics_clock_mhz = Some(1800);
        let fan_id = SensorId {
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            kind: SensorKind::Fan,
            channel: 1,
        };
        snap.hwmon.chips.push(HwmonChip {
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            sensors: vec![HwmonSensor {
                id: fan_id.clone(),
                label: String::from("Fan 1"),
                value: 2400.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        snap.hwmon.fans.push(FanReading {
            id: fan_id.clone(),
            chip_name: String::from("acpi_fan"),
            device_id: String::from("INTC1063:00"),
            label: String::from("Fan 1"),
            rpm: 2400,
            min_rpm: None,
            max_rpm: Some(5000),
            pwm_percent: Some(52.0),
        });

        let cfg = Arc::new(PulseConfig {
            top_bar: TopBarConfig {
                items: vec![
                    TopBarItem::Gpu(GpuPillConfig {
                        selector: GpuSelector::Both,
                        show_usage: true,
                        show_temp: true,
                        show_vram: true,
                        show_power: true,
                        show_freq: true,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::FanSensor(FanSensorPillConfig {
                        target: FanSensorTarget::from_sensor_id(&fan_id),
                        show_pwm_percent: true,
                        ..FanSensorPillConfig::default()
                    }),
                ],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        });

        let ring = RingBuffer::new_60s();
        let (frame, _, _) = build_panel_frame(&snap, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
        let pill = |i: usize| match &frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };

        assert_eq!(pill(0).active_segments().len(), 10);
        assert_eq!(pill(1).active_segments()[0].text.as_str(), "2400RPM");
        assert_eq!(pill(1).active_segments()[1].text.as_str(), "52%");

        // Single-iGPU host: Dgpu must NOT fake i915, and Both must NOT duplicate i915 twice.
        snap.nvidia_gpus.clear();
        let igpu_only_cfg = Arc::new(PulseConfig {
            top_bar: TopBarConfig {
                items: vec![
                    TopBarItem::Gpu(GpuPillConfig {
                        selector: GpuSelector::Dgpu,
                        show_usage: true,
                        show_temp: false,
                        ..GpuPillConfig::default()
                    }),
                    TopBarItem::Gpu(GpuPillConfig {
                        selector: GpuSelector::Both,
                        show_usage: true,
                        show_temp: false,
                        ..GpuPillConfig::default()
                    }),
                ],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        });
        let (igpu_frame, _, _) =
            build_panel_frame(&snap, &ring, &igpu_only_cfg, ThemeContext::cosmic_dark(), 2);
        let igpu_pill = |i: usize| match &igpu_frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };
        assert_eq!(igpu_pill(0).active_segments()[0].text.as_str(), "--");
        assert_eq!(igpu_pill(1).active_segments().len(), 1);
        assert_eq!(igpu_pill(1).active_segments()[0].text.as_str(), "12%");
    }

    #[test]
    fn a11y_summaries_describe_live_segments_visual_only_rings_and_custom_labels() {
        let mut snap = sample_snapshot(42.0, 52.0, 50.0);
        snap.network.total_rx_bytes_per_sec = 12.4 * 1024.0 * 1024.0;
        snap.network.total_tx_bytes_per_sec = 1.2 * 1024.0 * 1024.0;
        let ring = RingBuffer::new_60s();

        // Standard preset includes live metric values in screen-reader names.
        let std_cfg = Arc::new(PulseConfig::default());
        let (std_frame, _, _) =
            build_panel_frame(&snap, &ring, &std_cfg, ThemeContext::cosmic_dark(), 1);
        let std_pill = |i: usize| match &std_frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };
        assert_eq!(std_pill(0).a11y_summary.as_str(), "CPU 42% 52°C");
        assert_eq!(std_pill(2).a11y_summary.as_str(), "GPU Zzz");
        assert_eq!(std_pill(4).a11y_summary.as_str(), "Memory 50%");
        assert_eq!(
            std_pill(6).a11y_summary.as_str(),
            "Network ↓12.4 MiB/s ↑1.2 MiB/s"
        );

        // MicroRingsOnly (no text segments) exposes quantized percentage in a11y summary.
        let mut rings_cfg = PulseConfig::default();
        rings_cfg.top_bar.apply_preset(LayoutPreset::MicroRingsOnly);
        let rings_cfg = Arc::new(rings_cfg);
        let (rings_frame, _, _) =
            build_panel_frame(&snap, &ring, &rings_cfg, ThemeContext::cosmic_dark(), 1);
        let rings_pill = |i: usize| match &rings_frame.entries[i] {
            PanelEntry::Pill(p) => p,
            PanelEntry::Separator(_) => panic!("expected pill at {i}"),
        };
        assert_eq!(rings_pill(0).active_segments(), []);
        assert_eq!(rings_pill(0).a11y_summary.as_str(), "CPU 42%");
        // MicroRingsOnly GPU pill in D3cold must stay visual-only (never inject "Zzz" text into a 26px ring slot).
        assert_eq!(rings_pill(2).active_segments(), []);
        assert_eq!(rings_pill(2).a11y_summary.as_str(), "GPU 0%");
        assert_eq!(rings_pill(4).active_segments(), []);
        assert_eq!(rings_pill(4).a11y_summary.as_str(), "Memory 50%");

        // Custom pill label overrides the default prefix in a11y summary.
        let custom_cfg = Arc::new(PulseConfig {
            top_bar: TopBarConfig {
                items: vec![TopBarItem::Cpu(CpuPillConfig {
                    label: Some(String::from("Package")),
                    temp_mode: CpuTempDisplay::Off,
                    ..CpuPillConfig::default()
                })],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        });
        let (custom_frame, _, _) =
            build_panel_frame(&snap, &ring, &custom_cfg, ThemeContext::cosmic_dark(), 1);
        if let PanelEntry::Pill(p) = &custom_frame.entries[0] {
            assert_eq!(p.a11y_summary.as_str(), "Package 42%");
        } else {
            panic!("expected pill");
        }
    }

    #[test]
    fn hidden_pills_with_dynamic_thresholds_do_not_dirty_render_key() {
        let ring = RingBuffer::new_60s();
        let mut hidden_cfg = PulseConfig {
            top_bar: TopBarConfig {
                items: vec![TopBarItem::FanSensor(FanSensorPillConfig {
                    target: FanSensorTarget::SpecificSensor(String::from("test/0/temp1")),
                    hide_when_zero: true,
                    ..FanSensorPillConfig::default()
                })],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        };
        hidden_cfg.alerts.sensor_overrides.insert(
            String::from("test/0/temp1"),
            pulse_config::AlertThreshold::new(50.0, 80.0, false),
        );
        hidden_cfg.theme.module_overrides.insert(
            ModuleId::Thermal,
            ModuleColorOverride {
                pill_bg: Some(ColorSpec::Threshold {
                    normal: Rgba8::rgb(10, 20, 30),
                    warn: Rgba8::rgb(200, 150, 0),
                    critical: Rgba8::rgb(220, 30, 30),
                    mode: pulse_config::ThresholdMode::SmoothGradient,
                }),
                ..Default::default()
            },
        );
        let hidden_cfg = Arc::new(hidden_cfg);
        let mut snap_a = SystemSnapshot::default();
        snap_a.hwmon.chips.push(HwmonChip {
            chip_name: String::from("test"),
            device_id: String::from("0"),
            sensors: vec![HwmonSensor {
                id: SensorId {
                    chip_name: String::from("test"),
                    device_id: String::from("0"),
                    kind: SensorKind::Temperature,
                    channel: 1,
                },
                label: String::from("T1"),
                value: -5.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            }],
            ..Default::default()
        });
        let mut snap_b = snap_a.clone();
        snap_b.hwmon.chips[0].sensors[0].value = 0.0;
        let (_, key_a, _) =
            build_panel_frame(&snap_a, &ring, &hidden_cfg, ThemeContext::cosmic_dark(), 1);
        let (_, key_b, _) =
            build_panel_frame(&snap_b, &ring, &hidden_cfg, ThemeContext::cosmic_dark(), 1);
        assert_eq!(key_a, key_b);
        assert_eq!(key_a.items[0].pill_bg, Rgba8::TRANSPARENT);
        assert_eq!(key_a.items[0].pill_border, Rgba8::TRANSPARENT);

        // SizeStandard::Si missing VRAM/RAM fallback uses "--GB".
        let mut si_cfg = PulseConfig {
            top_bar: TopBarConfig {
                items: vec![TopBarItem::Memory(MemoryPillConfig {
                    display_mode: MemoryDisplayMode::UsedAmount,
                    ..MemoryPillConfig::default()
                })],
                ..TopBarConfig::default()
            },
            ..PulseConfig::default()
        };
        si_cfg.units.size_standard = SizeStandard::Si;
        let (si_frame, _, _) = build_panel_frame(
            &SystemSnapshot::default(),
            &ring,
            &Arc::new(si_cfg),
            ThemeContext::cosmic_dark(),
            1,
        );
        if let PanelEntry::Pill(p) = &si_frame.entries[0] {
            assert_eq!(p.active_segments()[0].text.as_str(), "--GB");
        } else {
            panic!("expected pill");
        }
    }

    #[test]
    fn disabled_pills_render_invisible_and_keep_render_key_invariant() {
        let mut cfg = PulseConfig::default();
        cfg.top_bar.items = vec![
            TopBarItem::Cpu(CpuPillConfig {
                enabled: false,
                ..CpuPillConfig::default()
            }),
            TopBarItem::Gpu(GpuPillConfig {
                enabled: false,
                ..GpuPillConfig::default()
            }),
            TopBarItem::Memory(MemoryPillConfig {
                enabled: false,
                ..MemoryPillConfig::default()
            }),
            TopBarItem::FanSensor(FanSensorPillConfig {
                enabled: false,
                ..FanSensorPillConfig::default()
            }),
            TopBarItem::Storage(StoragePillConfig {
                enabled: false,
                ..StoragePillConfig::default()
            }),
            TopBarItem::Network(NetworkPillConfig {
                enabled: false,
                ..NetworkPillConfig::default()
            }),
            TopBarItem::Battery(BatteryPillConfig {
                enabled: false,
                ..BatteryPillConfig::default()
            }),
        ];
        let cfg = Arc::new(cfg);

        let snap1 = sample_snapshot(15.0, 42.0, 30.0);
        let snap2 = sample_snapshot(95.0, 88.0, 91.0);
        let ring = RingBuffer::new_60s();

        let (frame1, key1, vis1) =
            build_panel_frame(&snap1, &ring, &cfg, ThemeContext::cosmic_dark(), 1);
        let (_frame2, key2, vis2) =
            build_panel_frame(&snap2, &ring, &cfg, ThemeContext::cosmic_dark(), 1);

        assert_eq!(frame1.entries.len(), cfg.top_bar.items.len());
        for entry in &frame1.entries {
            match entry {
                PanelEntry::Pill(p) => {
                    assert!(!p.visible);
                    assert_eq!(p.visual, VisualData::None);
                    assert_eq!(p.segment_count, 0);
                }
                PanelEntry::Separator(_) => panic!("expected pill"),
            }
        }
        assert_eq!(key1, key2);
        assert_eq!(vis1, vis2);
        assert!(vis1.iter().all(|v| *v == VisualRenderKey::None));
    }
}

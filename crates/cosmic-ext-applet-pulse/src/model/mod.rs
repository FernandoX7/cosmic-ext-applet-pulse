// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Quantized panel view model, `PanelRenderKey` dirty-gate, and `ColorResolver`
//! bridge transforming [`SystemSnapshot`] + [`RingBuffer<HistoryPoint>`] +
//! [`PulseConfig`] into zero-wobble top-bar pills with minimal heap traffic.

mod pills;
mod visuals;

#[cfg(test)]
mod tests;

use std::sync::{Arc, OnceLock};

use pulse_config::{
    AlertSeverity, ColorResolver, ColorSpec, MetricThresholdInput, ModuleColorOverride, ModuleId,
    PillVisual, PresetSwatch, PulseConfig, ResolvedModuleColors, Rgba8, SeparatorStyle, TabId,
    ThemeConfig, ThemeContext, TopBarItem,
};
use pulse_telemetry::{HistoryPoint, RingBuffer, SystemSnapshot};

use crate::fl;
use crate::format::{A11yStr, PanelStr, fmt_percent};
use crate::icons::PulseIcon;

/// Number of quantized horizontal history samples rendered in panel sparklines.
pub(crate) const SPARKLINE_BINS: usize = 18;

/// Maximum per-core equalizer mini-bars rendered inside a compact panel slot.
pub(crate) const MAX_CORE_BARS: usize = 16;

/// Maximum text segments inside a single top-bar pill (supports `GpuSelector::Both` with all 5 metrics).
pub(crate) const MAX_PILL_SEGMENTS: usize = 10;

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
    /// `true` when `!visible` is due to a transient state (`D3SleepMode::HidePill`,
    /// `auto_hide_below_kbs`, `hide_when_full_on_ac`, or `hide_when_zero` on an active fan)
    /// that must retain lightweight background polling so the pill can reappear automatically.
    pub(crate) transiently_hidden: bool,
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

impl PanelFrame {
    /// Returns per-item runtime-hidden flags aligned to `config.top_bar.items` when this frame
    /// was rendered for a real telemetry snapshot matching `config` (returns empty on default
    /// placeholder frames or stale generations so newly enabled pills receive full budget).
    pub(crate) fn runtime_hidden_flags(&self, config: &PulseConfig) -> Vec<bool> {
        if self.generation == 0 || self.entries.len() != config.top_bar.items.len() {
            return Vec::new();
        }
        self.entries
            .iter()
            .zip(config.top_bar.items.iter())
            .map(|(entry, item)| {
                item.is_enabled() && matches!(entry, PanelEntry::Pill(pill) if !pill.visible)
            })
            .collect()
    }

    /// Returns indices of enabled pills that are currently hidden due to a transient state
    /// (`D3SleepMode::HidePill`, `auto_hide_below_kbs`, `hide_when_full_on_ac`, or `hide_when_zero`
    /// on an existing fan) and must keep lightweight background polling active so they can wake.
    pub(crate) fn transient_hidden_indices(&self, config: &PulseConfig) -> Vec<usize> {
        if self.generation == 0 || self.entries.len() != config.top_bar.items.len() {
            return Vec::new();
        }
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                let item = config.top_bar.items.get(idx)?;
                if item.is_enabled()
                    && matches!(entry, PanelEntry::Pill(pill) if !pill.visible && pill.transiently_hidden)
                {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect()
    }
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

    let mut color_cache = FrameColorCache::new(&resolver, &config.theme);
    let item_count = config.top_bar.items.len();
    let mut entries = Vec::with_capacity(item_count);
    let mut item_keys = Vec::with_capacity(item_count);
    let mut visual_keys = Vec::with_capacity(item_count);

    for (idx, item) in config.top_bar.items.iter().enumerate() {
        match item {
            TopBarItem::Separator(style) => {
                entries.push(PanelEntry::Separator(*style));
                item_keys.push(empty_item_render_key(true));
                visual_keys.push(VisualRenderKey::None);
            }
            TopBarItem::Cpu(cfg) => {
                let (pill, key) = pills::build_cpu_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Gpu(cfg) => {
                let (pill, key) = pills::build_gpu_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Memory(cfg) => {
                let (pill, key) = pills::build_memory_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::FanSensor(cfg) => {
                let (pill, key) =
                    pills::build_fan_sensor_pill(idx, cfg, snapshot, config, &mut color_cache);
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Storage(cfg) => {
                let (pill, key) = pills::build_storage_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Network(cfg) => {
                let (pill, key) = pills::build_network_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
                visual_keys.push(key.visual);
                item_keys.push(key);
                entries.push(PanelEntry::Pill(Box::new(pill)));
            }
            TopBarItem::Battery(cfg) => {
                let (pill, key) = pills::build_battery_pill(
                    idx,
                    cfg,
                    snapshot,
                    history_60s,
                    config,
                    &mut color_cache,
                );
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
// Stack-Cached Localized Panel Strings (Zero Per-Tick Fluent Lock / String Churn)
// ============================================================================

/// Pill prefix category backed by [`CachedPanelStrings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PillLabelKind {
    Cpu,
    Gpu,
    Memory,
    Fan,
    Sensor,
    Storage,
    Network,
    Battery,
}

impl PillLabelKind {
    const fn index(self) -> usize {
        match self {
            Self::Cpu => 0,
            Self::Gpu => 1,
            Self::Memory => 2,
            Self::Fan => 3,
            Self::Sensor => 4,
            Self::Storage => 5,
            Self::Network => 6,
            Self::Battery => 7,
        }
    }
}

/// One-time localized stack strings used by `build_panel_frame` so steady-state polling
/// performs zero Fluent `RwLock` acquisitions and zero heap `String` allocations.
pub(super) struct CachedPanelStrings {
    prefixes: [PanelStr; 8],
    disabled: [A11yStr; 8],
    telemetry: [A11yStr; 8],
    pub(super) gpu_sleeping: PanelStr,
}

impl CachedPanelStrings {
    pub(super) fn prefix(&self, kind: PillLabelKind) -> &str {
        self.prefixes[kind.index()].as_str()
    }

    pub(super) const fn disabled(&self, kind: PillLabelKind) -> A11yStr {
        self.disabled[kind.index()]
    }

    pub(super) const fn telemetry(&self, kind: PillLabelKind) -> A11yStr {
        self.telemetry[kind.index()]
    }
}

static PANEL_STRINGS: OnceLock<CachedPanelStrings> = OnceLock::new();

#[cold]
fn init_panel_strings() -> CachedPanelStrings {
    let raw_prefixes = [
        fl!("panel-pill-cpu"),
        fl!("panel-pill-gpu"),
        fl!("panel-pill-memory"),
        fl!("panel-pill-fan"),
        fl!("panel-pill-sensor"),
        fl!("panel-pill-storage"),
        fl!("panel-pill-network"),
        fl!("panel-pill-battery"),
    ];

    let mut prefixes = [PanelStr::new(); 8];
    let mut disabled = [A11yStr::new(); 8];
    let mut telemetry = [A11yStr::new(); 8];

    for (idx, raw) in raw_prefixes.iter().enumerate() {
        prefixes[idx] = PanelStr::from_str_trunc(raw);
        let dis = fl!("panel-a11y-disabled", prefix = raw.as_str());
        disabled[idx] = A11yStr::from_str_trunc(&dis);
        let tel = fl!("panel-a11y-telemetry", prefix = raw.as_str());
        telemetry[idx] = A11yStr::from_str_trunc(&tel);
    }

    CachedPanelStrings {
        prefixes,
        disabled,
        telemetry,
        gpu_sleeping: PanelStr::from_str_trunc(&fl!("panel-gpu-sleeping")),
    }
}

pub(super) fn panel_strings() -> &'static CachedPanelStrings {
    PANEL_STRINGS.get_or_init(init_panel_strings)
}

// ============================================================================
// Per-Frame Stack Color Memoization & Shared Pill Helpers
// ============================================================================

/// Stack-allocated per-frame memoization for [`ColorResolver::resolve_module`] so
/// repeated modules (e.g. multiple `FanSensor` pills) avoid redundant WCAG 2.1 contrast loops.
pub(super) struct FrameColorCache<'a> {
    resolver: &'a ColorResolver,
    theme: &'a ThemeConfig,
    base: [Option<ResolvedModuleColors>; 8],
}

impl<'a> FrameColorCache<'a> {
    pub(super) const fn new(resolver: &'a ColorResolver, theme: &'a ThemeConfig) -> Self {
        Self {
            resolver,
            theme,
            base: [None; 8],
        }
    }

    pub(super) const fn resolver(&self) -> &'a ColorResolver {
        self.resolver
    }

    pub(super) fn resolve_module(
        &mut self,
        module: ModuleId,
        ov: &ModuleColorOverride,
        metric: Option<MetricThresholdInput>,
    ) -> ResolvedModuleColors {
        if metric.is_some() && has_any_threshold_spec(ov) {
            return self.resolver.resolve_module(module, self.theme, metric);
        }
        let slot = &mut self.base[module_index(module)];
        *slot.get_or_insert_with(|| self.resolver.resolve_module(module, self.theme, None))
    }
}

const fn module_index(module: ModuleId) -> usize {
    match module {
        ModuleId::Cpu => 0,
        ModuleId::Gpu => 1,
        ModuleId::Memory => 2,
        ModuleId::Thermal => 3,
        ModuleId::Fan => 4,
        ModuleId::Storage => 5,
        ModuleId::Network => 6,
        ModuleId::Battery => 7,
    }
}

pub(super) fn merged_override(theme: &ThemeConfig, module: ModuleId) -> ModuleColorOverride {
    theme.module_overrides.get(&module).map_or_else(
        || theme.global_override.clone(),
        |module_ov| module_ov.merge_over(&theme.global_override),
    )
}

pub(super) const fn is_threshold_spec(spec: Option<&ColorSpec>) -> bool {
    matches!(spec, Some(ColorSpec::Threshold { .. }))
}

const fn has_any_threshold_spec(ov: &ModuleColorOverride) -> bool {
    is_threshold_spec(ov.icon.as_ref())
        || is_threshold_spec(ov.primary_text.as_ref())
        || is_threshold_spec(ov.secondary_text.as_ref())
        || is_threshold_spec(ov.graph_stroke.as_ref())
        || is_threshold_spec(ov.pill_bg.as_ref())
        || is_threshold_spec(ov.pill_border.as_ref())
}

pub(super) fn push_segment(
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

pub(super) const fn severity_text_color(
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

pub(super) const fn severity_accent_color(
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

pub(super) fn parse_label(label: Option<&str>, color: Rgba8) -> Option<(PanelStr, Rgba8)> {
    label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| (PanelStr::from_str_trunc(s), color))
}

const fn empty_item_render_key(visible: bool) -> ItemRenderKey {
    ItemRenderKey {
        visible,
        icon: None,
        label: None,
        segment_count: 0,
        segments: [PillSegment {
            text: PanelStr::new(),
            color: Rgba8::TRANSPARENT,
        }; MAX_PILL_SEGMENTS],
        pill_bg: Rgba8::TRANSPARENT,
        pill_border: Rgba8::TRANSPARENT,
        visual: VisualRenderKey::None,
    }
}

/// Builds an accessible screen-reader summary strictly from fields already quantized
/// into [`ItemRenderKey`] (`label`, `segments`, `visual`) so dirty-gate skipping remains exact.
fn build_a11y_summary(
    kind: PillLabelKind,
    label: Option<&(PanelStr, Rgba8)>,
    segments: &[PillSegment],
    visual: VisualData,
) -> A11yStr {
    let strings = panel_strings();
    let head = label.map_or_else(|| strings.prefix(kind), |(lbl, _)| lbl.as_str());

    if !segments.is_empty() {
        let mut out = A11yStr::new();
        out.push_str_trunc(head);
        for seg in segments {
            out.push_str_trunc(" ");
            out.push_str_trunc(seg.text.as_str());
        }
        return out;
    }

    if let VisualData::Bar { ratio, .. } | VisualData::RadialRing { ratio, .. } = visual {
        let mut out = A11yStr::new();
        out.push_str_trunc(head);
        out.push_str_trunc(" ");
        let pct = fmt_percent(Some(ratio * 100.0), 0);
        out.push_str_trunc(pct.as_str());
        return out;
    }

    if label.is_none() {
        strings.telemetry(kind)
    } else {
        A11yStr::from_str_trunc(&fl!("panel-a11y-telemetry", prefix = head))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn finalize_pill(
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
    label_kind: PillLabelKind,
) -> (PanelPillModel, ItemRenderKey) {
    let a11y_summary = build_a11y_summary(
        label_kind,
        label.as_ref(),
        &segments[..segment_count],
        visual,
    );

    #[allow(clippy::cast_possible_truncation)]
    let key = if visible {
        ItemRenderKey {
            visible: true,
            icon,
            label,
            segment_count: segment_count as u8,
            segments: *segments,
            pill_bg: colors.pill_bg,
            pill_border: colors.pill_border,
            visual: visual_key,
        }
    } else {
        empty_item_render_key(false)
    };

    let pill = PanelPillModel {
        item_index,
        target_tab,
        visible,
        transiently_hidden: false,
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

/// Fast-path invisible pill constructor for auto-hidden pills (`HidePill`, `hide_when_zero`,
/// `auto_hide_below_kbs`, `hide_when_full_on_ac`, or absent battery) that skips WCAG color
/// resolution, formatting, and sparkline quantization while producing an identical render key.
pub(super) fn hidden_pill(
    idx: usize,
    target_tab: TabId,
    stacked_two_line: bool,
    label_kind: PillLabelKind,
) -> (PanelPillModel, ItemRenderKey) {
    build_hidden_pill(idx, target_tab, stacked_two_line, label_kind, false)
}

/// Like [`hidden_pill`], marking the pill as transiently hidden so lightweight polling stays
/// active and the pill reappears immediately when activity resumes (`HidePill`, idle Net, etc.).
pub(super) fn transient_hidden_pill(
    idx: usize,
    target_tab: TabId,
    stacked_two_line: bool,
    label_kind: PillLabelKind,
) -> (PanelPillModel, ItemRenderKey) {
    build_hidden_pill(idx, target_tab, stacked_two_line, label_kind, true)
}

fn build_hidden_pill(
    idx: usize,
    target_tab: TabId,
    stacked_two_line: bool,
    label_kind: PillLabelKind,
    transiently_hidden: bool,
) -> (PanelPillModel, ItemRenderKey) {
    let a11y_summary = panel_strings().telemetry(label_kind);
    let key = empty_item_render_key(false);
    let pill = PanelPillModel {
        item_index: idx,
        target_tab,
        visible: false,
        transiently_hidden,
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

pub(super) fn disabled_pill(
    idx: usize,
    target_tab: TabId,
    stacked_two_line: bool,
    label_kind: PillLabelKind,
) -> (PanelPillModel, ItemRenderKey) {
    let a11y_summary = panel_strings().disabled(label_kind);
    let key = empty_item_render_key(false);
    let pill = PanelPillModel {
        item_index: idx,
        target_tab,
        visible: false,
        transiently_hidden: false,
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

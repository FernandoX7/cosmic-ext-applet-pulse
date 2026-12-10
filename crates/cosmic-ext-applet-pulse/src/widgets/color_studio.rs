// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Popover-native 3-tier RGBA + HSVA Color & Hex Studio state, pure helpers, and Tier-3 widget.
//!
//! Intentionally avoids `libcosmic`'s built-in HSV picker (which lacks alpha and `#RRGGBBAA`
//! editing) in favor of pure [`Rgba8`] + HSVA state rendered natively inside Pulse's `440 px`
//! Frosted-Glass popover (`<= 416 px` inner width).

#![allow(dead_code)] // M4 wires mutating helpers from applet.rs; keep clean until M4 integration.

use std::f32::consts::FRAC_PI_2;

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::gradient::Linear;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Gradient, Length, Padding, Radians};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, ContrastRating, HexColorError, ModuleColorOverride, ModuleId,
    PillContainerStyle, PresetSwatch, PulseConfig, Rgba8, ThemeBundle, ThemeBundleError,
    ThemeBundleFormat, ThemeConfig, ThemeContext, ThresholdMode, auto_adjust_contrast,
    contrast_rating, contrast_ratio, export_theme_bundle, import_theme_bundle_auto,
};

use crate::fl;
use crate::icons::PulseIcon;
use crate::localize::contrast_rating_label;
use crate::views::settings::{SettingsContext, SettingsMessage};
use crate::widgets::{bento_card, rgba8_to_color, status_badge};

/// 24 curated accessible RGBA swatches displayed in Tier 3 of the Color & Hex Studio.
pub(crate) const CURATED_SWATCHES: &[(&str, Rgba8)] = &[
    ("cosmic-cyan", Rgba8::rgb(0x94, 0xEB, 0xEB)),
    ("teal", Rgba8::rgb(0x2D, 0xD4, 0xBF)),
    ("sapphire", Rgba8::rgb(0x3B, 0x82, 0xF6)),
    ("indigo", Rgba8::rgb(0x63, 0x66, 0xF1)),
    ("amethyst", Rgba8::rgb(0xA8, 0x55, 0xF7)),
    ("rose", Rgba8::rgb(0xF4, 0x3F, 0x5E)),
    ("coral", Rgba8::rgb(0xFB, 0x71, 0x85)),
    ("amber", Rgba8::rgb(0xF5, 0x9E, 0x0B)),
    ("emerald", Rgba8::rgb(0x10, 0xB9, 0x81)),
    ("mint", Rgba8::rgb(0x34, 0xD3, 0x99)),
    ("sky", Rgba8::rgb(0x38, 0xBD, 0xF8)),
    ("lavender", Rgba8::rgb(0xC0, 0x84, 0xFC)),
    ("crimson", Rgba8::rgb(0xEF, 0x44, 0x44)),
    ("gold", Rgba8::rgb(0xFA, 0xCC, 0x15)),
    ("lime", Rgba8::rgb(0x84, 0xCC, 0x16)),
    ("cobalt", Rgba8::rgb(0x25, 0x63, 0xEB)),
    ("slate", Rgba8::rgb(0x64, 0x74, 0x8B)),
    ("graphite", Rgba8::rgb(0x33, 0x41, 0x55)),
    ("charcoal", Rgba8::rgb(0x1E, 0x29, 0x3B)),
    ("ink", Rgba8::rgb(0x0F, 0x17, 0x2A)),
    ("frost", Rgba8::rgb(0xF8, 0xFA, 0xFC)),
    ("cloud", Rgba8::rgb(0xCB, 0xD5, 0xE1)),
    ("glass-dark", Rgba8::new(0x18, 0x18, 0x26, 0xB8)),
    ("glass-light", Rgba8::new(0xF8, 0xFA, 0xFC, 0xC0)),
];

fn curated_swatch_display_name(id: &str) -> String {
    match id {
        "cosmic-cyan" => fl!("color-studio-swatch-cosmic-cyan"),
        "teal" => fl!("color-studio-swatch-teal"),
        "sapphire" => fl!("color-studio-swatch-sapphire"),
        "indigo" => fl!("color-studio-swatch-indigo"),
        "amethyst" => fl!("color-studio-swatch-amethyst"),
        "rose" => fl!("color-studio-swatch-rose"),
        "coral" => fl!("color-studio-swatch-coral"),
        "amber" => fl!("color-studio-swatch-amber"),
        "emerald" => fl!("color-studio-swatch-emerald"),
        "mint" => fl!("color-studio-swatch-mint"),
        "sky" => fl!("color-studio-swatch-sky"),
        "lavender" => fl!("color-studio-swatch-lavender"),
        "crimson" => fl!("color-studio-swatch-crimson"),
        "gold" => fl!("color-studio-swatch-gold"),
        "lime" => fl!("color-studio-swatch-lime"),
        "cobalt" => fl!("color-studio-swatch-cobalt"),
        "slate" => fl!("color-studio-swatch-slate"),
        "graphite" => fl!("color-studio-swatch-graphite"),
        "charcoal" => fl!("color-studio-swatch-charcoal"),
        "ink" => fl!("color-studio-swatch-ink"),
        "frost" => fl!("color-studio-swatch-frost"),
        "cloud" => fl!("color-studio-swatch-cloud"),
        "glass-dark" => fl!("color-studio-swatch-glass-dark"),
        "glass-light" => fl!("color-studio-swatch-glass-light"),
        other => other.to_owned(),
    }
}

/// Override element inside [`pulse_config::ModuleColorOverride`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum ColorElement {
    #[default]
    Icon,
    PrimaryText,
    SecondaryText,
    GraphStroke,
    GraphFill,
    PillBg,
    PillBorder,
    Warn,
    Critical,
}

impl ColorElement {
    /// All 9 overrideable color/alpha elements in deterministic UI order.
    pub(crate) const ALL: [Self; 9] = [
        Self::Icon,
        Self::PrimaryText,
        Self::SecondaryText,
        Self::GraphStroke,
        Self::GraphFill,
        Self::PillBg,
        Self::PillBorder,
        Self::Warn,
        Self::Critical,
    ];

    /// Human-readable label shown in the Color Studio target selector.
    pub(crate) fn display_name(self) -> String {
        match self {
            Self::Icon => fl!("color-studio-element-icon"),
            Self::PrimaryText => fl!("color-studio-element-primary-text"),
            Self::SecondaryText => fl!("color-studio-element-secondary-text"),
            Self::GraphStroke => fl!("color-studio-element-graph-stroke"),
            Self::GraphFill => fl!("color-studio-element-graph-fill"),
            Self::PillBg => fl!("color-studio-element-pill-bg"),
            Self::PillBorder => fl!("color-studio-element-pill-border"),
            Self::Warn => fl!("color-studio-element-warn"),
            Self::Critical => fl!("color-studio-element-critical"),
        }
    }

    /// Short concise label for compact 2-column Tier-2 chips.
    pub(crate) fn short_name(self) -> String {
        match self {
            Self::Icon => fl!("color-studio-element-short-icon"),
            Self::PrimaryText => fl!("color-studio-element-short-primary-text"),
            Self::SecondaryText => fl!("color-studio-element-short-secondary-text"),
            Self::GraphStroke => fl!("color-studio-element-short-graph-stroke"),
            Self::GraphFill => fl!("color-studio-element-short-graph-fill"),
            Self::PillBg => fl!("color-studio-element-short-pill-bg"),
            Self::PillBorder => fl!("color-studio-element-short-pill-border"),
            Self::Warn => fl!("color-studio-element-short-warn"),
            Self::Critical => fl!("color-studio-element-short-critical"),
        }
    }

    /// Reads the explicit [`ColorSpec`] override for this element, if any (`GraphFill` uses `alpha`).
    pub(crate) const fn spec_in(self, ov: &ModuleColorOverride) -> Option<ColorSpec> {
        match self {
            Self::Icon => ov.icon,
            Self::PrimaryText => ov.primary_text,
            Self::SecondaryText => ov.secondary_text,
            Self::GraphStroke => ov.graph_stroke,
            Self::GraphFill => None,
            Self::PillBg => ov.pill_bg,
            Self::PillBorder => ov.pill_border,
            Self::Warn => ov.warn,
            Self::Critical => ov.critical,
        }
    }

    /// Writes `spec` into the matching [`ModuleColorOverride`] field (`GraphFill` is a no-op).
    pub(crate) fn set_spec_in(self, ov: &mut ModuleColorOverride, spec: Option<ColorSpec>) {
        match self {
            Self::Icon => ov.icon = spec,
            Self::PrimaryText => ov.primary_text = spec,
            Self::SecondaryText => ov.secondary_text = spec,
            Self::GraphStroke => ov.graph_stroke = spec,
            Self::GraphFill => {}
            Self::PillBg => ov.pill_bg = spec,
            Self::PillBorder => ov.pill_border = spec,
            Self::Warn => ov.warn = spec,
            Self::Critical => ov.critical = spec,
        }
    }

    /// Returns `true` when this element has an explicit override in `ov`.
    pub(crate) const fn is_overridden_in(self, ov: &ModuleColorOverride) -> bool {
        match self {
            Self::GraphFill => ov.graph_fill_alpha.is_some(),
            _ => self.spec_in(ov).is_some(),
        }
    }
}

/// Target scope for an edit inside [`ColorStudioState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ColorTarget {
    Global(ColorElement),
    Module(ModuleId, ColorElement),
}

impl Default for ColorTarget {
    fn default() -> Self {
        Self::Global(ColorElement::Icon)
    }
}

impl ColorTarget {
    /// Returns the element part of this target.
    pub(crate) const fn element(self) -> ColorElement {
        match self {
            Self::Global(el) | Self::Module(_, el) => el,
        }
    }

    /// Returns the optional module scope (`None` for Global).
    pub(crate) const fn module(self) -> Option<ModuleId> {
        match self {
            Self::Global(_) => None,
            Self::Module(id, _) => Some(id),
        }
    }

    /// Human-readable label for the active target indicator.
    pub(crate) fn display_label(self) -> String {
        match self {
            Self::Global(el) => fl!("color-studio-target-global", element = el.display_name()),
            Self::Module(id, el) => fl!(
                "color-studio-target-module",
                module = module_display_name(id),
                element = el.display_name()
            ),
        }
    }
}

/// Active threshold stop being edited when `threshold_editing == true`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum ThresholdStop {
    #[default]
    Normal,
    Warn,
    Critical,
}

impl ThresholdStop {
    pub(crate) const ALL: [Self; 3] = [Self::Normal, Self::Warn, Self::Critical];

    pub(crate) fn label(self) -> String {
        match self {
            Self::Normal => fl!("color-studio-stop-normal"),
            Self::Warn => fl!("color-studio-stop-warn"),
            Self::Critical => fl!("color-studio-stop-critical"),
        }
    }
}

/// Interactive RGBA + HSVA + hex + threshold + bundle I/O state for the Color & Hex Studio.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ColorStudioState {
    pub target: ColorTarget,
    pub active_rgba: Rgba8,
    pub hsva: (f32, f32, f32, f32),
    pub hex_input: String,
    pub hex_error: Option<String>,
    pub threshold_editing: bool,
    pub threshold_stop: ThresholdStop,
    pub threshold_normal: Rgba8,
    pub threshold_warn: Rgba8,
    pub threshold_critical: Rgba8,
    pub threshold_mode: ThresholdMode,
    pub bundle_io_text: String,
    pub bundle_name: String,
    pub bundle_status: Option<Result<String, String>>,
    pub bundle_format: ThemeBundleFormat,
    pub expanded_module: Option<ModuleId>,
}

impl Default for ColorStudioState {
    fn default() -> Self {
        let initial = Rgba8::rgb(0x94, 0xEB, 0xEB);
        Self {
            target: ColorTarget::default(),
            active_rgba: initial,
            hsva: initial.to_hsva(),
            hex_input: initial.to_hex_string(),
            hex_error: None,
            threshold_editing: false,
            threshold_stop: ThresholdStop::Normal,
            threshold_normal: Rgba8::rgb(0x34, 0xD3, 0x99),
            threshold_warn: Rgba8::rgb(0xFB, 0xBF, 0x24),
            threshold_critical: Rgba8::rgb(0xF8, 0x71, 0x71),
            threshold_mode: ThresholdMode::Step,
            bundle_io_text: String::new(),
            bundle_name: fl!("color-studio-default-theme-name"),
            bundle_status: None,
            bundle_format: ThemeBundleFormat::Ron,
            expanded_module: None,
        }
    }
}

impl ColorStudioState {
    /// Synchronizes `active_rgba`, `hsva`, `hex_input`, and clears `hex_error` from `rgba`.
    pub(crate) fn sync_from_rgba(&mut self, rgba: Rgba8) {
        self.active_rgba = rgba;
        self.hsva = rgba.to_hsva();
        self.hex_input = rgba.to_hex_string();
        self.hex_error = None;
    }

    /// Synchronizes editor state from `rgba` and writes into the selected threshold stop when
    /// `threshold_editing == true`.
    pub(crate) fn set_active_rgba_for_stop(&mut self, rgba: Rgba8) {
        self.sync_from_rgba(rgba);
        if self.threshold_editing {
            self.write_active_threshold_stop(rgba);
        }
    }

    /// Updates `hsva` directly (preserving Hue when `S == 0` or `V == 0`) and returns new `Rgba8`.
    pub(crate) fn set_hsva(&mut self, h: f32, s: f32, v: f32, a: f32) -> Rgba8 {
        let h_norm = if h.is_finite() {
            h.rem_euclid(360.0)
        } else {
            0.0
        };
        let s_clamped = if s.is_finite() {
            s.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let v_clamped = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let a_clamped = if a.is_finite() {
            a.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.hsva = (h_norm, s_clamped, v_clamped, a_clamped);
        let rgba = Rgba8::from_hsva(h_norm, s_clamped, v_clamped, a_clamped);
        self.active_rgba = rgba;
        self.hex_input = rgba.to_hex_string();
        self.hex_error = None;
        if self.threshold_editing {
            self.write_active_threshold_stop(rgba);
        }
        rgba
    }

    /// Updates `hex_input` live while typing and sets instant `hex_error` validation feedback.
    pub(crate) fn set_hex_input_live(&mut self, raw: String) {
        let trimmed = raw.trim();
        self.hex_error = if trimmed.is_empty() {
            Some(fl!("color-studio-hex-hint"))
        } else {
            Rgba8::from_hex(trimmed)
                .err()
                .map(|e| format_hex_color_error(&e))
        };
        self.hex_input = raw;
    }

    /// Validates and applies a hex color input (`#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, with/without `#`).
    pub(crate) fn apply_hex_input(&mut self, raw: &str) -> Result<Rgba8, HexColorError> {
        match Rgba8::from_hex(raw.trim()) {
            Ok(rgba) => {
                self.set_active_rgba_for_stop(rgba);
                Ok(rgba)
            }
            Err(err) => {
                self.hex_error = Some(format_hex_color_error(&err));
                Err(err)
            }
        }
    }

    /// Selects which threshold stop (`Normal` / `Warn` / `Critical`) is edited by sliders & hex.
    pub(crate) fn select_threshold_stop(&mut self, stop: ThresholdStop) {
        self.threshold_stop = stop;
        let stop_color = self.read_threshold_stop(stop);
        self.sync_from_rgba(stop_color);
    }

    /// Toggles between solid color mode and dynamic threshold mode, seeding palette-coherent
    /// stops on activation.
    pub(crate) fn set_threshold_editing(
        &mut self,
        enabled: bool,
        panel_ctx: ThemeContext,
        theme: &ThemeConfig,
    ) {
        self.threshold_editing = enabled;
        if enabled {
            let resolver = ColorResolver::from_theme_config(panel_ctx, theme);
            let spec = resolve_effective_spec(theme, self.target);
            if let ColorSpec::Threshold {
                normal,
                warn,
                critical,
                mode,
            } = spec
            {
                self.threshold_normal = normal;
                self.threshold_warn = warn;
                self.threshold_critical = critical;
                self.threshold_mode = mode;
            } else {
                self.threshold_normal = self.active_rgba;
                self.threshold_warn =
                    resolver.resolve(&ColorSpec::Preset(PresetSwatch::Warn), None);
                self.threshold_critical =
                    resolver.resolve(&ColorSpec::Preset(PresetSwatch::Critical), None);
            }
            let current = self.read_threshold_stop(self.threshold_stop);
            self.sync_from_rgba(current);
        } else {
            self.sync_from_rgba(self.threshold_normal);
        }
    }

    /// Builds a [`ColorSpec`] from the current studio state (`Threshold` or `CustomHex`).
    pub(crate) const fn build_color_spec(&self) -> ColorSpec {
        if self.threshold_editing {
            ColorSpec::Threshold {
                normal: self.threshold_normal,
                warn: self.threshold_warn,
                critical: self.threshold_critical,
                mode: self.threshold_mode,
            }
        } else {
            ColorSpec::CustomHex(self.active_rgba)
        }
    }

    /// Synchronizes the entire studio state from `theme` + `panel_ctx` for the active `self.target`.
    pub(crate) fn sync_from_config(&mut self, panel_ctx: ThemeContext, theme: &ThemeConfig) {
        let resolver = ColorResolver::from_theme_config(panel_ctx, theme);
        let spec = resolve_effective_spec(theme, self.target);
        match spec {
            ColorSpec::Threshold {
                normal,
                warn,
                critical,
                mode,
            } if self.target.element() != ColorElement::GraphFill => {
                self.threshold_editing = true;
                self.threshold_normal = normal;
                self.threshold_warn = warn;
                self.threshold_critical = critical;
                self.threshold_mode = mode;
                let active_stop_rgba = self.read_threshold_stop(self.threshold_stop);
                self.sync_from_rgba(active_stop_rgba);
            }
            _ => {
                self.threshold_editing = false;
                let rgba = resolve_target_rgba(panel_ctx, theme, self.target);
                self.sync_from_rgba(rgba);
                self.threshold_normal = rgba;
                self.threshold_warn =
                    resolver.resolve(&ColorSpec::Preset(PresetSwatch::Warn), None);
                self.threshold_critical =
                    resolver.resolve(&ColorSpec::Preset(PresetSwatch::Critical), None);
            }
        }
    }

    const fn read_threshold_stop(&self, stop: ThresholdStop) -> Rgba8 {
        match stop {
            ThresholdStop::Normal => self.threshold_normal,
            ThresholdStop::Warn => self.threshold_warn,
            ThresholdStop::Critical => self.threshold_critical,
        }
    }

    fn write_active_threshold_stop(&mut self, rgba: Rgba8) {
        match self.threshold_stop {
            ThresholdStop::Normal => self.threshold_normal = rgba,
            ThresholdStop::Warn => self.threshold_warn = rgba,
            ThresholdStop::Critical => self.threshold_critical = rgba,
        }
    }
}

fn format_hex_color_error(err: &HexColorError) -> String {
    match err {
        HexColorError::Empty => fl!("color-studio-hex-err-empty"),
        HexColorError::UnexpectedPrefix => fl!("color-studio-hex-err-prefix"),
        HexColorError::InvalidLength { actual } => {
            fl!("color-studio-hex-err-length", actual = actual)
        }
        HexColorError::InvalidHexDigit { index, ch } => {
            fl!(
                "color-studio-hex-err-digit",
                ch = ch.to_string(),
                index = index
            )
        }
    }
}

/// Human-readable display name for [`ModuleId`].
pub(crate) fn module_display_name(module: ModuleId) -> String {
    match module {
        ModuleId::Cpu => fl!("color-studio-module-cpu"),
        ModuleId::Gpu => fl!("color-studio-module-gpu"),
        ModuleId::Memory => fl!("color-studio-module-memory"),
        ModuleId::Thermal => fl!("color-studio-module-thermal"),
        ModuleId::Fan => fl!("color-studio-module-fan"),
        ModuleId::Storage => fl!("color-studio-module-storage"),
        ModuleId::Network => fl!("color-studio-module-network"),
        ModuleId::Battery => fl!("color-studio-module-battery"),
    }
}

/// Semantic [`PulseIcon`] associated with [`ModuleId`].
pub(crate) const fn module_icon(module: ModuleId) -> PulseIcon {
    match module {
        ModuleId::Cpu => PulseIcon::Cpu,
        ModuleId::Gpu => PulseIcon::Gpu,
        ModuleId::Memory => PulseIcon::Memory,
        ModuleId::Thermal => PulseIcon::Thermal,
        ModuleId::Fan => PulseIcon::Fan,
        ModuleId::Storage => PulseIcon::Storage,
        ModuleId::Network => PulseIcon::Network,
        ModuleId::Battery => PulseIcon::Battery,
    }
}

/// Returns the default palette [`ColorSpec`] for a [`ColorTarget`].
pub(crate) const fn default_color_spec(target: ColorTarget) -> ColorSpec {
    let primary_swatch = match target.module() {
        Some(m) => m.primary_swatch(),
        None => PresetSwatch::Accent,
    };
    match target.element() {
        ColorElement::Icon | ColorElement::GraphStroke | ColorElement::GraphFill => {
            ColorSpec::Preset(primary_swatch)
        }
        ColorElement::PrimaryText => ColorSpec::Preset(PresetSwatch::PrimaryText),
        ColorElement::SecondaryText => ColorSpec::Preset(PresetSwatch::SecondaryText),
        ColorElement::PillBg => ColorSpec::Preset(PresetSwatch::Surface),
        ColorElement::PillBorder => ColorSpec::Preset(PresetSwatch::Border),
        ColorElement::Warn => ColorSpec::Preset(PresetSwatch::Warn),
        ColorElement::Critical => ColorSpec::Preset(PresetSwatch::Critical),
    }
}

/// Reads the explicit override [`ColorSpec`] at `target`, or `None` if inheriting.
pub(crate) fn read_target_override_spec(
    theme: &ThemeConfig,
    target: ColorTarget,
) -> Option<ColorSpec> {
    match target {
        ColorTarget::Global(el) => el.spec_in(&theme.global_override),
        ColorTarget::Module(id, el) => theme
            .module_overrides
            .get(&id)
            .and_then(|ov| el.spec_in(ov)),
    }
}

/// Writes an explicit override [`ColorSpec`] (or clears it with `None`) at `target`,
/// pruning empty per-module override maps.
pub(crate) fn write_target_override_spec(
    theme: &mut ThemeConfig,
    target: ColorTarget,
    spec: Option<ColorSpec>,
) {
    match target {
        ColorTarget::Global(el) => el.set_spec_in(&mut theme.global_override, spec),
        ColorTarget::Module(id, el) => {
            if let Some(s) = spec {
                let entry = theme.module_overrides.entry(id).or_default();
                el.set_spec_in(entry, Some(s));
            } else if let Some(entry) = theme.module_overrides.get_mut(&id) {
                el.set_spec_in(entry, None);
                if entry.is_empty() {
                    theme.module_overrides.remove(&id);
                }
            }
        }
    }
}

/// Resolves the effective [`ColorSpec`] for `target` through the 3-tier cascade
/// (`Module` override -> `Global` override -> Palette default).
pub(crate) fn resolve_effective_spec(theme: &ThemeConfig, target: ColorTarget) -> ColorSpec {
    match target {
        ColorTarget::Global(el) => el
            .spec_in(&theme.global_override)
            .unwrap_or_else(|| default_color_spec(target)),
        ColorTarget::Module(id, el) => theme
            .module_overrides
            .get(&id)
            .and_then(|ov| el.spec_in(ov))
            .or_else(|| el.spec_in(&theme.global_override))
            .unwrap_or_else(|| default_color_spec(target)),
    }
}

/// Reads the effective `graph_fill_alpha` `[0.0, 1.0]` for `scope` (`None` = Global).
pub(crate) fn read_graph_fill_alpha(theme: &ThemeConfig, scope: Option<ModuleId>) -> f32 {
    let global_alpha = theme
        .global_override
        .effective_graph_fill_alpha(theme.effective_default_graph_fill_alpha());
    match scope {
        None => global_alpha,
        Some(id) => theme.module_overrides.get(&id).map_or(global_alpha, |ov| {
            ov.effective_graph_fill_alpha(global_alpha)
        }),
    }
}

/// Sets `graph_fill_alpha` `[0.0, 1.0]` for `scope` (`None` updates global override & default).
pub(crate) fn write_graph_fill_alpha(theme: &mut ThemeConfig, scope: Option<ModuleId>, alpha: f32) {
    let clamped = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        pulse_config::DEFAULT_GRAPH_FILL_ALPHA
    };
    match scope {
        None => {
            theme.global_override.graph_fill_alpha = Some(clamped);
            theme.default_graph_fill_alpha = clamped;
        }
        Some(id) => {
            theme
                .module_overrides
                .entry(id)
                .or_default()
                .graph_fill_alpha = Some(clamped);
        }
    }
}

/// Resolves a preview [`Rgba8`] color for `target` against `panel_ctx` and `theme`.
pub(crate) fn resolve_target_rgba(
    panel_ctx: ThemeContext,
    theme: &ThemeConfig,
    target: ColorTarget,
) -> Rgba8 {
    let resolver = ColorResolver::from_theme_config(panel_ctx, theme);
    if target.element() == ColorElement::GraphFill {
        let stroke_target = match target {
            ColorTarget::Global(_) => ColorTarget::Global(ColorElement::GraphStroke),
            ColorTarget::Module(id, _) => ColorTarget::Module(id, ColorElement::GraphStroke),
        };
        let stroke_spec = resolve_effective_spec(theme, stroke_target);
        let stroke = resolver.resolve(&stroke_spec, None);
        let alpha = read_graph_fill_alpha(theme, target.module());
        return stroke.with_alpha_f32(alpha);
    }

    let spec = resolve_effective_spec(theme, target);
    resolver.resolve(&spec, None)
}

/// Applies `spec` globally to `element` AND clears per-module overrides for `element` across all
/// 8 modules so module overrides do not shadow the applied global color.
pub(crate) fn apply_target_color_to_all(
    theme: &mut ThemeConfig,
    element: ColorElement,
    spec: ColorSpec,
) {
    if element == ColorElement::GraphFill {
        return;
    }
    element.set_spec_in(&mut theme.global_override, Some(spec));
    for module_id in ModuleId::ALL {
        if let Some(ov) = theme.module_overrides.get_mut(&module_id) {
            element.set_spec_in(ov, None);
            if ov.is_empty() {
                theme.module_overrides.remove(&module_id);
            }
        }
    }
}

/// Applies `alpha` globally to `graph_fill_alpha` and clears per-module `graph_fill_alpha`
/// overrides across all 8 modules.
pub(crate) fn apply_graph_fill_alpha_to_all(theme: &mut ThemeConfig, alpha: f32) {
    let clamped = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        pulse_config::DEFAULT_GRAPH_FILL_ALPHA
    };
    theme.default_graph_fill_alpha = clamped;
    theme.global_override.graph_fill_alpha = Some(clamped);
    for module_id in ModuleId::ALL {
        if let Some(ov) = theme.module_overrides.get_mut(&module_id) {
            ov.graph_fill_alpha = None;
            if ov.is_empty() {
                theme.module_overrides.remove(&module_id);
            }
        }
    }
}

/// Clears all color overrides for `scope` (`None` = global overrides, `Some(id)` = module overrides).
pub(crate) fn reset_module_colors(theme: &mut ThemeConfig, scope: Option<ModuleId>) {
    match scope {
        None => theme.global_override = ModuleColorOverride::default(),
        Some(id) => {
            theme.module_overrides.remove(&id);
        }
    }
}

/// Clears both global and all per-module overrides while keeping the active palette and contrast settings.
pub(crate) fn reset_all_colors_to_palette(theme: &mut ThemeConfig) {
    theme.global_override = ModuleColorOverride::default();
    theme.module_overrides.clear();
}

/// Counts how many override fields are actively set in `ov`.
pub(crate) fn count_override_fields(ov: &ModuleColorOverride) -> usize {
    ColorElement::ALL
        .iter()
        .filter(|el| el.is_overridden_in(ov))
        .count()
}

/// Computes the effective panel background surface under the active container style.
pub(crate) fn effective_panel_surface(panel_ctx: ThemeContext, config: &PulseConfig) -> Rgba8 {
    if config.top_bar.container_style == PillContainerStyle::Borderless {
        return panel_ctx.bg_base;
    }
    let resolver = ColorResolver::from_theme_config(panel_ctx, &config.theme);
    let pill_bg = resolver.resolve(
        &config
            .theme
            .global_override
            .pill_bg
            .unwrap_or(ColorSpec::Preset(PresetSwatch::Surface)),
        None,
    );
    pill_bg.alpha_blend_over(panel_ctx.bg_base)
}

/// Computes WCAG 2.1 contrast ratio and rating for `fg` over `bg`.
pub(crate) fn wcag_badge(fg: Rgba8, bg: Rgba8) -> (f64, ContrastRating) {
    (contrast_ratio(fg, bg), contrast_rating(fg, bg))
}

/// Formats a compact WCAG 2.1 badge label (e.g. `"AAA 7.2:1"`), rating, ratio, and whether it
/// meets `min_ratio`.
pub(crate) fn wcag_badge_status(
    fg: Rgba8,
    bg: Rgba8,
    min_ratio: f64,
) -> (String, ContrastRating, f64, bool) {
    let (ratio, rating) = wcag_badge(fg, bg);
    let passes = ratio >= min_ratio;
    let label = fl!(
        "color-studio-wcag-badge",
        rating = contrast_rating_label(rating),
        ratio = format!("{ratio:.1}")
    );
    (label, rating, ratio, passes)
}

/// Adjusts `fg` lightness/alpha minimally to achieve `min_ratio` contrast against `bg`.
pub(crate) fn auto_fix_contrast(fg: Rgba8, bg: Rgba8, min_ratio: f64) -> Rgba8 {
    auto_adjust_contrast(fg, bg, min_ratio)
}

/// Exports `theme` as a validated shareable [`ThemeBundle`] string in `format`.
pub(crate) fn export_theme_text(
    name: &str,
    theme: &ThemeConfig,
    format: ThemeBundleFormat,
) -> Result<String, ThemeBundleError> {
    let bundle = ThemeBundle::from_theme_config(name, None, theme);
    export_theme_bundle(&bundle, format)
}

/// Imports a RON or compact JSON [`ThemeBundle`] string into a [`ThemeConfig`].
pub(crate) fn import_theme_text(raw: &str) -> Result<ThemeConfig, ThemeBundleError> {
    import_theme_bundle_auto(raw).map(|bundle| bundle.to_theme_config())
}

// ============================================================================
// Tier 3 Interactive Color & Hex Studio Widget
// ============================================================================

/// Renders the Tier 3 Interactive Inline Color & Hex Editor inside `<= 416 px` inner width.
pub(crate) fn view_editor<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let studio = &ctx.state.color_studio;
    let resolver = ColorResolver::from_theme_config(ctx.panel_theme_ctx, &ctx.config.theme);
    let secondary_color = resolver.resolve(&ColorSpec::Preset(PresetSwatch::SecondaryText), None);
    let warn_color = resolver.resolve(&ColorSpec::Preset(PresetSwatch::Warn), None);
    let ok_color = resolver.resolve(&ColorSpec::Preset(PresetSwatch::Ok), None);
    let crit_color = resolver.resolve(&ColorSpec::Preset(PresetSwatch::Critical), None);

    let panel_surface = effective_panel_surface(ctx.panel_theme_ctx, ctx.config);
    let min_ratio = f64::from(ctx.config.theme.effective_min_contrast_ratio());
    let (badge_text, rating, _ratio, passes_min) =
        wcag_badge_status(studio.active_rgba, panel_surface, min_ratio);
    let badge_color = match rating {
        ContrastRating::AAA | ContrastRating::AA => ok_color,
        ContrastRating::LargeAA => warn_color,
        ContrastRating::Low => crit_color,
    };

    let target_el = studio.target.element();
    let is_graph_fill = target_el == ColorElement::GraphFill;

    let mut content = widget::column::with_capacity(8)
        .spacing(8)
        .width(Length::Fill)
        .push(render_editor_header(
            studio,
            panel_surface,
            secondary_color,
            badge_text,
            badge_color,
            is_graph_fill,
        ));

    if !passes_min && !is_graph_fill && target_el != ColorElement::PillBg {
        content = content.push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .spacing(6)
                .width(Length::Fill)
                .push(
                    widget::text::caption(fl!(
                        "color-studio-contrast-below",
                        ratio = format!("{min_ratio:.1}")
                    ))
                    .size(10.5)
                    .class(theme::Text::Color(rgba8_to_color(warn_color))),
                )
                .push(widget::space::horizontal().width(Length::Fill))
                .push(compact_action_button(
                    fl!("color-studio-fix-contrast"),
                    fl!("color-studio-fix-contrast-desc"),
                    SettingsMessage::AutoAdjustCurrentColor,
                )),
        );
    }

    if is_graph_fill {
        content = content.push(render_graph_fill_editor(studio));
        return bento_card(content).into();
    }

    content = content.push(render_hex_input_row(studio));

    if let Some(ref err) = studio.hex_error {
        content = content.push(
            widget::text::caption(err.clone())
                .size(10.5)
                .class(theme::Text::Color(rgba8_to_color(crit_color))),
        );
    }

    content = content
        .push(render_hsva_sliders(studio, secondary_color))
        .push(render_threshold_controls(studio, secondary_color))
        .push(render_curated_swatches(studio, secondary_color))
        .push(render_recent_swatches(
            &ctx.config.top_bar.recent_hex_colors,
            studio.active_rgba,
            secondary_color,
        ));

    bento_card(content).into()
}

fn render_editor_header<'a>(
    studio: &ColorStudioState,
    panel_surface: Rgba8,
    secondary_color: Rgba8,
    badge_text: String,
    badge_color: Rgba8,
    is_graph_fill: bool,
) -> Element<'a, SettingsMessage> {
    let preview_swatch = render_preview_swatch(studio.active_rgba, panel_surface);
    let target_title = widget::text::caption(studio.target.display_label())
        .size(12.0)
        .font(font::semibold())
        .wrapping(Wrapping::None);
    let sub_hex = if is_graph_fill {
        let pct = (f32::from(studio.active_rgba.a) / 255.0 * 100.0).round();
        fl!(
            "color-studio-fill-opacity-sub",
            percent = format!("{pct:.0}")
        )
    } else if studio.threshold_editing {
        fl!(
            "color-studio-stop-sub",
            stop = studio.threshold_stop.label(),
            hex = studio.active_rgba.to_hex_string()
        )
    } else {
        studio.active_rgba.to_hex_string()
    };

    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(preview_swatch)
        .push(
            widget::column::with_capacity(2)
                .spacing(1)
                .width(Length::Fill)
                .push(target_title)
                .push(
                    widget::text::caption(sub_hex)
                        .size(10.5)
                        .font(font::mono())
                        .wrapping(Wrapping::None)
                        .class(theme::Text::Color(rgba8_to_color(secondary_color))),
                ),
        )
        .push(status_badge(badge_text, badge_color))
        .into()
}

fn render_graph_fill_editor<'a>(studio: &ColorStudioState) -> Element<'a, SettingsMessage> {
    let alpha_pct = (f32::from(studio.active_rgba.a) / 255.0 * 100.0).round();
    let scope = studio.target.module();
    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(widget::text::caption(fl!("color-studio-area-fill-opacity")).size(11.0))
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(fl!(
                        "color-studio-percent-value",
                        value = format!("{alpha_pct:.0}")
                    ))
                    .size(11.0)
                    .font(font::mono()),
                ),
        )
        .push(
            widget::slider(0.0..=100.0, alpha_pct, move |pct| {
                SettingsMessage::SetGraphFillAlpha(scope, pct / 100.0)
            })
            .step(1.0_f32)
            .height(18.0)
            .handle_height(16.0)
            .handle_width(16.0)
            .name(fl!("color-studio-graph-fill-opacity-a11y"))
            .description(fl!("color-studio-graph-fill-opacity-desc")),
        )
        .into()
}

fn render_hex_input_row(studio: &ColorStudioState) -> Element<'_, SettingsMessage> {
    let hex_field = widget::text_input(fl!("color-studio-hex-placeholder"), &studio.hex_input)
        .on_input(SettingsMessage::SetEditorHexInput)
        .on_submit(|_| SettingsMessage::CommitEditorHex)
        .font(font::mono())
        .size(12.0)
        .padding(Padding::from([5, 8]))
        .width(Length::Fill);

    widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(hex_field)
        .push(compact_action_button(
            fl!("common-apply"),
            fl!("color-studio-hex-apply-desc"),
            SettingsMessage::CommitEditorHex,
        ))
        .push(compact_action_button(
            fl!("common-copy"),
            fl!("color-studio-hex-copy-desc"),
            SettingsMessage::CopyEditorHex,
        ))
        .push(compact_action_button(
            fl!("color-studio-paste"),
            fl!("color-studio-hex-paste-desc"),
            SettingsMessage::PasteEditorHex,
        ))
        .into()
}

fn render_preview_swatch<'a>(fg: Rgba8, surface: Rgba8) -> Element<'a, SettingsMessage> {
    let blended = rgba8_to_color(fg.alpha_blend_over(surface));
    let raw = rgba8_to_color(fg);
    let inner = widget::container(widget::space())
        .width(Length::Fixed(18.0))
        .height(Length::Fixed(18.0))
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(raw)),
                border: Border {
                    color: Color::from(cosmic.background(theme.transparent).divider)
                        .scale_alpha(0.35),
                    width: 0.5,
                    radius: 4.0.into(),
                },
                snap: true,
                ..Default::default()
            }
        }));

    widget::container(inner)
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .align_x(Horizontal::Center)
        .align_y(Alignment::Center)
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(blended)),
                border: Border {
                    color: Color::from(cosmic.background(theme.transparent).divider),
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_xs.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn render_hsva_sliders<'a>(
    studio: &ColorStudioState,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let (h, s, v, a) = studio.hsva;
    let h_display = h.round().rem_euclid(360.0);
    let s_pct = (s * 100.0).round();
    let v_pct = (v * 100.0).round();
    let a_u8 = f32::from(studio.active_rgba.a);
    let a_pct = (a * 100.0).round();

    let hue_grad = Linear::new(Radians(FRAC_PI_2))
        .add_stop(0.0, Color::from_rgb(1.0, 0.0, 0.0))
        .add_stop(1.0 / 6.0, Color::from_rgb(1.0, 1.0, 0.0))
        .add_stop(2.0 / 6.0, Color::from_rgb(0.0, 1.0, 0.0))
        .add_stop(3.0 / 6.0, Color::from_rgb(0.0, 1.0, 1.0))
        .add_stop(4.0 / 6.0, Color::from_rgb(0.0, 0.0, 1.0))
        .add_stop(5.0 / 6.0, Color::from_rgb(1.0, 0.0, 1.0))
        .add_stop(1.0, Color::from_rgb(1.0, 0.0, 0.0));

    let sat_start = rgba8_to_color(Rgba8::from_hsva(h, 0.0, v.max(0.25), 1.0));
    let sat_end = rgba8_to_color(Rgba8::from_hsva(h, 1.0, v.max(0.25), 1.0));
    let sat_grad = Linear::new(Radians(FRAC_PI_2))
        .add_stop(0.0, sat_start)
        .add_stop(1.0, sat_end);

    let val_end = rgba8_to_color(Rgba8::from_hsva(h, s, 1.0, 1.0));
    let val_grad = Linear::new(Radians(FRAC_PI_2))
        .add_stop(0.0, Color::BLACK)
        .add_stop(1.0, val_end);

    let alpha_start = rgba8_to_color(studio.active_rgba.with_alpha(0));
    let alpha_end = rgba8_to_color(studio.active_rgba.with_alpha(255));
    let alpha_grad = Linear::new(Radians(FRAC_PI_2))
        .add_stop(0.0, alpha_start)
        .add_stop(1.0, alpha_end);

    widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(channel_slider_row(
            fl!("color-studio-channel-hue"),
            fl!(
                "color-studio-degrees-value",
                value = format!("{h_display:.0}")
            ),
            0.0..=360.0,
            h,
            hue_grad,
            secondary_color,
            move |new_h| SettingsMessage::SetEditorHsva(new_h, s, v, a),
            fl!("color-studio-channel-hue-desc"),
        ))
        .push(channel_slider_row(
            fl!("color-studio-channel-saturation"),
            fl!("color-studio-percent-value", value = format!("{s_pct:.0}")),
            0.0..=100.0,
            s_pct,
            sat_grad,
            secondary_color,
            move |new_s| SettingsMessage::SetEditorHsva(h, new_s / 100.0, v, a),
            fl!("color-studio-channel-saturation-desc"),
        ))
        .push(channel_slider_row(
            fl!("color-studio-channel-value"),
            fl!("color-studio-percent-value", value = format!("{v_pct:.0}")),
            0.0..=100.0,
            v_pct,
            val_grad,
            secondary_color,
            move |new_v| SettingsMessage::SetEditorHsva(h, s, new_v / 100.0, a),
            fl!("color-studio-channel-value-desc"),
        ))
        .push(channel_slider_row(
            fl!("color-studio-channel-alpha"),
            fl!(
                "color-studio-alpha-value",
                raw = studio.active_rgba.a,
                percent = format!("{a_pct:.0}")
            ),
            0.0..=255.0,
            a_u8,
            alpha_grad,
            secondary_color,
            move |new_a| SettingsMessage::SetEditorHsva(h, s, v, new_a / 255.0),
            fl!("color-studio-channel-alpha-desc"),
        ))
        .into()
}

#[allow(clippy::too_many_arguments)]
fn channel_slider_row<'a>(
    label: impl Into<String>,
    value_label: String,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    gradient: Linear,
    secondary_color: Rgba8,
    on_change: impl Fn(f32) -> SettingsMessage + 'a,
    a11y_desc: impl Into<String>,
) -> Element<'a, SettingsMessage> {
    let label_text = label.into();
    let header = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(
            widget::text::caption(label_text.clone())
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(value_label)
                .size(11.0)
                .font(font::mono())
                .wrapping(Wrapping::None),
        );

    let grad_strip = widget::container(widget::space())
        .width(Length::Fill)
        .height(Length::Fixed(5.0))
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            cosmic::iced::widget::container::Style {
                background: Some(Background::Gradient(Gradient::Linear(gradient))),
                border: Border {
                    color: Color::from(cosmic.background(theme.transparent).divider)
                        .scale_alpha(0.35),
                    width: 0.5,
                    radius: 2.5.into(),
                },
                snap: true,
                ..Default::default()
            }
        }));

    let slider = widget::slider(range, value, on_change)
        .step(1.0_f32)
        .height(16.0)
        .handle_height(14.0)
        .handle_width(14.0)
        .name(label_text)
        .description(a11y_desc.into());

    widget::column::with_capacity(3)
        .spacing(2)
        .width(Length::Fill)
        .push(header)
        .push(grad_strip)
        .push(slider)
        .into()
}

fn render_threshold_controls<'a>(
    studio: &ColorStudioState,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let mode_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("color-studio-color-mode"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mode_pill_button(
            fl!("color-studio-mode-solid"),
            !studio.threshold_editing,
            fl!("color-studio-mode-solid-desc"),
            SettingsMessage::ToggleThresholdEditor(false),
        ))
        .push(mode_pill_button(
            fl!("color-studio-mode-threshold"),
            studio.threshold_editing,
            fl!("color-studio-mode-threshold-desc"),
            SettingsMessage::ToggleThresholdEditor(true),
        ));

    if !studio.threshold_editing {
        return mode_row.into();
    }

    let interp_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("color-studio-transition"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mode_pill_button(
            fl!("color-studio-transition-step"),
            studio.threshold_mode == ThresholdMode::Step,
            fl!("color-studio-transition-step-desc"),
            SettingsMessage::SetThresholdMode(ThresholdMode::Step),
        ))
        .push(mode_pill_button(
            fl!("color-studio-transition-smooth"),
            studio.threshold_mode == ThresholdMode::SmoothGradient,
            fl!("color-studio-transition-smooth-desc"),
            SettingsMessage::SetThresholdMode(ThresholdMode::SmoothGradient),
        ));

    let mut stops_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill);

    for stop in ThresholdStop::ALL {
        let stop_color = studio.read_threshold_stop(stop);
        let active = studio.threshold_stop == stop;
        let stop_label = stop.label();
        let dot = color_dot(stop_color, 10.0);
        let label = widget::text::caption(stop_label.clone())
            .size(11.0)
            .font(if active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None);

        let btn_body = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(5)
            .push(dot)
            .push(label);

        stops_row = stops_row.push(
            widget::button::custom(
                widget::container(btn_body)
                    .width(Length::Fill)
                    .align_x(Horizontal::Center),
            )
            .name(fl!("color-studio-stop-name", stop = stop_label.clone()))
            .description(fl!("color-studio-stop-desc", stop = stop_label))
            .selected(active)
            .width(Length::FillPortion(1))
            .padding(Padding::from([4, 6]))
            .on_press(SettingsMessage::SelectThresholdStop(stop))
            .class(studio_pill_button_class(active)),
        );
    }

    widget::column::with_capacity(3)
        .spacing(6)
        .width(Length::Fill)
        .push(mode_row)
        .push(interp_row)
        .push(stops_row)
        .into()
}

fn render_curated_swatches<'a>(
    studio: &ColorStudioState,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let mut col = widget::column::with_capacity(5)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("color-studio-curated-swatches"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        );

    for row_chunk in CURATED_SWATCHES.chunks(8) {
        let mut row = widget::row::with_capacity(8).spacing(5).width(Length::Fill);
        for &(swatch_id, rgba) in row_chunk {
            let selected = studio.active_rgba == rgba;
            let name = curated_swatch_display_name(swatch_id);
            row = row.push(swatch_tile(&name, rgba, selected, Length::FillPortion(1)));
        }
        col = col.push(row);
    }

    col.into()
}

fn render_recent_swatches<'a>(
    recent: &[Rgba8],
    active: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let mut col = widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("color-studio-recent-colors"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        );

    if recent.is_empty() {
        return col
            .push(
                widget::text::caption(fl!("color-studio-recent-empty"))
                    .size(10.5)
                    .class(theme::Text::Color(rgba8_to_color(secondary_color))),
            )
            .into();
    }

    let mut row = widget::row::with_capacity(8).spacing(5).width(Length::Fill);
    for (idx, &rgba) in recent.iter().take(8).enumerate() {
        let selected = rgba == active;
        let display_idx = idx + 1;
        let name = fl!(
            "color-studio-recent-swatch-name",
            index = display_idx,
            hex = rgba.to_hex_string()
        );
        row = row.push(swatch_tile(&name, rgba, selected, Length::Fixed(34.0)));
    }
    col = col.push(row);
    col.into()
}

fn swatch_tile<'a>(
    name: &str,
    rgba: Rgba8,
    selected: bool,
    width: Length,
) -> Element<'a, SettingsMessage> {
    let fill = rgba8_to_color(rgba);
    let hex = rgba.to_hex_string();
    let btn = widget::button::custom(
        widget::space()
            .width(Length::Fill)
            .height(Length::Fixed(20.0)),
    )
    .name(name.to_owned())
    .description(fl!(
        "color-studio-swatch-apply-desc",
        name = name,
        hex = hex.clone()
    ))
    .selected(selected)
    .width(width)
    .padding(0)
    .on_press(SettingsMessage::PickSwatch(rgba))
    .class(theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            swatch_button_style(theme, fill, selected, focused, false)
        }),
        disabled: Box::new(move |theme| swatch_button_style(theme, fill, selected, false, false)),
        hovered: Box::new(move |focused, theme| {
            swatch_button_style(theme, fill, selected, focused, true)
        }),
        pressed: Box::new(move |focused, theme| {
            swatch_button_style(theme, fill, selected, focused, true)
        }),
    });

    widget::tooltip(
        btn,
        widget::text::caption(fl!("color-studio-swatch-tooltip", name = name, hex = hex)),
        widget::tooltip::Position::Top,
    )
    .into()
}

fn swatch_button_style(
    theme: &cosmic::Theme,
    fill: Color,
    selected: bool,
    focused: bool,
    hovered: bool,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let mut s = widget::button::Style::new();
    s.background = Some(Background::Color(fill));
    s.border_radius = cosmic.corner_radii.radius_xs.into();
    if focused || selected {
        s.border_width = 2.0;
        s.border_color = Color::from(cosmic.accent.base);
    } else if hovered {
        s.border_width = 1.5;
        s.border_color = Color::from(cosmic.background(theme.transparent).on);
    } else {
        s.border_width = 1.0;
        s.border_color = Color::from(cosmic.background(theme.transparent).divider).scale_alpha(0.6);
    }
    s
}

/// Renders a tiny circular color preview dot (`size_px × size_px`).
pub(crate) fn color_dot<'a, M: 'a>(rgba: Rgba8, size_px: f32) -> Element<'a, M> {
    let c = rgba8_to_color(rgba);
    widget::container(widget::space())
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .class(theme::Container::custom(move |theme| {
            let cosmic = theme.cosmic();
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(c)),
                border: Border {
                    color: Color::from(cosmic.background(theme.transparent).divider)
                        .scale_alpha(0.65),
                    width: 0.75,
                    radius: (size_px * 0.5).into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn mode_pill_button<'a>(
    label: impl Into<String>,
    active: bool,
    desc: impl Into<String>,
    msg: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::text::caption(text.clone())
            .size(10.5)
            .font(if active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None),
    )
    .name(text)
    .description(desc.into())
    .selected(active)
    .padding(Padding::from([3, 8]))
    .on_press(msg)
    .class(studio_pill_button_class(active))
    .into()
}

pub(crate) fn compact_action_button<'a>(
    label: impl Into<String>,
    desc: impl Into<String>,
    msg: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::text::caption(text.clone())
            .size(10.5)
            .font(font::semibold())
            .wrapping(Wrapping::None),
    )
    .name(text)
    .description(desc.into())
    .padding(Padding::from([4, 8]))
    .on_press(msg)
    .class(studio_pill_button_class(false))
    .into()
}

pub(crate) fn studio_pill_button_class(active: bool) -> theme::Button {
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
        disabled: Box::new(move |theme| make_style(false, theme, false, false)),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

#[cfg(test)]
mod tests {
    use pulse_config::PaletteId;

    use super::*;

    #[test]
    fn curated_swatches_contain_at_least_24_accessible_entries() {
        assert!(CURATED_SWATCHES.len() >= 24);
        for &(id, rgba) in CURATED_SWATCHES {
            assert_ne!(id.trim(), "");
            let display = curated_swatch_display_name(id);
            assert_ne!(display.trim(), "");
            assert_ne!(display, id);
            assert!(rgba.a > 0);
        }
    }

    #[test]
    fn hex_input_supports_all_formats_and_reports_inline_errors() {
        let mut studio = ColorStudioState::default();

        // #RGB, #RGBA, #RRGGBB, #RRGGBBAA with and without '#'
        assert_eq!(
            studio.apply_hex_input("  #f80 "),
            Ok(Rgba8::rgb(0xFF, 0x88, 0x00))
        );
        assert!(studio.hex_error.is_none());

        assert_eq!(
            studio.apply_hex_input("f808"),
            Ok(Rgba8::new(0xFF, 0x88, 0x00, 0x88))
        );
        assert_eq!(studio.hex_input, "#FF880088");

        assert_eq!(
            studio.apply_hex_input("#2dd4bf"),
            Ok(Rgba8::rgb(0x2D, 0xD4, 0xBF))
        );
        assert_eq!(
            studio.apply_hex_input("181826B8"),
            Ok(Rgba8::new(0x18, 0x18, 0x26, 0xB8))
        );

        // Invalid formats populate hex_error cleanly.
        assert!(studio.apply_hex_input("#FF 00").is_err());
        assert!(studio.hex_error.is_some());

        studio.set_hex_input_live(String::from("#12"));
        assert!(studio.hex_error.is_some());
        studio.set_hex_input_live(String::from("#112233"));
        assert!(studio.hex_error.is_none());
    }

    #[test]
    fn hsva_preserves_hue_when_saturation_or_value_is_zero() {
        let mut studio = ColorStudioState::default();
        let _ = studio.set_hsva(210.0, 0.0, 0.85, 0.75);
        assert!((studio.hsva.0 - 210.0).abs() < 0.01);
        assert!((studio.hsva.1 - 0.0).abs() < 0.01);

        let _ = studio.set_hsva(210.0, 0.8, 0.0, 1.0);
        assert!((studio.hsva.0 - 210.0).abs() < 0.01);
        assert_eq!(studio.active_rgba, Rgba8::BLACK);

        // Restoring S and V recovers the preserved 210 deg hue cleanly.
        let restored = studio.set_hsva(studio.hsva.0, 0.8, 0.9, 1.0);
        assert!(restored.b > restored.r);
    }

    #[test]
    fn effective_panel_surface_respects_container_style_and_wcag_auto_fix() {
        let panel_ctx = ThemeContext::cosmic_dark();
        let mut cfg = PulseConfig::default();

        cfg.top_bar.container_style = PillContainerStyle::Borderless;
        assert_eq!(effective_panel_surface(panel_ctx, &cfg), panel_ctx.bg_base);

        cfg.top_bar.container_style = PillContainerStyle::Unified;
        cfg.theme.global_override.pill_bg =
            Some(ColorSpec::CustomHex(Rgba8::new(0x30, 0x30, 0x40, 0xC0)));
        let surface = effective_panel_surface(panel_ctx, &cfg);
        assert_eq!(surface.a, 255);
        assert_ne!(surface, panel_ctx.bg_base);

        let low_fg = Rgba8::rgb(0x35, 0x35, 0x45);
        let (_, rating) = wcag_badge(low_fg, surface);
        assert_eq!(rating, ContrastRating::Low);

        let fixed = auto_fix_contrast(low_fg, surface, 4.5);
        let (fixed_ratio, fixed_rating) = wcag_badge(fixed, surface);
        assert!(fixed_ratio >= 4.5);
        assert!(fixed_rating >= ContrastRating::AA);
    }

    #[test]
    fn theme_bundle_round_trips_in_both_ron_and_json_formats() {
        let mut theme = ThemeConfig {
            palette: PaletteId::CatppuccinMocha,
            contrast_guard_enabled: true,
            min_contrast_ratio: 4.5,
            default_graph_fill_alpha: 0.30,
            ..ThemeConfig::default()
        };
        write_target_override_spec(
            &mut theme,
            ColorTarget::Module(ModuleId::Cpu, ColorElement::GraphStroke),
            Some(ColorSpec::CustomHex(Rgba8::new(0x2D, 0xD4, 0xBF, 0xEE))),
        );

        for fmt in [ThemeBundleFormat::Ron, ThemeBundleFormat::CompactJson] {
            let exported =
                export_theme_text("Custom Pulse Theme", &theme, fmt).expect("valid theme export");
            let imported = import_theme_text(&exported).expect("valid theme import");
            assert_eq!(imported, theme);
        }

        assert!(import_theme_text("{not valid json").is_err());
        assert!(
            import_theme_text("(schema_version: 99, name: \"x\", palette: SystemNative)").is_err()
        );
    }

    #[test]
    fn target_cascade_apply_to_all_and_reset_invariants() {
        let mut theme = ThemeConfig {
            palette: PaletteId::Dracula,
            ..ThemeConfig::default()
        };
        let cpu_icon = ColorTarget::Module(ModuleId::Cpu, ColorElement::Icon);
        let gpu_icon = ColorTarget::Module(ModuleId::Gpu, ColorElement::Icon);
        let global_icon = ColorTarget::Global(ColorElement::Icon);

        let cpu_custom = ColorSpec::CustomHex(Rgba8::rgb(0x11, 0x22, 0x33));
        write_target_override_spec(&mut theme, cpu_icon, Some(cpu_custom));
        assert_eq!(resolve_effective_spec(&theme, cpu_icon), cpu_custom);

        // Apply to all sets global override AND clears per-module overrides so none shadow it.
        let global_custom = ColorSpec::CustomHex(Rgba8::rgb(0x94, 0xEB, 0xEB));
        apply_target_color_to_all(&mut theme, ColorElement::Icon, global_custom);
        assert_eq!(
            read_target_override_spec(&theme, global_icon),
            Some(global_custom)
        );
        assert_eq!(read_target_override_spec(&theme, cpu_icon), None);
        assert_eq!(resolve_effective_spec(&theme, cpu_icon), global_custom);
        assert_eq!(resolve_effective_spec(&theme, gpu_icon), global_custom);
        assert!(theme.module_overrides.is_empty());

        // Threshold editor syncs cleanly from ThemeConfig.
        let thr = ColorSpec::Threshold {
            normal: Rgba8::rgb(0x10, 0xB9, 0x81),
            warn: Rgba8::rgb(0xF5, 0x9E, 0x0B),
            critical: Rgba8::rgb(0xEF, 0x44, 0x44),
            mode: ThresholdMode::SmoothGradient,
        };
        write_target_override_spec(&mut theme, cpu_icon, Some(thr));
        let mut studio = ColorStudioState {
            target: cpu_icon,
            threshold_stop: ThresholdStop::Warn,
            ..ColorStudioState::default()
        };
        studio.sync_from_config(ThemeContext::cosmic_dark(), &theme);
        assert!(studio.threshold_editing);
        assert_eq!(studio.threshold_mode, ThresholdMode::SmoothGradient);
        assert_eq!(studio.active_rgba, Rgba8::rgb(0xF5, 0x9E, 0x0B));

        // Modifying Warn stop updates build_color_spec().
        let _ = studio.apply_hex_input("#FFAA00");
        assert_eq!(
            studio.build_color_spec(),
            ColorSpec::Threshold {
                normal: Rgba8::rgb(0x10, 0xB9, 0x81),
                warn: Rgba8::rgb(0xFF, 0xAA, 0x00),
                critical: Rgba8::rgb(0xEF, 0x44, 0x44),
                mode: ThresholdMode::SmoothGradient,
            }
        );

        // Reset module & reset all clean up overrides completely.
        reset_module_colors(&mut theme, Some(ModuleId::Cpu));
        assert!(!theme.module_overrides.contains_key(&ModuleId::Cpu));
        reset_all_colors_to_palette(&mut theme);
        assert!(theme.global_override.is_empty());
        assert!(theme.module_overrides.is_empty());
        assert_eq!(theme.palette, PaletteId::Dracula);
    }

    #[test]
    fn graph_fill_alpha_helpers_clamp_and_resolve_preview_alpha() {
        let mut theme = ThemeConfig::default();
        write_graph_fill_alpha(&mut theme, Some(ModuleId::Memory), 0.45);
        assert!((read_graph_fill_alpha(&theme, Some(ModuleId::Memory)) - 0.45).abs() < 0.001);

        let rgba = resolve_target_rgba(
            ThemeContext::cosmic_dark(),
            &theme,
            ColorTarget::Module(ModuleId::Memory, ColorElement::GraphFill),
        );
        assert!((f32::from(rgba.a) / 255.0 - 0.45).abs() < 0.01);

        apply_graph_fill_alpha_to_all(&mut theme, 1.5);
        assert!((read_graph_fill_alpha(&theme, Some(ModuleId::Memory)) - 1.0).abs() < 0.001);
        assert!(theme.module_overrides.is_empty());
    }
}

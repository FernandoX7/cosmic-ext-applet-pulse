// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! 13 curated color palettes, 3-tier per-module/per-element color overrides,
//! and deterministic validated RON & compact JSON shareable theme bundles.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::color::{
    ColorSpec, ContrastRating, PresetSwatch, Rgba8, ThemeContext, ThresholdMode, WCAG_AA,
};
use crate::json_codec::{JsonValue, parse_json};

/// Current schema version for shareable [`ThemeBundle`] exports.
pub const THEME_BUNDLE_SCHEMA_VERSION: u32 = 1;

/// Maximum input byte size accepted by [`import_theme_bundle`] (64 KiB).
pub const MAX_THEME_BUNDLE_BYTES: usize = 65_536;

/// Default sparkline/area fill opacity `[0.0, 1.0]`.
pub const DEFAULT_GRAPH_FILL_ALPHA: f32 = 0.22;

/// Minimum allowed WCAG contrast ratio in theme settings.
pub const MIN_CONFIG_CONTRAST_RATIO: f32 = 1.0;

/// Maximum allowed WCAG contrast ratio in theme settings.
pub const MAX_CONFIG_CONTRAST_RATIO: f32 = 21.0;

/// Curated global color palette identifier (13 built-in palettes).
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum PaletteId {
    /// Adapts dynamically to the active COSMIC desktop accent, background, and dark/light mode.
    #[default]
    SystemNative,
    /// Cool teal & warm amber high-clarity telemetry palette.
    TealAmber,
    /// Catppuccin Mocha dark pastel palette.
    CatppuccinMocha,
    /// Catppuccin Latte light pastel palette.
    CatppuccinLatte,
    /// Nord arctic frost palette.
    NordFrost,
    /// Tokyo Night dark blue-violet palette.
    TokyoNight,
    /// Dracula vibrant dark palette.
    Dracula,
    /// Gruvbox warm retro palette.
    Gruvbox,
    /// Rosé Pine muted botanical dark palette.
    RosePine,
    /// Adaptive Solarized Dark / Light palette.
    Solarized,
    /// Cool-to-hot scientific thermal spectrum palette.
    ThermalHeatmap,
    /// Adaptive pure grayscale monochrome palette.
    Monochrome,
    /// High-energy cyberpunk neon palette.
    CyberpunkNeon,
}

impl PaletteId {
    /// All 13 curated palettes in deterministic UI presentation order.
    pub const ALL: [Self; 13] = [
        Self::SystemNative,
        Self::TealAmber,
        Self::CatppuccinMocha,
        Self::CatppuccinLatte,
        Self::NordFrost,
        Self::TokyoNight,
        Self::Dracula,
        Self::Gruvbox,
        Self::RosePine,
        Self::Solarized,
        Self::ThermalHeatmap,
        Self::Monochrome,
        Self::CyberpunkNeon,
    ];

    /// Human-readable display name shown in the Pulse settings UI.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SystemNative => "System Native (Live Accent)",
            Self::TealAmber => "Teal & Amber",
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::CatppuccinLatte => "Catppuccin Latte",
            Self::NordFrost => "Nord Frost",
            Self::TokyoNight => "Tokyo Night",
            Self::Dracula => "Dracula",
            Self::Gruvbox => "Gruvbox",
            Self::RosePine => "Rosé Pine",
            Self::Solarized => "Solarized",
            Self::ThermalHeatmap => "Thermal Heatmap",
            Self::Monochrome => "Monochrome",
            Self::CyberpunkNeon => "Cyberpunk Neon",
        }
    }

    /// Canonical lowercase slug for JSON theme bundles and CLI tooling.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::SystemNative => "system_native",
            Self::TealAmber => "teal_amber",
            Self::CatppuccinMocha => "catppuccin_mocha",
            Self::CatppuccinLatte => "catppuccin_latte",
            Self::NordFrost => "nord_frost",
            Self::TokyoNight => "tokyo_night",
            Self::Dracula => "dracula",
            Self::Gruvbox => "gruvbox",
            Self::RosePine => "rose_pine",
            Self::Solarized => "solarized",
            Self::ThermalHeatmap => "thermal_heatmap",
            Self::Monochrome => "monochrome",
            Self::CyberpunkNeon => "cyberpunk_neon",
        }
    }

    /// Parses a [`PaletteId`] from its canonical lowercase slug.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "system_native" => Some(Self::SystemNative),
            "teal_amber" => Some(Self::TealAmber),
            "catppuccin_mocha" => Some(Self::CatppuccinMocha),
            "catppuccin_latte" => Some(Self::CatppuccinLatte),
            "nord_frost" => Some(Self::NordFrost),
            "tokyo_night" => Some(Self::TokyoNight),
            "dracula" => Some(Self::Dracula),
            "gruvbox" => Some(Self::Gruvbox),
            "rose_pine" => Some(Self::RosePine),
            "solarized" => Some(Self::Solarized),
            "thermal_heatmap" => Some(Self::ThermalHeatmap),
            "monochrome" => Some(Self::Monochrome),
            "cyberpunk_neon" => Some(Self::CyberpunkNeon),
            _ => None,
        }
    }

    /// Resolves this palette against the active COSMIC [`ThemeContext`].
    pub fn resolve(self, theme: ThemeContext) -> PaletteDefinition {
        match self {
            Self::SystemNative => palette_system_native(theme),
            Self::TealAmber => PALETTE_TEAL_AMBER,
            Self::CatppuccinMocha => PALETTE_CATPPUCCIN_MOCHA,
            Self::CatppuccinLatte => PALETTE_CATPPUCCIN_LATTE,
            Self::NordFrost => PALETTE_NORD_FROST,
            Self::TokyoNight => PALETTE_TOKYO_NIGHT,
            Self::Dracula => PALETTE_DRACULA,
            Self::Gruvbox => PALETTE_GRUVBOX,
            Self::RosePine => PALETTE_ROSE_PINE,
            Self::Solarized => palette_solarized(theme.is_dark),
            Self::ThermalHeatmap => PALETTE_THERMAL_HEATMAP,
            Self::Monochrome => palette_monochrome(theme.is_dark),
            Self::CyberpunkNeon => PALETTE_CYBERPUNK_NEON,
        }
    }
}

/// Concrete resolved RGBA swatches for a palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteDefinition {
    /// CPU telemetry primary color.
    pub cpu: Rgba8,
    /// GPU telemetry primary color.
    pub gpu: Rgba8,
    /// Memory / ZRAM primary color.
    pub memory: Rgba8,
    /// Thermal / temperature sensor color.
    pub thermal: Rgba8,
    /// Fan RPM sensor color.
    pub fan: Rgba8,
    /// Storage / Disk I/O color.
    pub storage: Rgba8,
    /// Network download (RX) color.
    pub network_down: Rgba8,
    /// Network upload (TX) color.
    pub network_up: Rgba8,
    /// Power / battery color.
    pub battery: Rgba8,
    /// Primary accent color.
    pub accent: Rgba8,
    /// Primary foreground text color.
    pub primary_text: Rgba8,
    /// Muted secondary / label foreground text color.
    pub secondary_text: Rgba8,
    /// Pill container surface background.
    pub surface: Rgba8,
    /// Pill container border stroke.
    pub border: Rgba8,
    /// Nominal / healthy status color.
    pub ok: Rgba8,
    /// Warning status color.
    pub warn: Rgba8,
    /// Critical status color.
    pub critical: Rgba8,
}

impl PaletteDefinition {
    /// Looks up a semantic [`PresetSwatch`] from this palette.
    pub const fn swatch(&self, swatch: PresetSwatch) -> Rgba8 {
        match swatch {
            PresetSwatch::Cpu => self.cpu,
            PresetSwatch::Gpu => self.gpu,
            PresetSwatch::Memory => self.memory,
            PresetSwatch::Thermal => self.thermal,
            PresetSwatch::Fan => self.fan,
            PresetSwatch::Storage => self.storage,
            PresetSwatch::NetworkDown => self.network_down,
            PresetSwatch::NetworkUp => self.network_up,
            PresetSwatch::Battery => self.battery,
            PresetSwatch::Accent => self.accent,
            PresetSwatch::PrimaryText => self.primary_text,
            PresetSwatch::SecondaryText => self.secondary_text,
            PresetSwatch::Surface => self.surface,
            PresetSwatch::Border => self.border,
            PresetSwatch::Ok => self.ok,
            PresetSwatch::Warn => self.warn,
            PresetSwatch::Critical => self.critical,
        }
    }

    /// Returns the default primary telemetry color for `module`.
    pub const fn module_primary(&self, module: ModuleId) -> Rgba8 {
        self.swatch(module.primary_swatch())
    }
}

/// Telemetry UI module identifier for per-module color overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ModuleId {
    /// CPU pill & tab.
    Cpu,
    /// GPU pill & tab.
    Gpu,
    /// Memory / ZRAM pill & tab.
    Memory,
    /// Temperature sensors & thermal views.
    Thermal,
    /// Fan RPM & custom hwmon pill.
    Fan,
    /// Storage / Disk I/O pill & tab.
    Storage,
    /// Network I/O & Wi-Fi pill & tab.
    Network,
    /// Battery & Power pill & tab.
    Battery,
}

impl ModuleId {
    /// All 8 telemetry modules in deterministic order.
    pub const ALL: [Self; 8] = [
        Self::Cpu,
        Self::Gpu,
        Self::Memory,
        Self::Thermal,
        Self::Fan,
        Self::Storage,
        Self::Network,
        Self::Battery,
    ];

    /// Default [`PresetSwatch`] associated with this module.
    pub const fn primary_swatch(self) -> PresetSwatch {
        match self {
            Self::Cpu => PresetSwatch::Cpu,
            Self::Gpu => PresetSwatch::Gpu,
            Self::Memory => PresetSwatch::Memory,
            Self::Thermal => PresetSwatch::Thermal,
            Self::Fan => PresetSwatch::Fan,
            Self::Storage => PresetSwatch::Storage,
            Self::Network => PresetSwatch::NetworkDown,
            Self::Battery => PresetSwatch::Battery,
        }
    }

    /// Canonical lowercase slug for JSON theme bundles.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
            Self::Thermal => "thermal",
            Self::Fan => "fan",
            Self::Storage => "storage",
            Self::Network => "network",
            Self::Battery => "battery",
        }
    }

    /// Parses a [`ModuleId`] from its canonical lowercase slug.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "cpu" => Some(Self::Cpu),
            "gpu" => Some(Self::Gpu),
            "memory" => Some(Self::Memory),
            "thermal" => Some(Self::Thermal),
            "fan" => Some(Self::Fan),
            "storage" => Some(Self::Storage),
            "network" => Some(Self::Network),
            "battery" => Some(Self::Battery),
            _ => None,
        }
    }
}

/// Optional per-element color overrides applicable globally or per telemetry module.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleColorOverride {
    /// Override for module symbolic icon tint.
    pub icon: Option<ColorSpec>,
    /// Override for primary numeric readout text.
    pub primary_text: Option<ColorSpec>,
    /// Override for secondary/unit/caption text.
    pub secondary_text: Option<ColorSpec>,
    /// Override for sparkline, ring, or bar stroke color.
    pub graph_stroke: Option<ColorSpec>,
    /// Override for sparkline area fill alpha in `[0.0, 1.0]`.
    pub graph_fill_alpha: Option<f32>,
    /// Override for pill container background fill.
    pub pill_bg: Option<ColorSpec>,
    /// Override for pill container border stroke.
    pub pill_border: Option<ColorSpec>,
    /// Override for warning threshold color.
    pub warn: Option<ColorSpec>,
    /// Override for critical threshold color.
    pub critical: Option<ColorSpec>,
}

impl ModuleColorOverride {
    /// Returns `true` when no fields are overridden.
    pub const fn is_empty(&self) -> bool {
        self.icon.is_none()
            && self.primary_text.is_none()
            && self.secondary_text.is_none()
            && self.graph_stroke.is_none()
            && self.graph_fill_alpha.is_none()
            && self.pill_bg.is_none()
            && self.pill_border.is_none()
            && self.warn.is_none()
            && self.critical.is_none()
    }

    /// Layers `self` on top of `base` (any `Some` field in `self` wins over `base`).
    #[must_use]
    pub fn merge_over(&self, base: &Self) -> Self {
        Self {
            icon: self.icon.or(base.icon),
            primary_text: self.primary_text.or(base.primary_text),
            secondary_text: self.secondary_text.or(base.secondary_text),
            graph_stroke: self.graph_stroke.or(base.graph_stroke),
            graph_fill_alpha: self.graph_fill_alpha.or(base.graph_fill_alpha),
            pill_bg: self.pill_bg.or(base.pill_bg),
            pill_border: self.pill_border.or(base.pill_border),
            warn: self.warn.or(base.warn),
            critical: self.critical.or(base.critical),
        }
    }

    /// Returns clamped effective `graph_fill_alpha` in `[0.0, 1.0]`, falling back to `default`.
    pub fn effective_graph_fill_alpha(&self, default: f32) -> f32 {
        match self.graph_fill_alpha {
            Some(a) if a.is_finite() => a.clamp(0.0, 1.0),
            _ => {
                if default.is_finite() {
                    default.clamp(0.0, 1.0)
                } else {
                    DEFAULT_GRAPH_FILL_ALPHA
                }
            }
        }
    }
}

/// Concrete RGBA colors resolved for a single module after applying the 3-tier cascade
/// and optional WCAG 2.1 contrast guard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedModuleColors {
    /// Resolved icon color.
    pub icon: Rgba8,
    /// Resolved primary readout text color.
    pub primary_text: Rgba8,
    /// Resolved secondary / caption text color.
    pub secondary_text: Rgba8,
    /// Resolved sparkline/ring/bar stroke color.
    pub graph_stroke: Rgba8,
    /// Clamped area fill opacity in `[0.0, 1.0]`.
    pub graph_fill_alpha: f32,
    /// Resolved pill container background color.
    pub pill_bg: Rgba8,
    /// Resolved pill container border color.
    pub pill_border: Rgba8,
    /// Resolved warning color.
    pub warn: Rgba8,
    /// Resolved critical color.
    pub critical: Rgba8,
    /// Measured WCAG 2.1 contrast ratio of `primary_text` over the effective pill surface.
    pub primary_contrast_ratio: f64,
    /// WCAG 2.1 contrast rating tier for `primary_text`.
    pub primary_contrast_rating: ContrastRating,
}

/// Persisted theme settings inside [`crate::config::PulseConfig`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    /// Active curated global palette.
    pub palette: PaletteId,
    /// Whether automatic WCAG 2.1 lightness nudging is enabled for legible panel readouts.
    pub contrast_guard_enabled: bool,
    /// Target minimum WCAG 2.1 contrast ratio for primary text (default `4.5`, WCAG AA).
    pub min_contrast_ratio: f32,
    /// Default fill opacity for area sparklines `[0.0, 1.0]`.
    pub default_graph_fill_alpha: f32,
    /// Tier-2 global element overrides applied across all modules.
    pub global_override: ModuleColorOverride,
    /// Tier-3 per-module overrides keyed deterministically by [`ModuleId`].
    pub module_overrides: BTreeMap<ModuleId, ModuleColorOverride>,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            palette: PaletteId::SystemNative,
            contrast_guard_enabled: true,
            #[allow(clippy::cast_possible_truncation)]
            min_contrast_ratio: WCAG_AA as f32,
            default_graph_fill_alpha: DEFAULT_GRAPH_FILL_ALPHA,
            global_override: ModuleColorOverride::default(),
            module_overrides: BTreeMap::new(),
        }
    }
}

impl ThemeConfig {
    /// Returns `min_contrast_ratio` clamped to `[1.0, 21.0]`, falling back to WCAG AA (`4.5`).
    pub fn effective_min_contrast_ratio(&self) -> f32 {
        if self.min_contrast_ratio.is_finite() {
            self.min_contrast_ratio
                .clamp(MIN_CONFIG_CONTRAST_RATIO, MAX_CONFIG_CONTRAST_RATIO)
        } else {
            #[allow(clippy::cast_possible_truncation)]
            {
                WCAG_AA as f32
            }
        }
    }

    /// Returns `default_graph_fill_alpha` clamped to `[0.0, 1.0]`.
    pub fn effective_default_graph_fill_alpha(&self) -> f32 {
        if self.default_graph_fill_alpha.is_finite() {
            self.default_graph_fill_alpha.clamp(0.0, 1.0)
        } else {
            DEFAULT_GRAPH_FILL_ALPHA
        }
    }
}

// ============================================================================
// Shareable Theme Bundles (RON & Compact JSON)
// ============================================================================

/// Wire format for shareable [`ThemeBundle`] import/export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeBundleFormat {
    /// Deterministic canonical RON text.
    Ron,
    /// Deterministic single-line compact RFC 8259 JSON.
    CompactJson,
}

/// Validation or codec error returned by [`export_theme_bundle`] / [`import_theme_bundle`].
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeBundleError {
    /// Input exceeded [`MAX_THEME_BUNDLE_BYTES`].
    InputTooLarge {
        /// Actual byte count.
        bytes: usize,
        /// Maximum permitted byte count.
        max: usize,
    },
    /// Bundle schema version is unsupported (`0` or newer than [`THEME_BUNDLE_SCHEMA_VERSION`]).
    UnsupportedSchemaVersion(u32),
    /// Theme bundle name failed validation.
    InvalidName(&'static str),
    /// Optional author field failed validation.
    InvalidAuthor(&'static str),
    /// Contrast ratio outside `[1.0, 21.0]` or non-finite.
    InvalidContrastRatio(f32),
    /// Opacity/alpha field outside `[0.0, 1.0]` or non-finite.
    InvalidAlpha {
        /// Field name that failed validation.
        field: String,
        /// Offending value.
        value: f32,
    },
    /// RON serialization failed.
    RonEncode(String),
    /// RON deserialization failed.
    RonDecode(String),
    /// Compact JSON serialization failed.
    JsonEncode(String),
    /// Compact JSON deserialization or schema mapping failed.
    JsonDecode(String),
}

impl fmt::Display for ThemeBundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge { bytes, max } => {
                write!(
                    f,
                    "theme bundle size {bytes} bytes exceeds maximum {max} bytes"
                )
            }
            Self::UnsupportedSchemaVersion(v) => write!(
                f,
                "unsupported theme bundle schema_version {v} (supported: {THEME_BUNDLE_SCHEMA_VERSION})"
            ),
            Self::InvalidName(reason) => write!(f, "invalid theme bundle name: {reason}"),
            Self::InvalidAuthor(reason) => write!(f, "invalid theme bundle author: {reason}"),
            Self::InvalidContrastRatio(v) => write!(
                f,
                "invalid min_contrast_ratio {v}; expected finite value in [1.0, 21.0]"
            ),
            Self::InvalidAlpha { field, value } => write!(
                f,
                "invalid alpha for '{field}': {value}; expected finite value in [0.0, 1.0]"
            ),
            Self::RonEncode(msg) => write!(f, "failed to encode RON theme bundle: {msg}"),
            Self::RonDecode(msg) => write!(f, "failed to decode RON theme bundle: {msg}"),
            Self::JsonEncode(msg) => write!(f, "failed to encode JSON theme bundle: {msg}"),
            Self::JsonDecode(msg) => write!(f, "failed to decode JSON theme bundle: {msg}"),
        }
    }
}

impl std::error::Error for ThemeBundleError {}

/// Self-contained, versioned, shareable Pulse theme bundle exportable to RON or compact JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeBundle {
    /// Bundle schema version (`1`).
    pub schema_version: u32,
    /// Human-readable theme name (1..=64 printable characters).
    pub name: String,
    /// Optional theme author attribution (<= 64 printable characters).
    pub author: Option<String>,
    /// Base curated palette identifier.
    pub palette: PaletteId,
    /// Whether WCAG 2.1 contrast auto-adjustment is enabled.
    pub contrast_guard_enabled: bool,
    /// Minimum WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
    pub min_contrast_ratio: f32,
    /// Default sparkline area fill alpha in `[0.0, 1.0]`.
    pub default_graph_fill_alpha: f32,
    /// Tier-2 global overrides.
    pub global_override: ModuleColorOverride,
    /// Tier-3 per-module overrides.
    pub module_overrides: BTreeMap<ModuleId, ModuleColorOverride>,
}

impl Default for ThemeBundle {
    fn default() -> Self {
        Self::from_theme_config(String::new(), None, &ThemeConfig::default())
    }
}

impl ThemeBundle {
    /// Builds a [`ThemeBundle`] from an active [`ThemeConfig`].
    pub fn from_theme_config(
        name: impl Into<String>,
        author: Option<String>,
        cfg: &ThemeConfig,
    ) -> Self {
        Self {
            schema_version: THEME_BUNDLE_SCHEMA_VERSION,
            name: name.into(),
            author,
            palette: cfg.palette,
            contrast_guard_enabled: cfg.contrast_guard_enabled,
            min_contrast_ratio: cfg.effective_min_contrast_ratio(),
            default_graph_fill_alpha: cfg.effective_default_graph_fill_alpha(),
            global_override: cfg.global_override.clone(),
            module_overrides: cfg.module_overrides.clone(),
        }
    }

    /// Converts this validated bundle into a [`ThemeConfig`] ready to apply to [`crate::PulseConfig`].
    pub fn to_theme_config(&self) -> ThemeConfig {
        ThemeConfig {
            palette: self.palette,
            contrast_guard_enabled: self.contrast_guard_enabled,
            min_contrast_ratio: self.min_contrast_ratio,
            default_graph_fill_alpha: self.default_graph_fill_alpha,
            global_override: self.global_override.clone(),
            module_overrides: self.module_overrides.clone(),
        }
    }

    /// Validates all schema version, metadata, and numeric range invariants.
    pub fn validate(&self) -> Result<(), ThemeBundleError> {
        if self.schema_version != THEME_BUNDLE_SCHEMA_VERSION {
            return Err(ThemeBundleError::UnsupportedSchemaVersion(
                self.schema_version,
            ));
        }

        let trimmed_name = self.name.trim();
        if trimmed_name.is_empty() {
            return Err(ThemeBundleError::InvalidName("name must not be empty"));
        }
        if self.name.chars().count() > 64 {
            return Err(ThemeBundleError::InvalidName(
                "name must be at most 64 characters",
            ));
        }
        if self.name.chars().any(char::is_control) {
            return Err(ThemeBundleError::InvalidName(
                "name must not contain control characters",
            ));
        }

        if let Some(ref author) = self.author {
            if author.trim().is_empty() {
                return Err(ThemeBundleError::InvalidAuthor(
                    "author must not be blank; omit or use None instead",
                ));
            }
            if author.chars().count() > 64 {
                return Err(ThemeBundleError::InvalidAuthor(
                    "author must be at most 64 characters",
                ));
            }
            if author.chars().any(char::is_control) {
                return Err(ThemeBundleError::InvalidAuthor(
                    "author must not contain control characters",
                ));
            }
        }

        if !self.min_contrast_ratio.is_finite()
            || !(MIN_CONFIG_CONTRAST_RATIO..=MAX_CONFIG_CONTRAST_RATIO)
                .contains(&self.min_contrast_ratio)
        {
            return Err(ThemeBundleError::InvalidContrastRatio(
                self.min_contrast_ratio,
            ));
        }

        if !self.default_graph_fill_alpha.is_finite()
            || !(0.0..=1.0).contains(&self.default_graph_fill_alpha)
        {
            return Err(ThemeBundleError::InvalidAlpha {
                field: String::from("default_graph_fill_alpha"),
                value: self.default_graph_fill_alpha,
            });
        }

        validate_override("global_override", &self.global_override)?;
        for (module, ov) in &self.module_overrides {
            validate_override(module.slug(), ov)?;
        }

        Ok(())
    }
}

fn validate_override(scope: &str, ov: &ModuleColorOverride) -> Result<(), ThemeBundleError> {
    if let Some(alpha) = ov.graph_fill_alpha
        && (!alpha.is_finite() || !(0.0..=1.0).contains(&alpha))
    {
        return Err(ThemeBundleError::InvalidAlpha {
            field: format!("{scope}.graph_fill_alpha"),
            value: alpha,
        });
    }
    Ok(())
}

/// Validates and deterministically exports `bundle` into RON or compact JSON format.
pub fn export_theme_bundle(
    bundle: &ThemeBundle,
    format: ThemeBundleFormat,
) -> Result<String, ThemeBundleError> {
    bundle.validate()?;
    match format {
        ThemeBundleFormat::Ron => {
            let pretty = ron::ser::PrettyConfig::new()
                .depth_limit(16)
                .new_line("\n")
                .indentor("  ")
                .struct_names(false);
            ron::ser::to_string_pretty(bundle, pretty)
                .map_err(|e| ThemeBundleError::RonEncode(e.to_string()))
        }
        ThemeBundleFormat::CompactJson => {
            let json = bundle_to_json(bundle);
            json.to_compact_string()
                .map_err(|e| ThemeBundleError::JsonEncode(e.to_string()))
        }
    }
}

/// Parses and validates a shareable [`ThemeBundle`] from explicit `format` (RON or compact JSON).
pub fn import_theme_bundle(
    input: &str,
    format: ThemeBundleFormat,
) -> Result<ThemeBundle, ThemeBundleError> {
    if input.len() > MAX_THEME_BUNDLE_BYTES {
        return Err(ThemeBundleError::InputTooLarge {
            bytes: input.len(),
            max: MAX_THEME_BUNDLE_BYTES,
        });
    }

    let bundle = match format {
        ThemeBundleFormat::Ron => ron::from_str::<ThemeBundle>(input)
            .map_err(|e| ThemeBundleError::RonDecode(e.to_string()))?,
        ThemeBundleFormat::CompactJson => {
            let value =
                parse_json(input).map_err(|e| ThemeBundleError::JsonDecode(e.to_string()))?;
            json_to_bundle(&value)?
        }
    };

    bundle.validate()?;
    Ok(bundle)
}

/// Auto-detects compact JSON (`{...}`) vs RON and imports + validates a [`ThemeBundle`].
pub fn import_theme_bundle_auto(input: &str) -> Result<ThemeBundle, ThemeBundleError> {
    let trimmed = input.trim_start();
    let format = if trimmed.starts_with('{') {
        ThemeBundleFormat::CompactJson
    } else {
        ThemeBundleFormat::Ron
    };
    import_theme_bundle(input, format)
}

// ============================================================================
// Deterministic Compact JSON Codec for ThemeBundle
// ============================================================================

fn f32_to_clean_f64(value: f32) -> f64 {
    value
        .to_string()
        .parse::<f64>()
        .unwrap_or_else(|_| f64::from(value))
}

fn color_spec_to_json(spec: &ColorSpec) -> JsonValue {
    let mut obj = BTreeMap::new();
    match *spec {
        ColorSpec::SystemAccent => {
            obj.insert(
                String::from("type"),
                JsonValue::String(String::from("system_accent")),
            );
        }
        ColorSpec::SystemText => {
            obj.insert(
                String::from("type"),
                JsonValue::String(String::from("system_text")),
            );
        }
        ColorSpec::Preset(swatch) => {
            obj.insert(
                String::from("type"),
                JsonValue::String(String::from("preset")),
            );
            obj.insert(
                String::from("swatch"),
                JsonValue::String(String::from(swatch.slug())),
            );
        }
        ColorSpec::CustomHex(rgba) => {
            obj.insert(
                String::from("type"),
                JsonValue::String(String::from("custom_hex")),
            );
            obj.insert(String::from("hex"), JsonValue::String(rgba.to_hex_string()));
        }
        ColorSpec::Threshold {
            normal,
            warn,
            critical,
            mode,
        } => {
            obj.insert(
                String::from("type"),
                JsonValue::String(String::from("threshold")),
            );
            obj.insert(
                String::from("normal"),
                JsonValue::String(normal.to_hex_string()),
            );
            obj.insert(
                String::from("warn"),
                JsonValue::String(warn.to_hex_string()),
            );
            obj.insert(
                String::from("critical"),
                JsonValue::String(critical.to_hex_string()),
            );
            obj.insert(
                String::from("mode"),
                JsonValue::String(String::from(mode.slug())),
            );
        }
    }
    JsonValue::Object(obj)
}

fn override_to_json(ov: &ModuleColorOverride) -> JsonValue {
    let mut obj = BTreeMap::new();
    if let Some(ref spec) = ov.icon {
        obj.insert(String::from("icon"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.primary_text {
        obj.insert(String::from("primary_text"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.secondary_text {
        obj.insert(String::from("secondary_text"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.graph_stroke {
        obj.insert(String::from("graph_stroke"), color_spec_to_json(spec));
    }
    if let Some(alpha) = ov.graph_fill_alpha {
        obj.insert(
            String::from("graph_fill_alpha"),
            JsonValue::Number(f32_to_clean_f64(alpha)),
        );
    }
    if let Some(ref spec) = ov.pill_bg {
        obj.insert(String::from("pill_bg"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.pill_border {
        obj.insert(String::from("pill_border"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.warn {
        obj.insert(String::from("warn"), color_spec_to_json(spec));
    }
    if let Some(ref spec) = ov.critical {
        obj.insert(String::from("critical"), color_spec_to_json(spec));
    }
    JsonValue::Object(obj)
}

fn bundle_to_json(bundle: &ThemeBundle) -> JsonValue {
    let mut root = BTreeMap::new();
    root.insert(
        String::from("schema_version"),
        JsonValue::Number(f64::from(bundle.schema_version)),
    );
    root.insert(String::from("name"), JsonValue::String(bundle.name.clone()));
    if let Some(ref author) = bundle.author {
        root.insert(String::from("author"), JsonValue::String(author.clone()));
    }
    root.insert(
        String::from("palette"),
        JsonValue::String(String::from(bundle.palette.slug())),
    );
    root.insert(
        String::from("contrast_guard_enabled"),
        JsonValue::Bool(bundle.contrast_guard_enabled),
    );
    root.insert(
        String::from("min_contrast_ratio"),
        JsonValue::Number(f32_to_clean_f64(bundle.min_contrast_ratio)),
    );
    root.insert(
        String::from("default_graph_fill_alpha"),
        JsonValue::Number(f32_to_clean_f64(bundle.default_graph_fill_alpha)),
    );
    if !bundle.global_override.is_empty() {
        root.insert(
            String::from("global_override"),
            override_to_json(&bundle.global_override),
        );
    }
    if !bundle.module_overrides.is_empty() {
        let mut mods = BTreeMap::new();
        for (module, ov) in &bundle.module_overrides {
            mods.insert(String::from(module.slug()), override_to_json(ov));
        }
        root.insert(String::from("module_overrides"), JsonValue::Object(mods));
    }
    JsonValue::Object(root)
}

fn json_err(msg: impl Into<String>) -> ThemeBundleError {
    ThemeBundleError::JsonDecode(msg.into())
}

fn expect_obj<'a>(
    val: &'a JsonValue,
    field: &str,
) -> Result<&'a BTreeMap<String, JsonValue>, ThemeBundleError> {
    match val {
        JsonValue::Object(map) => Ok(map),
        _ => Err(json_err(format!("expected JSON object for '{field}'"))),
    }
}

fn expect_str<'a>(val: &'a JsonValue, field: &str) -> Result<&'a str, ThemeBundleError> {
    match val {
        JsonValue::String(s) => Ok(s.as_str()),
        _ => Err(json_err(format!("expected JSON string for '{field}'"))),
    }
}

fn expect_f32(val: &JsonValue, field: &str) -> Result<f32, ThemeBundleError> {
    match val {
        JsonValue::Number(n) if n.is_finite() => {
            #[allow(clippy::cast_possible_truncation)]
            let f = *n as f32;
            if f.is_finite() {
                Ok(f)
            } else {
                Err(json_err(format!("out-of-range float for '{field}'")))
            }
        }
        _ => Err(json_err(format!("expected JSON number for '{field}'"))),
    }
}

fn expect_u32(val: &JsonValue, field: &str) -> Result<u32, ThemeBundleError> {
    match val {
        JsonValue::Number(n)
            if n.is_finite() && n.fract() == 0.0 && *n >= 0.0 && *n <= f64::from(u32::MAX) =>
        {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            Ok(*n as u32)
        }
        _ => Err(json_err(format!(
            "expected non-negative integer for '{field}'"
        ))),
    }
}

fn expect_bool(val: &JsonValue, field: &str) -> Result<bool, ThemeBundleError> {
    match val {
        JsonValue::Bool(b) => Ok(*b),
        _ => Err(json_err(format!("expected JSON boolean for '{field}'"))),
    }
}

fn json_to_color_spec(val: &JsonValue, field: &str) -> Result<ColorSpec, ThemeBundleError> {
    // Also allow compact hex string shorthand inside JSON overrides for ergonomic editing.
    if let JsonValue::String(hex) = val {
        let rgba = Rgba8::from_hex(hex)
            .map_err(|e| json_err(format!("invalid hex color at '{field}': {e}")))?;
        return Ok(ColorSpec::CustomHex(rgba));
    }

    let obj = expect_obj(val, field)?;
    let kind = obj
        .get("type")
        .ok_or_else(|| json_err(format!("missing 'type' in color spec '{field}'")))?;
    match expect_str(kind, "type")? {
        "system_accent" => Ok(ColorSpec::SystemAccent),
        "system_text" => Ok(ColorSpec::SystemText),
        "preset" => {
            let swatch_val = obj
                .get("swatch")
                .ok_or_else(|| json_err(format!("missing 'swatch' in preset spec '{field}'")))?;
            let slug = expect_str(swatch_val, "swatch")?;
            let swatch = PresetSwatch::from_slug(slug)
                .ok_or_else(|| json_err(format!("unknown preset swatch '{slug}' in '{field}'")))?;
            Ok(ColorSpec::Preset(swatch))
        }
        "custom_hex" => {
            let hex_val = obj
                .get("hex")
                .ok_or_else(|| json_err(format!("missing 'hex' in custom_hex spec '{field}'")))?;
            let hex_str = expect_str(hex_val, "hex")?;
            let rgba = Rgba8::from_hex(hex_str)
                .map_err(|e| json_err(format!("invalid hex in '{field}': {e}")))?;
            Ok(ColorSpec::CustomHex(rgba))
        }
        "threshold" => {
            let parse_hex_field = |key: &str| -> Result<Rgba8, ThemeBundleError> {
                let v = obj.get(key).ok_or_else(|| {
                    json_err(format!("missing '{key}' in threshold spec '{field}'"))
                })?;
                let s = expect_str(v, key)?;
                Rgba8::from_hex(s)
                    .map_err(|e| json_err(format!("invalid hex at '{field}.{key}': {e}")))
            };
            let normal = parse_hex_field("normal")?;
            let warn = parse_hex_field("warn")?;
            let critical = parse_hex_field("critical")?;
            let mode = match obj.get("mode") {
                Some(m) => {
                    let slug = expect_str(m, "mode")?;
                    ThresholdMode::from_slug(slug).ok_or_else(|| {
                        json_err(format!("unknown threshold mode '{slug}' in '{field}'"))
                    })?
                }
                None => ThresholdMode::Step,
            };
            Ok(ColorSpec::Threshold {
                normal,
                warn,
                critical,
                mode,
            })
        }
        other => Err(json_err(format!(
            "unknown color spec type '{other}' in '{field}'"
        ))),
    }
}

fn json_to_override(val: &JsonValue, field: &str) -> Result<ModuleColorOverride, ThemeBundleError> {
    let obj = expect_obj(val, field)?;
    let mut ov = ModuleColorOverride::default();

    let opt_color = |key: &str| -> Result<Option<ColorSpec>, ThemeBundleError> {
        match obj.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(v) => json_to_color_spec(v, &format!("{field}.{key}")).map(Some),
        }
    };

    ov.icon = opt_color("icon")?;
    ov.primary_text = opt_color("primary_text")?;
    ov.secondary_text = opt_color("secondary_text")?;
    ov.graph_stroke = opt_color("graph_stroke")?;
    ov.graph_fill_alpha = match obj.get("graph_fill_alpha") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(expect_f32(v, &format!("{field}.graph_fill_alpha"))?),
    };
    ov.pill_bg = opt_color("pill_bg")?;
    ov.pill_border = opt_color("pill_border")?;
    ov.warn = opt_color("warn")?;
    ov.critical = opt_color("critical")?;

    Ok(ov)
}

fn json_to_bundle(val: &JsonValue) -> Result<ThemeBundle, ThemeBundleError> {
    let obj = expect_obj(val, "root")?;
    let mut bundle = ThemeBundle::default();

    let schema_val = obj
        .get("schema_version")
        .ok_or_else(|| json_err("missing required field 'schema_version'"))?;
    bundle.schema_version = expect_u32(schema_val, "schema_version")?;

    let name_val = obj
        .get("name")
        .ok_or_else(|| json_err("missing required field 'name'"))?;
    expect_str(name_val, "name")?.clone_into(&mut bundle.name);

    if let Some(v) = obj.get("author") {
        bundle.author = match v {
            JsonValue::Null => None,
            _ => Some(expect_str(v, "author")?.to_owned()),
        };
    }

    let palette_val = obj
        .get("palette")
        .ok_or_else(|| json_err("missing required field 'palette'"))?;
    let slug = expect_str(palette_val, "palette")?;
    bundle.palette =
        PaletteId::from_slug(slug).ok_or_else(|| json_err(format!("unknown palette '{slug}'")))?;
    if let Some(v) = obj.get("contrast_guard_enabled") {
        bundle.contrast_guard_enabled = expect_bool(v, "contrast_guard_enabled")?;
    }
    if let Some(v) = obj.get("min_contrast_ratio") {
        bundle.min_contrast_ratio = expect_f32(v, "min_contrast_ratio")?;
    }
    if let Some(v) = obj.get("default_graph_fill_alpha") {
        bundle.default_graph_fill_alpha = expect_f32(v, "default_graph_fill_alpha")?;
    }
    if let Some(v) = obj.get("global_override")
        && !matches!(v, JsonValue::Null)
    {
        bundle.global_override = json_to_override(v, "global_override")?;
    }
    if let Some(v) = obj.get("module_overrides")
        && !matches!(v, JsonValue::Null)
    {
        let mods_obj = expect_obj(v, "module_overrides")?;
        for (k, mv) in mods_obj {
            let module = ModuleId::from_slug(k)
                .ok_or_else(|| json_err(format!("unknown module override key '{k}'")))?;
            let ov = json_to_override(mv, &format!("module_overrides.{k}"))?;
            bundle.module_overrides.insert(module, ov);
        }
    }

    Ok(bundle)
}

// ============================================================================
// 13 Curated Palette Definitions
// ============================================================================

fn palette_system_native(theme: ThemeContext) -> PaletteDefinition {
    let secondary_text = theme.on_bg.lerp(theme.bg_base, 0.34);
    let surface = if theme.is_dark {
        theme.bg_base.lerp(Rgba8::WHITE, 0.08).with_alpha(230)
    } else {
        theme.bg_base.lerp(Rgba8::BLACK, 0.05).with_alpha(235)
    };
    let border = if theme.is_dark {
        theme.bg_base.lerp(Rgba8::WHITE, 0.18)
    } else {
        theme.bg_base.lerp(Rgba8::BLACK, 0.16)
    };

    if theme.is_dark {
        PaletteDefinition {
            cpu: theme.accent,
            gpu: Rgba8::rgb(0xA7, 0x8B, 0xFA),
            memory: Rgba8::rgb(0x60, 0xA5, 0xFA),
            thermal: Rgba8::rgb(0xFB, 0x92, 0x3C),
            fan: Rgba8::rgb(0x38, 0xBD, 0xF8),
            storage: Rgba8::rgb(0xC0, 0x84, 0xFC),
            network_down: Rgba8::rgb(0x34, 0xD3, 0x99),
            network_up: Rgba8::rgb(0x60, 0xA5, 0xFA),
            battery: Rgba8::rgb(0x4A, 0xDE, 0x80),
            accent: theme.accent,
            primary_text: theme.on_bg,
            secondary_text,
            surface,
            border,
            ok: Rgba8::rgb(0x4A, 0xDE, 0x80),
            warn: Rgba8::rgb(0xFB, 0xBF, 0x24),
            critical: Rgba8::rgb(0xF8, 0x71, 0x71),
        }
    } else {
        PaletteDefinition {
            cpu: theme.accent,
            gpu: Rgba8::rgb(0x6D, 0x28, 0xD9),
            memory: Rgba8::rgb(0x1D, 0x4E, 0xD8),
            thermal: Rgba8::rgb(0xC2, 0x41, 0x0C),
            fan: Rgba8::rgb(0x03, 0x69, 0xA1),
            storage: Rgba8::rgb(0x7E, 0x22, 0xCE),
            network_down: Rgba8::rgb(0x04, 0x78, 0x57),
            network_up: Rgba8::rgb(0x1D, 0x4E, 0xD8),
            battery: Rgba8::rgb(0x15, 0x80, 0x3D),
            accent: theme.accent,
            primary_text: theme.on_bg,
            secondary_text,
            surface,
            border,
            ok: Rgba8::rgb(0x15, 0x80, 0x3D),
            warn: Rgba8::rgb(0xB4, 0x53, 0x09),
            critical: Rgba8::rgb(0xB9, 0x1C, 0x1C),
        }
    }
}

const PALETTE_TEAL_AMBER: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x2D, 0xD4, 0xBF),
    gpu: Rgba8::rgb(0xF5, 0x9E, 0x0B),
    memory: Rgba8::rgb(0x38, 0xBD, 0xF8),
    thermal: Rgba8::rgb(0xFB, 0x92, 0x3C),
    fan: Rgba8::rgb(0x5E, 0xEA, 0xD4),
    storage: Rgba8::rgb(0xFC, 0xD3, 0x4D),
    network_down: Rgba8::rgb(0x14, 0xB8, 0xA6),
    network_up: Rgba8::rgb(0xFB, 0xBF, 0x24),
    battery: Rgba8::rgb(0x34, 0xD3, 0x99),
    accent: Rgba8::rgb(0x2D, 0xD4, 0xBF),
    primary_text: Rgba8::rgb(0xF0, 0xFD, 0xFA),
    secondary_text: Rgba8::rgb(0x99, 0xF6, 0xE4),
    surface: Rgba8::new(0x16, 0x20, 0x24, 0xE6),
    border: Rgba8::rgb(0x2A, 0x3D, 0x44),
    ok: Rgba8::rgb(0x34, 0xD3, 0x99),
    warn: Rgba8::rgb(0xF5, 0x9E, 0x0B),
    critical: Rgba8::rgb(0xF8, 0x71, 0x71),
};

const PALETTE_CATPPUCCIN_MOCHA: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x89, 0xB4, 0xFA),
    gpu: Rgba8::rgb(0xCB, 0xA6, 0xF7),
    memory: Rgba8::rgb(0x94, 0xE2, 0xD5),
    thermal: Rgba8::rgb(0xFA, 0xB3, 0x87),
    fan: Rgba8::rgb(0x89, 0xDC, 0xEB),
    storage: Rgba8::rgb(0xF5, 0xC2, 0xE7),
    network_down: Rgba8::rgb(0xA6, 0xE3, 0xA1),
    network_up: Rgba8::rgb(0x74, 0xC7, 0xEC),
    battery: Rgba8::rgb(0xA6, 0xE3, 0xA1),
    accent: Rgba8::rgb(0xCB, 0xA6, 0xF7),
    primary_text: Rgba8::rgb(0xCD, 0xD6, 0xF4),
    secondary_text: Rgba8::rgb(0xA6, 0xAD, 0xC8),
    surface: Rgba8::new(0x1E, 0x1E, 0x2E, 0xEB),
    border: Rgba8::rgb(0x45, 0x47, 0x5A),
    ok: Rgba8::rgb(0xA6, 0xE3, 0xA1),
    warn: Rgba8::rgb(0xF9, 0xE2, 0xAF),
    critical: Rgba8::rgb(0xF3, 0x8B, 0xA8),
};

const PALETTE_CATPPUCCIN_LATTE: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x1E, 0x66, 0xF5),
    gpu: Rgba8::rgb(0x88, 0x39, 0xEF),
    memory: Rgba8::rgb(0x17, 0x92, 0x99),
    thermal: Rgba8::rgb(0xFE, 0x64, 0x0B),
    fan: Rgba8::rgb(0x04, 0xA5, 0xE5),
    storage: Rgba8::rgb(0xEA, 0x76, 0xCB),
    network_down: Rgba8::rgb(0x40, 0xA0, 0x2B),
    network_up: Rgba8::rgb(0x20, 0x9F, 0xB5),
    battery: Rgba8::rgb(0x40, 0xA0, 0x2B),
    accent: Rgba8::rgb(0x88, 0x39, 0xEF),
    primary_text: Rgba8::rgb(0x4C, 0x4F, 0x69),
    secondary_text: Rgba8::rgb(0x5C, 0x5F, 0x77),
    surface: Rgba8::new(0xEF, 0xF1, 0xF5, 0xF0),
    border: Rgba8::rgb(0xBC, 0xC0, 0xCC),
    ok: Rgba8::rgb(0x40, 0xA0, 0x2B),
    warn: Rgba8::rgb(0xDF, 0x8E, 0x1D),
    critical: Rgba8::rgb(0xD2, 0x0F, 0x39),
};

const PALETTE_NORD_FROST: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x88, 0xC0, 0xD0),
    gpu: Rgba8::rgb(0xB4, 0x8E, 0xAD),
    memory: Rgba8::rgb(0x81, 0xA1, 0xC1),
    thermal: Rgba8::rgb(0xD0, 0x87, 0x70),
    fan: Rgba8::rgb(0x8F, 0xBC, 0xBB),
    storage: Rgba8::rgb(0x5E, 0x81, 0xAC),
    network_down: Rgba8::rgb(0xA3, 0xBE, 0x8C),
    network_up: Rgba8::rgb(0x88, 0xC0, 0xD0),
    battery: Rgba8::rgb(0xA3, 0xBE, 0x8C),
    accent: Rgba8::rgb(0x88, 0xC0, 0xD0),
    primary_text: Rgba8::rgb(0xEC, 0xEF, 0xF4),
    secondary_text: Rgba8::rgb(0xD8, 0xDE, 0xE9),
    surface: Rgba8::new(0x2E, 0x34, 0x40, 0xEB),
    border: Rgba8::rgb(0x4C, 0x56, 0x6A),
    ok: Rgba8::rgb(0xA3, 0xBE, 0x8C),
    warn: Rgba8::rgb(0xEB, 0xCB, 0x8B),
    critical: Rgba8::rgb(0xBF, 0x61, 0x6A),
};

const PALETTE_TOKYO_NIGHT: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x7A, 0xA2, 0xF7),
    gpu: Rgba8::rgb(0xBB, 0x9A, 0xF7),
    memory: Rgba8::rgb(0x7D, 0xCF, 0xFF),
    thermal: Rgba8::rgb(0xFF, 0x9E, 0x64),
    fan: Rgba8::rgb(0x73, 0xDA, 0xCA),
    storage: Rgba8::rgb(0x2A, 0xC3, 0xDE),
    network_down: Rgba8::rgb(0x9E, 0xCE, 0x6A),
    network_up: Rgba8::rgb(0x7A, 0xA2, 0xF7),
    battery: Rgba8::rgb(0x9E, 0xCE, 0x6A),
    accent: Rgba8::rgb(0x7A, 0xA2, 0xF7),
    primary_text: Rgba8::rgb(0xC0, 0xCA, 0xF5),
    secondary_text: Rgba8::rgb(0x9A, 0xA5, 0xCE),
    surface: Rgba8::new(0x1A, 0x1B, 0x26, 0xEB),
    border: Rgba8::rgb(0x41, 0x48, 0x68),
    ok: Rgba8::rgb(0x9E, 0xCE, 0x6A),
    warn: Rgba8::rgb(0xE0, 0xAF, 0x68),
    critical: Rgba8::rgb(0xF7, 0x76, 0x8E),
};

const PALETTE_DRACULA: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x8B, 0xE9, 0xFD),
    gpu: Rgba8::rgb(0xBD, 0x93, 0xF9),
    memory: Rgba8::rgb(0xFF, 0x79, 0xC6),
    thermal: Rgba8::rgb(0xFF, 0xB8, 0x6C),
    fan: Rgba8::rgb(0x8B, 0xE9, 0xFD),
    storage: Rgba8::rgb(0xF1, 0xFA, 0x8C),
    network_down: Rgba8::rgb(0x50, 0xFA, 0x7B),
    network_up: Rgba8::rgb(0xBD, 0x93, 0xF9),
    battery: Rgba8::rgb(0x50, 0xFA, 0x7B),
    accent: Rgba8::rgb(0xBD, 0x93, 0xF9),
    primary_text: Rgba8::rgb(0xF8, 0xF8, 0xF2),
    secondary_text: Rgba8::rgb(0xB6, 0xBE, 0xE2),
    surface: Rgba8::new(0x28, 0x2A, 0x36, 0xEB),
    border: Rgba8::rgb(0x44, 0x47, 0x5A),
    ok: Rgba8::rgb(0x50, 0xFA, 0x7B),
    warn: Rgba8::rgb(0xF1, 0xFA, 0x8C),
    critical: Rgba8::rgb(0xFF, 0x55, 0x55),
};

const PALETTE_GRUVBOX: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x83, 0xA5, 0x98),
    gpu: Rgba8::rgb(0xD3, 0x86, 0x9B),
    memory: Rgba8::rgb(0x8E, 0xC0, 0x7C),
    thermal: Rgba8::rgb(0xFE, 0x80, 0x19),
    fan: Rgba8::rgb(0x83, 0xA5, 0x98),
    storage: Rgba8::rgb(0xFA, 0xBD, 0x2F),
    network_down: Rgba8::rgb(0xB8, 0xBB, 0x26),
    network_up: Rgba8::rgb(0x8E, 0xC0, 0x7C),
    battery: Rgba8::rgb(0xB8, 0xBB, 0x26),
    accent: Rgba8::rgb(0xFA, 0xBD, 0x2F),
    primary_text: Rgba8::rgb(0xEB, 0xDB, 0xB2),
    secondary_text: Rgba8::rgb(0xBD, 0xAE, 0x93),
    surface: Rgba8::new(0x28, 0x28, 0x28, 0xEB),
    border: Rgba8::rgb(0x50, 0x49, 0x45),
    ok: Rgba8::rgb(0xB8, 0xBB, 0x26),
    warn: Rgba8::rgb(0xFA, 0xBD, 0x2F),
    critical: Rgba8::rgb(0xFB, 0x49, 0x34),
};

const PALETTE_ROSE_PINE: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x9C, 0xCF, 0xD8),
    gpu: Rgba8::rgb(0xC4, 0xA7, 0xE7),
    memory: Rgba8::rgb(0xEB, 0xBC, 0xBA),
    thermal: Rgba8::rgb(0xF6, 0xC1, 0x77),
    fan: Rgba8::rgb(0x9C, 0xCF, 0xD8),
    storage: Rgba8::rgb(0xC4, 0xA7, 0xE7),
    network_down: Rgba8::rgb(0x9C, 0xCF, 0xD8),
    network_up: Rgba8::rgb(0xEB, 0xBC, 0xBA),
    battery: Rgba8::rgb(0x9C, 0xCF, 0xD8),
    accent: Rgba8::rgb(0xEB, 0xBC, 0xBA),
    primary_text: Rgba8::rgb(0xE0, 0xDE, 0xF4),
    secondary_text: Rgba8::rgb(0xA4, 0xA0, 0xBD),
    surface: Rgba8::new(0x19, 0x17, 0x24, 0xEB),
    border: Rgba8::rgb(0x40, 0x3D, 0x52),
    ok: Rgba8::rgb(0x9C, 0xCF, 0xD8),
    warn: Rgba8::rgb(0xF6, 0xC1, 0x77),
    critical: Rgba8::rgb(0xEB, 0x6F, 0x92),
};

const fn palette_solarized(is_dark: bool) -> PaletteDefinition {
    if is_dark {
        PaletteDefinition {
            cpu: Rgba8::rgb(0x26, 0x8B, 0xD2),
            gpu: Rgba8::rgb(0x6C, 0x71, 0xC4),
            memory: Rgba8::rgb(0x2A, 0xA1, 0x98),
            thermal: Rgba8::rgb(0xCB, 0x4B, 0x16),
            fan: Rgba8::rgb(0x2A, 0xA1, 0x98),
            storage: Rgba8::rgb(0xD3, 0x36, 0x82),
            network_down: Rgba8::rgb(0x85, 0x99, 0x00),
            network_up: Rgba8::rgb(0x26, 0x8B, 0xD2),
            battery: Rgba8::rgb(0x85, 0x99, 0x00),
            accent: Rgba8::rgb(0x2A, 0xA1, 0x98),
            primary_text: Rgba8::rgb(0xAD, 0xBA, 0xBA),
            secondary_text: Rgba8::rgb(0x83, 0x94, 0x96),
            surface: Rgba8::new(0x00, 0x2B, 0x36, 0xEB),
            border: Rgba8::rgb(0x07, 0x36, 0x42),
            ok: Rgba8::rgb(0x85, 0x99, 0x00),
            warn: Rgba8::rgb(0xB5, 0x89, 0x00),
            critical: Rgba8::rgb(0xDC, 0x32, 0x2F),
        }
    } else {
        PaletteDefinition {
            cpu: Rgba8::rgb(0x26, 0x8B, 0xD2),
            gpu: Rgba8::rgb(0x6C, 0x71, 0xC4),
            memory: Rgba8::rgb(0x2A, 0xA1, 0x98),
            thermal: Rgba8::rgb(0xCB, 0x4B, 0x16),
            fan: Rgba8::rgb(0x2A, 0xA1, 0x98),
            storage: Rgba8::rgb(0xD3, 0x36, 0x82),
            network_down: Rgba8::rgb(0x85, 0x99, 0x00),
            network_up: Rgba8::rgb(0x26, 0x8B, 0xD2),
            battery: Rgba8::rgb(0x85, 0x99, 0x00),
            accent: Rgba8::rgb(0x26, 0x8B, 0xD2),
            primary_text: Rgba8::rgb(0x58, 0x6E, 0x75),
            secondary_text: Rgba8::rgb(0x65, 0x7B, 0x83),
            surface: Rgba8::new(0xFD, 0xF6, 0xE3, 0xF0),
            border: Rgba8::rgb(0xEE, 0xE8, 0xD5),
            ok: Rgba8::rgb(0x85, 0x99, 0x00),
            warn: Rgba8::rgb(0xB5, 0x89, 0x00),
            critical: Rgba8::rgb(0xDC, 0x32, 0x2F),
        }
    }
}

const PALETTE_THERMAL_HEATMAP: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x38, 0xBD, 0xF8),
    gpu: Rgba8::rgb(0xFB, 0x92, 0x3C),
    memory: Rgba8::rgb(0x22, 0xD3, 0xEE),
    thermal: Rgba8::rgb(0xFA, 0xCC, 0x15),
    fan: Rgba8::rgb(0x67, 0xE8, 0xF9),
    storage: Rgba8::rgb(0xA3, 0xE6, 0x35),
    network_down: Rgba8::rgb(0x4A, 0xDE, 0x80),
    network_up: Rgba8::rgb(0xFD, 0xE0, 0x47),
    battery: Rgba8::rgb(0x4A, 0xDE, 0x80),
    accent: Rgba8::rgb(0xFB, 0x92, 0x3C),
    primary_text: Rgba8::rgb(0xF8, 0xFA, 0xFC),
    secondary_text: Rgba8::rgb(0xCB, 0xD5, 0xE1),
    surface: Rgba8::new(0x14, 0x18, 0x20, 0xEB),
    border: Rgba8::rgb(0x33, 0x41, 0x55),
    ok: Rgba8::rgb(0x4A, 0xDE, 0x80),
    warn: Rgba8::rgb(0xFA, 0xCC, 0x15),
    critical: Rgba8::rgb(0xEF, 0x44, 0x44),
};

const fn palette_monochrome(is_dark: bool) -> PaletteDefinition {
    if is_dark {
        PaletteDefinition {
            cpu: Rgba8::rgb(0xF4, 0xF4, 0xF5),
            gpu: Rgba8::rgb(0xD4, 0xD4, 0xD8),
            memory: Rgba8::rgb(0xE4, 0xE4, 0xE7),
            thermal: Rgba8::rgb(0xFA, 0xFA, 0xFA),
            fan: Rgba8::rgb(0xD4, 0xD4, 0xD8),
            storage: Rgba8::rgb(0xC4, 0xC4, 0xCA),
            network_down: Rgba8::rgb(0xE4, 0xE4, 0xE7),
            network_up: Rgba8::rgb(0xB4, 0xB4, 0xBC),
            battery: Rgba8::rgb(0xF4, 0xF4, 0xF5),
            accent: Rgba8::rgb(0xFA, 0xFA, 0xFA),
            primary_text: Rgba8::rgb(0xFA, 0xFA, 0xFA),
            secondary_text: Rgba8::rgb(0xB4, 0xB4, 0xBC),
            surface: Rgba8::new(0x18, 0x18, 0x1B, 0xEB),
            border: Rgba8::rgb(0x3F, 0x3F, 0x46),
            ok: Rgba8::rgb(0xE4, 0xE4, 0xE7),
            warn: Rgba8::rgb(0xD4, 0xD4, 0xD8),
            critical: Rgba8::rgb(0xFF, 0xFF, 0xFF),
        }
    } else {
        PaletteDefinition {
            cpu: Rgba8::rgb(0x18, 0x18, 0x1B),
            gpu: Rgba8::rgb(0x3F, 0x3F, 0x46),
            memory: Rgba8::rgb(0x27, 0x27, 0x2A),
            thermal: Rgba8::rgb(0x09, 0x09, 0x0B),
            fan: Rgba8::rgb(0x3F, 0x3F, 0x46),
            storage: Rgba8::rgb(0x52, 0x52, 0x5B),
            network_down: Rgba8::rgb(0x27, 0x27, 0x2A),
            network_up: Rgba8::rgb(0x52, 0x52, 0x5B),
            battery: Rgba8::rgb(0x18, 0x18, 0x1B),
            accent: Rgba8::rgb(0x18, 0x18, 0x1B),
            primary_text: Rgba8::rgb(0x18, 0x18, 0x1B),
            secondary_text: Rgba8::rgb(0x52, 0x52, 0x5B),
            surface: Rgba8::new(0xF4, 0xF4, 0xF5, 0xF0),
            border: Rgba8::rgb(0xD4, 0xD4, 0xD8),
            ok: Rgba8::rgb(0x27, 0x27, 0x2A),
            warn: Rgba8::rgb(0x3F, 0x3F, 0x46),
            critical: Rgba8::rgb(0x09, 0x09, 0x0B),
        }
    }
}

const PALETTE_CYBERPUNK_NEON: PaletteDefinition = PaletteDefinition {
    cpu: Rgba8::rgb(0x00, 0xF0, 0xFF),
    gpu: Rgba8::rgb(0xFF, 0x2A, 0x85),
    memory: Rgba8::rgb(0xB8, 0x4D, 0xFF),
    thermal: Rgba8::rgb(0xFF, 0xE6, 0x00),
    fan: Rgba8::rgb(0x00, 0xFF, 0xC8),
    storage: Rgba8::rgb(0xFF, 0x6B, 0x00),
    network_down: Rgba8::rgb(0xA6, 0xFF, 0x00),
    network_up: Rgba8::rgb(0x00, 0xF0, 0xFF),
    battery: Rgba8::rgb(0xA6, 0xFF, 0x00),
    accent: Rgba8::rgb(0x00, 0xF0, 0xFF),
    primary_text: Rgba8::rgb(0xF5, 0xF7, 0xFF),
    secondary_text: Rgba8::rgb(0xB0, 0xB8, 0xE0),
    surface: Rgba8::new(0x0D, 0x0E, 0x1A, 0xEE),
    border: Rgba8::rgb(0x2B, 0x2E, 0x52),
    ok: Rgba8::rgb(0xA6, 0xFF, 0x00),
    warn: Rgba8::rgb(0xFF, 0xE6, 0x00),
    critical: Rgba8::rgb(0xFF, 0x33, 0x55),
};

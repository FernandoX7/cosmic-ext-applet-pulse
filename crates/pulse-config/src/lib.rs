// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Versioned `cosmic-config` v1 (RON) schema, 3-tier RGBA color & WCAG 2.1
//! theming engine, and declarative composable top-bar layout model for Pulse.
//!
//! This crate intentionally has zero GUI / `libcosmic` dependencies, depending
//! strictly on `cosmic-config`, `serde`, `ron`, and `pulse-telemetry` mask/ID types.

pub mod budget;
pub mod capabilities;
pub mod color;
pub mod config;
mod json_codec;
pub mod palettes;
pub mod top_bar;

pub use budget::{
    DEFAULT_VERTICAL_CROSS_AXIS_PX, OUTER_CONTAINER_CHROME_PX, PILL_BORDER_ALLOWANCE_PX,
    PanelOrientation, TopBarFitPlan, fit_top_bar_to_budget, fit_top_bar_to_budget_with_cross,
    fit_top_bar_to_budget_with_visibility,
};
pub use capabilities::DeviceCapabilities;

pub use color::{
    ColorResolver, ColorSpec, ContrastRating, HexColorError, MetricThresholdInput, PresetSwatch,
    Rgba8, ThemeContext, ThresholdMode, WCAG_AA, WCAG_AAA, WCAG_LARGE_AA, auto_adjust_contrast,
    contrast_rating, contrast_ratio, relative_luminance,
};
pub use config::{
    APP_ID, AlertSeverity, AlertThreshold, AlertsConfig, CONFIG_VERSION, ClickBehavior,
    DEFAULT_ALERT_COOLDOWN_SECS, DEFAULT_CLOSED_POLL_MS, DEFAULT_OPEN_POLL_MS,
    DEFAULT_SMART_CACHE_SECS, MAX_ALERT_COOLDOWN_SECS, MAX_POLL_MS, MAX_SMART_CACHE_SECS,
    MIN_ALERT_COOLDOWN_SECS, MIN_POLL_MS, MIN_SMART_CACHE_SECS, NetUnit, PulseConfig, SizeStandard,
    TempUnit, TemperatureUnit, UnitsConfig,
};
pub use palettes::{
    DEFAULT_GRAPH_FILL_ALPHA, MAX_CONFIG_CONTRAST_RATIO, MAX_THEME_BUNDLE_BYTES,
    MIN_CONFIG_CONTRAST_RATIO, ModuleColorOverride, ModuleId, PaletteDefinition, PaletteId,
    ResolvedModuleColors, THEME_BUNDLE_SCHEMA_VERSION, ThemeBundle, ThemeBundleError,
    ThemeBundleFormat, ThemeConfig, export_theme_bundle, import_theme_bundle,
    import_theme_bundle_auto,
};
pub use pulse_telemetry::{CoretempMode, PollMask, SensorId};
pub use top_bar::{
    BatteryPillConfig, CpuPillConfig, CpuTempDisplay, D3SleepMode, DEFAULT_PILL_PADDING,
    DEFAULT_PILL_RADIUS, FanSensorPillConfig, FanSensorTarget, FontScale, GpuPillConfig,
    GpuSelector, LayoutPreset, MAX_DECIMAL_PLACES, MAX_PILL_PADDING, MAX_PILL_RADIUS,
    MAX_RECENT_HEX_COLORS, MemoryDisplayMode, MemoryPillConfig, NetworkPillConfig,
    PillContainerStyle, PillVisual, PollPlan, SeparatorStyle, StoragePillConfig, TabId,
    TopBarConfig, TopBarItem, estimate_slot_width_px,
};

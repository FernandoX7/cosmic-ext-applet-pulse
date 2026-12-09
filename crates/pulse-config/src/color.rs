// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! 3-tier RGBA color model, strict hex parser/serde, HSVA/HSLA conversions,
//! WCAG 2.1 contrast calculation & auto-adjustment, and [`ColorResolver`].

use std::fmt;
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::palettes::{ModuleId, PaletteDefinition, PaletteId, ResolvedModuleColors, ThemeConfig};

/// Minimum WCAG 2.1 contrast ratio for large text and UI components (3:1).
pub const WCAG_LARGE_AA: f64 = 3.0;

/// Minimum WCAG 2.1 contrast ratio for normal body text (4.5:1).
pub const WCAG_AA: f64 = 4.5;

/// Minimum WCAG 2.1 enhanced contrast ratio (7:1).
pub const WCAG_AAA: f64 = 7.0;

/// Error returned when parsing a CSS-style hex color string into [`Rgba8`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexColorError {
    /// Input string was empty or contained only `#`.
    Empty,
    /// Input contained unexpected leading/trailing whitespace or duplicate `#` prefix.
    UnexpectedPrefix,
    /// Hex digit count was not one of 3 (`#RGB`), 4 (`#RGBA`), 6 (`#RRGGBB`), or 8 (`#RRGGBBAA`).
    InvalidLength {
        /// Number of hex payload characters encountered.
        actual: usize,
    },
    /// Encountered a non-hexadecimal character.
    InvalidHexDigit {
        /// Zero-based byte offset within the hex digits (excluding optional `#`).
        index: usize,
        /// Offending character.
        ch: char,
    },
}

impl fmt::Display for HexColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("hex color string is empty"),
            Self::UnexpectedPrefix => {
                f.write_str("hex color contains unexpected whitespace or duplicate '#' prefix")
            }
            Self::InvalidLength { actual } => write!(
                f,
                "invalid hex color length {actual}; expected 3, 4, 6, or 8 hex digits"
            ),
            Self::InvalidHexDigit { index, ch } => {
                write!(f, "invalid hex digit '{ch}' at index {index}")
            }
        }
    }
}

impl std::error::Error for HexColorError {}

/// 8-bit-per-channel sRGB + alpha color with human-readable hex serialization.
///
/// Serializes as `"#RRGGBB"` when `a == 255` and `"#RRGGBBAA"` otherwise.
/// Deserializes strictly from `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA`
/// (with or without a leading `#`, case-insensitive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rgba8 {
    /// Red channel `[0, 255]`.
    pub r: u8,
    /// Green channel `[0, 255]`.
    pub g: u8,
    /// Blue channel `[0, 255]`.
    pub b: u8,
    /// Alpha channel `[0, 255]` (`255` = fully opaque).
    pub a: u8,
}

impl Default for Rgba8 {
    fn default() -> Self {
        Self::WHITE
    }
}

impl Rgba8 {
    /// Fully transparent black (`#00000000`).
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);
    /// Opaque black (`#000000`).
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white (`#FFFFFF`).
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    /// Constructs an [`Rgba8`] from explicit 8-bit RGBA channels.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Constructs an opaque [`Rgba8`] (`a = 255`).
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Returns a copy of this color with alpha replaced by `a`.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Returns a copy of this color with alpha set from normalized `[0.0, 1.0]`.
    #[must_use]
    pub fn with_alpha_f32(self, alpha: f32) -> Self {
        Self {
            a: unit_f32_to_u8(alpha),
            ..self
        }
    }

    /// Strictly parses `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA` (leading `#` optional,
    /// ASCII hex digits case-insensitive, no surrounding or internal whitespace).
    pub fn from_hex(input: &str) -> Result<Self, HexColorError> {
        if input.is_empty() {
            return Err(HexColorError::Empty);
        }
        if input.chars().any(char::is_whitespace) {
            return Err(HexColorError::UnexpectedPrefix);
        }

        let hex = match input.strip_prefix('#') {
            Some(rest) => {
                if rest.is_empty() {
                    return Err(HexColorError::Empty);
                }
                if rest.starts_with('#') {
                    return Err(HexColorError::UnexpectedPrefix);
                }
                rest
            }
            None => input,
        };

        // Validate every character is an ASCII hex digit first so malformed tokens
        // always produce a clear InvalidHexDigit error rather than a misleading byte length.
        if let Some((index, ch)) = hex.char_indices().find(|&(_, ch)| !ch.is_ascii_hexdigit()) {
            return Err(HexColorError::InvalidHexDigit { index, ch });
        }

        let bytes = hex.as_bytes();
        if !matches!(bytes.len(), 3 | 4 | 6 | 8) {
            return Err(HexColorError::InvalidLength {
                actual: bytes.len(),
            });
        }

        let mut nibbles = [0_u8; 8];
        for (i, ch) in hex.char_indices() {
            let Some(val) = hex_nibble(ch) else {
                return Err(HexColorError::InvalidHexDigit { index: i, ch });
            };
            nibbles[i] = val;
        }

        match bytes.len() {
            3 => Ok(Self::new(
                nibbles[0] * 17,
                nibbles[1] * 17,
                nibbles[2] * 17,
                255,
            )),
            4 => Ok(Self::new(
                nibbles[0] * 17,
                nibbles[1] * 17,
                nibbles[2] * 17,
                nibbles[3] * 17,
            )),
            6 => Ok(Self::new(
                (nibbles[0] << 4) | nibbles[1],
                (nibbles[2] << 4) | nibbles[3],
                (nibbles[4] << 4) | nibbles[5],
                255,
            )),
            8 => Ok(Self::new(
                (nibbles[0] << 4) | nibbles[1],
                (nibbles[2] << 4) | nibbles[3],
                (nibbles[4] << 4) | nibbles[5],
                (nibbles[6] << 4) | nibbles[7],
            )),
            _ => unreachable!("length checked above"),
        }
    }

    /// Formats this color as uppercase `"#RRGGBB"` when opaque (`a == 255`) or `"#RRGGBBAA"`.
    pub fn to_hex_string(self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// Converts channels into normalized `[r, g, b, a]` floats in `[0.0, 1.0]`.
    pub fn to_rgba_f32(self) -> [f32; 4] {
        [
            f32::from(self.r) / 255.0,
            f32::from(self.g) / 255.0,
            f32::from(self.b) / 255.0,
            f32::from(self.a) / 255.0,
        ]
    }

    /// Converts normalized `[r, g, b, a]` floats (clamped to `[0.0, 1.0]`) into [`Rgba8`].
    pub fn from_rgba_f32(rgba: [f32; 4]) -> Self {
        Self::new(
            unit_f32_to_u8(rgba[0]),
            unit_f32_to_u8(rgba[1]),
            unit_f32_to_u8(rgba[2]),
            unit_f32_to_u8(rgba[3]),
        )
    }

    /// Converts this color to `(hue_deg, saturation, value, alpha)` where `hue_deg` is in
    /// `[0.0, 360.0)` and `saturation`, `value`, `alpha` are in `[0.0, 1.0]`.
    pub fn to_hsva(self) -> (f32, f32, f32, f32) {
        let [red, green, blue, alpha] = self.to_rgba_f32();
        let max = red.max(green).max(blue);
        let min = red.min(green).min(blue);
        let delta = max - min;

        let hue = compute_hue_deg(red, green, blue, max, delta);
        let sat = if max <= 0.0 { 0.0 } else { delta / max };
        let val = max;

        (hue, sat, val, alpha)
    }

    /// Constructs an [`Rgba8`] from `(hue_deg, saturation, value, alpha)`.
    ///
    /// `hue_deg` wraps modulo `360.0`; `saturation`, `value`, and `alpha` clamp to `[0.0, 1.0]`.
    pub fn from_hsva(hue_deg: f32, saturation: f32, value: f32, alpha: f32) -> Self {
        let hue = normalize_hue_deg(hue_deg);
        let sat = clamp_unit(saturation);
        let val = clamp_unit(value);
        let alpha = clamp_unit(alpha);

        let chroma = val * sat;
        let second = chroma * (1.0 - (((hue / 60.0) % 2.0) - 1.0).abs());
        let offset = val - chroma;

        let (r1, g1, b1) = hue_sector_rgb(hue, chroma, second);
        Self::from_rgba_f32([r1 + offset, g1 + offset, b1 + offset, alpha])
    }

    /// Converts this color to `(hue_deg, saturation, lightness, alpha)` where `hue_deg` is in
    /// `[0.0, 360.0)` and `saturation`, `lightness`, `alpha` are in `[0.0, 1.0]`.
    pub fn to_hsla(self) -> (f32, f32, f32, f32) {
        let [red, green, blue, alpha] = self.to_rgba_f32();
        let max = red.max(green).max(blue);
        let min = red.min(green).min(blue);
        let delta = max - min;

        let hue = compute_hue_deg(red, green, blue, max, delta);
        let light = f32::midpoint(max, min);
        let sat = if delta <= 0.0 {
            0.0
        } else {
            let denom = 1.0 - (2.0 * light - 1.0).abs();
            if denom <= f32::EPSILON {
                0.0
            } else {
                (delta / denom).clamp(0.0, 1.0)
            }
        };

        (hue, sat, light, alpha)
    }

    /// Constructs an [`Rgba8`] from `(hue_deg, saturation, lightness, alpha)`.
    ///
    /// `hue_deg` wraps modulo `360.0`; `saturation`, `lightness`, and `alpha` clamp to `[0.0, 1.0]`.
    pub fn from_hsla(hue_deg: f32, saturation: f32, lightness: f32, alpha: f32) -> Self {
        let hue = normalize_hue_deg(hue_deg);
        let sat = clamp_unit(saturation);
        let light = clamp_unit(lightness);
        let alpha = clamp_unit(alpha);

        let chroma = (1.0 - (2.0 * light - 1.0).abs()) * sat;
        let second = chroma * (1.0 - (((hue / 60.0) % 2.0) - 1.0).abs());
        let offset = light - chroma * 0.5;

        let (r1, g1, b1) = hue_sector_rgb(hue, chroma, second);
        Self::from_rgba_f32([r1 + offset, g1 + offset, b1 + offset, alpha])
    }

    /// Linearly interpolates between `self` (`t = 0.0`) and `other` (`t = 1.0`).
    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = clamp_unit(t);
        let inv = 1.0 - t;
        let a = self.to_rgba_f32();
        let b = other.to_rgba_f32();
        Self::from_rgba_f32([
            a[0] * inv + b[0] * t,
            a[1] * inv + b[1] * t,
            a[2] * inv + b[2] * t,
            a[3] * inv + b[3] * t,
        ])
    }

    /// Composites `self` over an opaque backdrop `bg` using Porter-Duff `source-over`.
    #[must_use]
    pub fn alpha_blend_over(self, bg: Self) -> Self {
        if self.a == 255 {
            return self;
        }
        if self.a == 0 {
            return bg.with_alpha(255);
        }
        let alpha = f32::from(self.a) / 255.0;
        let inv = 1.0 - alpha;
        let fg = self.to_rgba_f32();
        let b = bg.to_rgba_f32();
        Self::from_rgba_f32([
            fg[0] * alpha + b[0] * inv,
            fg[1] * alpha + b[1] * inv,
            fg[2] * alpha + b[2] * inv,
            1.0,
        ])
    }
}

impl fmt::Display for Rgba8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex_string())
    }
}

impl FromStr for Rgba8 {
    type Err = HexColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex(s)
    }
}

impl Serialize for Rgba8 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex_string())
    }
}

impl<'de> Deserialize<'de> for Rgba8 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Rgba8HexVisitor;

        impl Visitor<'_> for Rgba8HexVisitor {
            type Value = Rgba8;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a hex color string (#RGB, #RGBA, #RRGGBB, or #RRGGBBAA)")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Rgba8::from_hex(v).map_err(E::custom)
            }
        }

        deserializer.deserialize_str(Rgba8HexVisitor)
    }
}

/// Semantic color slot within a curated palette.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum PresetSwatch {
    /// CPU telemetry primary color.
    Cpu,
    /// GPU telemetry primary color.
    Gpu,
    /// Memory / ZRAM telemetry primary color.
    Memory,
    /// Temperature / thermal telemetry primary color.
    Thermal,
    /// Fan RPM telemetry primary color.
    Fan,
    /// Disk I/O & storage telemetry primary color.
    Storage,
    /// Network download (RX) primary color.
    NetworkDown,
    /// Network upload (TX) primary color.
    NetworkUp,
    /// Power / battery primary color.
    Battery,
    /// Palette accent color.
    #[default]
    Accent,
    /// Primary legible foreground text color.
    PrimaryText,
    /// Muted secondary / caption foreground text color.
    SecondaryText,
    /// Pill container surface background.
    Surface,
    /// Pill container border stroke.
    Border,
    /// Healthy / nominal status color.
    Ok,
    /// Warning status color.
    Warn,
    /// Critical status color.
    Critical,
}

impl PresetSwatch {
    /// Canonical lowercase slug for JSON theme bundles.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
            Self::Thermal => "thermal",
            Self::Fan => "fan",
            Self::Storage => "storage",
            Self::NetworkDown => "network_down",
            Self::NetworkUp => "network_up",
            Self::Battery => "battery",
            Self::Accent => "accent",
            Self::PrimaryText => "primary_text",
            Self::SecondaryText => "secondary_text",
            Self::Surface => "surface",
            Self::Border => "border",
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Critical => "critical",
        }
    }

    /// Parses a [`PresetSwatch`] from its canonical lowercase slug.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "cpu" => Some(Self::Cpu),
            "gpu" => Some(Self::Gpu),
            "memory" => Some(Self::Memory),
            "thermal" => Some(Self::Thermal),
            "fan" => Some(Self::Fan),
            "storage" => Some(Self::Storage),
            "network_down" => Some(Self::NetworkDown),
            "network_up" => Some(Self::NetworkUp),
            "battery" => Some(Self::Battery),
            "accent" => Some(Self::Accent),
            "primary_text" => Some(Self::PrimaryText),
            "secondary_text" => Some(Self::SecondaryText),
            "surface" => Some(Self::Surface),
            "border" => Some(Self::Border),
            "ok" => Some(Self::Ok),
            "warn" => Some(Self::Warn),
            "critical" => Some(Self::Critical),
            _ => None,
        }
    }
}

/// Evaluation mode for [`ColorSpec::Threshold`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThresholdMode {
    /// Discrete threshold transitions (`< warn` => `normal`, `>= warn` => `warn`, `>= critical` => `critical`).
    #[default]
    Step,
    /// Continuous linear RGB gradient across `[warn - span, warn]` (`normal -> warn`)
    /// and `[warn, critical]` (`warn -> critical`).
    SmoothGradient,
}

impl ThresholdMode {
    /// Canonical lowercase slug for JSON theme bundles.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::SmoothGradient => "smooth_gradient",
        }
    }

    /// Parses a [`ThresholdMode`] from its canonical slug.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "step" => Some(Self::Step),
            "smooth_gradient" => Some(Self::SmoothGradient),
            _ => None,
        }
    }
}

/// Declarative color specification supporting live COSMIC tokens, palette swatches,
/// custom RGBA hex colors, and dynamic metric thresholds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorSpec {
    /// Tracks the active COSMIC desktop theme accent color.
    SystemAccent,
    /// Tracks the active COSMIC desktop theme foreground (`on_bg`) text color.
    #[default]
    SystemText,
    /// Resolves a semantic swatch from the currently active palette.
    Preset(PresetSwatch),
    /// Explicit user-supplied RGBA hex color.
    CustomHex(Rgba8),
    /// Metric-driven color evaluated against warning and critical thresholds.
    Threshold {
        /// Color when metric is in the healthy/normal range.
        normal: Rgba8,
        /// Color at or above the warning threshold.
        warn: Rgba8,
        /// Color at or above the critical threshold.
        critical: Rgba8,
        /// Discrete step or smooth gradient interpolation mode (defaults to [`ThresholdMode::Step`]).
        #[serde(default)]
        mode: ThresholdMode,
    },
}

/// Snapshot of active COSMIC desktop theme colors used for dynamic resolution and
/// WCAG contrast checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeContext {
    /// Active COSMIC theme accent color.
    pub accent: Rgba8,
    /// Active COSMIC primary foreground (`on_bg`) text color.
    pub on_bg: Rgba8,
    /// Active COSMIC panel / container background base color.
    pub bg_base: Rgba8,
    /// Whether the active COSMIC desktop theme is dark.
    pub is_dark: bool,
}

impl Default for ThemeContext {
    fn default() -> Self {
        Self::cosmic_dark()
    }
}

impl ThemeContext {
    /// Representative Pop!_OS COSMIC dark theme context.
    pub const fn cosmic_dark() -> Self {
        Self {
            accent: Rgba8::rgb(0x94, 0xEB, 0xEB),
            on_bg: Rgba8::rgb(0xF5, 0xF5, 0xF5),
            bg_base: Rgba8::rgb(0x1B, 0x1B, 0x1B),
            is_dark: true,
        }
    }

    /// Representative Pop!_OS COSMIC light theme context.
    pub const fn cosmic_light() -> Self {
        Self {
            accent: Rgba8::rgb(0x00, 0x7A, 0x7A),
            on_bg: Rgba8::rgb(0x1E, 0x1E, 0x1E),
            bg_base: Rgba8::rgb(0xF5, 0xF5, 0xF5),
            is_dark: false,
        }
    }
}

/// Optional live metric value and thresholds supplied to [`ColorResolver::resolve`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricThresholdInput {
    /// Live telemetry value (e.g., CPU %, °C).
    pub value: f32,
    /// Warning threshold in matching units.
    pub warn: f32,
    /// Critical threshold in matching units.
    pub critical: f32,
}

impl MetricThresholdInput {
    /// Constructs a new [`MetricThresholdInput`].
    pub const fn new(value: f32, warn: f32, critical: f32) -> Self {
        Self {
            value,
            warn,
            critical,
        }
    }
}

/// WCAG 2.1 contrast rating tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ContrastRating {
    /// Below 3.0:1 (insufficient contrast).
    Low,
    /// Between 3.0:1 and 4.5:1 (passes WCAG 2.1 AA for large text & graphical icons).
    LargeAA,
    /// Between 4.5:1 and 7.0:1 (passes WCAG 2.1 AA for normal body text).
    AA,
    /// At or above 7.0:1 (passes WCAG 2.1 AAA enhanced contrast).
    AAA,
}

impl ContrastRating {
    /// Classifies a WCAG 2.1 contrast ratio into its rating tier.
    pub fn from_ratio(ratio: f64) -> Self {
        if !ratio.is_finite() || ratio < WCAG_LARGE_AA {
            Self::Low
        } else if ratio < WCAG_AA {
            Self::LargeAA
        } else if ratio < WCAG_AAA {
            Self::AA
        } else {
            Self::AAA
        }
    }

    /// Short human-readable badge label (`"AAA"`, `"AA"`, `"AA Large"`, `"Low"`).
    pub const fn label(self) -> &'static str {
        match self {
            Self::AAA => "AAA",
            Self::AA => "AA",
            Self::LargeAA => "AA Large",
            Self::Low => "Low",
        }
    }
}

/// Computes the exact WCAG 2.1 sRGB relative luminance in `[0.0, 1.0]`.
pub fn relative_luminance(color: Rgba8) -> f64 {
    let r = linearize_srgb_channel(color.r);
    let g = linearize_srgb_channel(color.g);
    let b = linearize_srgb_channel(color.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Computes the WCAG 2.1 contrast ratio in `[1.0, 21.0]` between `fg` and `bg`.
///
/// If `fg` is semi-transparent (`fg.a < 255`), `fg` is composited over `bg` before
/// measuring luminance so the ratio reflects the actual rendered pixels.
pub fn contrast_ratio(fg: Rgba8, bg: Rgba8) -> f64 {
    let effective_fg = fg.alpha_blend_over(bg);
    let fg_lum = relative_luminance(effective_fg);
    let bg_lum = relative_luminance(bg);
    let lighter = fg_lum.max(bg_lum);
    let darker = fg_lum.min(bg_lum);
    (lighter + 0.05) / (darker + 0.05)
}

/// Evaluates the [`ContrastRating`] of `fg` over `bg`.
pub fn contrast_rating(fg: Rgba8, bg: Rgba8) -> ContrastRating {
    ContrastRating::from_ratio(contrast_ratio(fg, bg))
}

/// Nudges `fg`'s HSL lightness while preserving hue (and saturation/alpha wherever possible)
/// until `contrast_ratio(result, bg) >= min_ratio`.
///
/// - If `fg` already satisfies `min_ratio` (or `min_ratio <= 1.0` / non-finite), returns `fg`.
/// - Searches both lighter (`l -> 1.0`) and darker (`l -> 0.0`) directions and chooses the
///   feasible direction with the smallest lightness delta.
/// - If `fg.a < 255` prevents meeting `min_ratio` even at extreme lightness, increases alpha
///   minimally toward `255` to reach `min_ratio`.
/// - If `min_ratio` exceeds the maximum mathematically achievable contrast against `bg`
///   (e.g. `7.0` on mid-gray `#808080`), returns the highest-contrast extreme (`BLACK` or `WHITE`).
pub fn auto_adjust_contrast(fg: Rgba8, bg: Rgba8, min_ratio: f64) -> Rgba8 {
    if !min_ratio.is_finite() || min_ratio <= 1.0 {
        return fg;
    }
    let target = min_ratio.min(21.0);
    if contrast_ratio(fg, bg) >= target {
        return fg;
    }

    let (h, s, l, _) = fg.to_hsla();
    let alpha_u8 = fg.a;

    if let Some(adjusted) = pick_closest_lightness(h, s, l, alpha_u8, bg, target) {
        return adjusted;
    }

    // Lightness nudging at the original alpha was insufficient.
    if alpha_u8 < 255 {
        // 1. If raising opacity alone on the original RGB reaches `target`, binary-search the
        //    minimum alpha that passes (preserving exact RGB hue, saturation, and lightness).
        if contrast_ratio(fg.with_alpha(255), bg) >= target {
            return raise_alpha_minimally(fg, alpha_u8, bg, target);
        }

        // 2. Otherwise search both lightness directions at full opacity and choose the smallest
        //    lightness delta, preserving hue for chromatic colors.
        if let Some(adjusted) = pick_closest_lightness(h, s, l, 255, bg, target) {
            if s <= 0.05 && (adjusted == Rgba8::WHITE || adjusted == Rgba8::BLACK) {
                return raise_alpha_minimally(adjusted, alpha_u8, bg, target);
            }
            return adjusted;
        }
    }

    // Unachievable target on this background (e.g. AAA on mid-gray):
    // return the opaque extreme with the highest mathematically achievable contrast.
    if contrast_ratio(Rgba8::WHITE, bg) >= contrast_ratio(Rgba8::BLACK, bg) {
        Rgba8::WHITE
    } else {
        Rgba8::BLACK
    }
}

/// Resolves [`ColorSpec`] and layered [`ThemeConfig`] module overrides against live COSMIC
/// theme context and optional metric threshold inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorResolver {
    theme: ThemeContext,
    palette: PaletteDefinition,
}

impl ColorResolver {
    /// Creates a resolver for `theme` and curated `palette_id`.
    pub fn new(theme: ThemeContext, palette_id: PaletteId) -> Self {
        let palette = palette_id.resolve(theme);
        Self { theme, palette }
    }

    /// Creates a resolver matching `theme` and `theme_config.palette`.
    pub fn from_theme_config(theme: ThemeContext, theme_config: &ThemeConfig) -> Self {
        Self::new(theme, theme_config.palette)
    }

    /// Creates a resolver with an explicit [`PaletteDefinition`].
    pub const fn with_palette(theme: ThemeContext, palette: PaletteDefinition) -> Self {
        Self { theme, palette }
    }

    /// Returns the active COSMIC [`ThemeContext`].
    pub const fn theme(&self) -> ThemeContext {
        self.theme
    }

    /// Returns the resolved [`PaletteDefinition`].
    pub const fn palette(&self) -> &PaletteDefinition {
        &self.palette
    }

    /// Resolves any [`ColorSpec`] into a concrete [`Rgba8`] color.
    pub fn resolve(&self, spec: &ColorSpec, metric: Option<MetricThresholdInput>) -> Rgba8 {
        match *spec {
            ColorSpec::SystemAccent => self.theme.accent,
            ColorSpec::SystemText => self.theme.on_bg,
            ColorSpec::Preset(swatch) => self.palette.swatch(swatch),
            ColorSpec::CustomHex(rgba) => rgba,
            ColorSpec::Threshold {
                normal,
                warn,
                critical,
                mode,
            } => resolve_threshold_color(normal, warn, critical, mode, metric),
        }
    }

    /// Resolves `spec` and applies [`auto_adjust_contrast`] against `bg` with `min_ratio`.
    pub fn resolve_with_contrast_guard(
        &self,
        spec: &ColorSpec,
        metric: Option<MetricThresholdInput>,
        bg: Rgba8,
        min_ratio: f64,
    ) -> Rgba8 {
        let raw = self.resolve(spec, metric);
        auto_adjust_contrast(raw, bg, min_ratio)
    }

    /// Resolves the 3-tier color cascade for `module`:
    /// 1. Base palette swatches (`self.palette`, typically built via [`Self::from_theme_config`])
    /// 2. Global element overrides (`theme_config.global_override`)
    /// 3. Module-specific overrides (`theme_config.module_overrides[module]`)
    ///
    /// When `theme_config.contrast_guard_enabled` is `true`, automatically ensures foreground
    /// text, alert status (`warn`/`critical`), icon, and graph stroke colors meet WCAG 2.1
    /// contrast targets over the effective composited pill surface.
    pub fn resolve_module(
        &self,
        module: ModuleId,
        theme_config: &ThemeConfig,
        metric: Option<MetricThresholdInput>,
    ) -> ResolvedModuleColors {
        let merged = theme_config.module_overrides.get(&module).map_or_else(
            || theme_config.global_override.clone(),
            |module_ov| module_ov.merge_over(&theme_config.global_override),
        );

        let base_primary_swatch = module.primary_swatch();

        let warn_spec = merged.warn.unwrap_or(ColorSpec::Preset(PresetSwatch::Warn));
        let crit_spec = merged
            .critical
            .unwrap_or(ColorSpec::Preset(PresetSwatch::Critical));
        let mut warn = self.resolve(&warn_spec, None);
        let mut critical = self.resolve(&crit_spec, None);

        let pill_bg = self.resolve(
            &merged
                .pill_bg
                .unwrap_or(ColorSpec::Preset(PresetSwatch::Surface)),
            metric,
        );
        let pill_border = self.resolve(
            &merged
                .pill_border
                .unwrap_or(ColorSpec::Preset(PresetSwatch::Border)),
            metric,
        );

        let effective_bg = pill_bg.alpha_blend_over(self.theme.bg_base);

        let default_icon_spec = ColorSpec::Preset(base_primary_swatch);
        let default_primary_spec = ColorSpec::Preset(PresetSwatch::PrimaryText);
        let default_secondary_spec = ColorSpec::Preset(PresetSwatch::SecondaryText);
        let default_stroke_spec = ColorSpec::Preset(base_primary_swatch);

        let mut icon = self.resolve(merged.icon.as_ref().unwrap_or(&default_icon_spec), metric);
        let mut primary_text = self.resolve(
            merged
                .primary_text
                .as_ref()
                .unwrap_or(&default_primary_spec),
            metric,
        );
        let mut secondary_text = self.resolve(
            merged
                .secondary_text
                .as_ref()
                .unwrap_or(&default_secondary_spec),
            metric,
        );
        let mut graph_stroke = self.resolve(
            merged.graph_stroke.as_ref().unwrap_or(&default_stroke_spec),
            metric,
        );

        if theme_config.contrast_guard_enabled {
            let min_text_ratio = f64::from(theme_config.effective_min_contrast_ratio());
            let min_graphical_ratio = min_text_ratio.min(WCAG_LARGE_AA);

            primary_text = auto_adjust_contrast(primary_text, effective_bg, min_text_ratio);
            secondary_text =
                auto_adjust_contrast(secondary_text, effective_bg, min_text_ratio.min(WCAG_AA));
            icon = auto_adjust_contrast(icon, effective_bg, min_graphical_ratio);
            graph_stroke = auto_adjust_contrast(graph_stroke, effective_bg, min_graphical_ratio);
            warn = auto_adjust_contrast(warn, effective_bg, min_text_ratio);
            critical = auto_adjust_contrast(critical, effective_bg, min_text_ratio);
        }

        let graph_fill_alpha =
            merged.effective_graph_fill_alpha(theme_config.effective_default_graph_fill_alpha());

        let primary_contrast_ratio = contrast_ratio(primary_text, effective_bg);
        let primary_contrast_rating = ContrastRating::from_ratio(primary_contrast_ratio);

        ResolvedModuleColors {
            icon,
            primary_text,
            secondary_text,
            graph_stroke,
            graph_fill_alpha,
            pill_bg,
            pill_border,
            warn,
            critical,
            primary_contrast_ratio,
            primary_contrast_rating,
        }
    }
}

fn resolve_threshold_color(
    normal: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    mode: ThresholdMode,
    metric: Option<MetricThresholdInput>,
) -> Rgba8 {
    let Some(m) = metric else {
        return normal;
    };
    if !m.value.is_finite() || !m.warn.is_finite() || !m.critical.is_finite() {
        return normal;
    }

    let val = f64::from(m.value);
    let warn_th = f64::from(m.warn);
    let crit_th = f64::from(m.critical);
    let span = crit_th - warn_th;

    // Degenerate zero-width threshold band (`critical == warn`): step directly to critical.
    if span.abs() <= f64::EPSILON {
        return if val >= crit_th { critical } else { normal };
    }

    // Inverted low-is-bad metric (e.g. battery remaining % where warn = 20, critical = 10).
    if span < 0.0 {
        let low_span = warn_th - crit_th;
        return match mode {
            ThresholdMode::Step => {
                if val <= crit_th {
                    critical
                } else if val <= warn_th {
                    warn
                } else {
                    normal
                }
            }
            ThresholdMode::SmoothGradient => {
                if val <= crit_th {
                    return critical;
                }
                if val <= warn_th {
                    #[allow(clippy::cast_possible_truncation)]
                    let t = ((warn_th - val) / low_span) as f32;
                    return warn.lerp(critical, t);
                }

                let ramp_start = warn_th + low_span;
                if val >= ramp_start {
                    normal
                } else {
                    #[allow(clippy::cast_possible_truncation)]
                    let t = ((ramp_start - val) / low_span) as f32;
                    normal.lerp(warn, t)
                }
            }
        };
    }

    // Standard high-is-bad metric (e.g. CPU %, temperature °C where warn < critical).
    match mode {
        ThresholdMode::Step => {
            if val >= crit_th {
                critical
            } else if val >= warn_th {
                warn
            } else {
                normal
            }
        }
        ThresholdMode::SmoothGradient => {
            if val >= crit_th {
                return critical;
            }
            if val >= warn_th {
                #[allow(clippy::cast_possible_truncation)]
                let t = ((val - warn_th) / span) as f32;
                return warn.lerp(critical, t);
            }

            let ramp_start = if warn_th > 0.0 {
                (warn_th - span).max(0.0)
            } else {
                warn_th - span
            };
            let ramp_width = warn_th - ramp_start;

            if val <= ramp_start || ramp_width <= f64::EPSILON {
                normal
            } else {
                #[allow(clippy::cast_possible_truncation)]
                let t = ((val - ramp_start) / ramp_width) as f32;
                normal.lerp(warn, t)
            }
        }
    }
}

fn pick_closest_lightness(
    h: f32,
    s: f32,
    l: f32,
    alpha_u8: u8,
    bg: Rgba8,
    target: f64,
) -> Option<Rgba8> {
    let lighter = search_lightness_direction(h, s, l, 1.0, alpha_u8, bg, target);
    let darker = search_lightness_direction(h, s, l, 0.0, alpha_u8, bg, target);
    match (lighter, darker) {
        (Some((c_light, l_light)), Some((c_dark, l_dark))) => {
            if (l_light - l).abs() <= (l - l_dark).abs() {
                Some(c_light)
            } else {
                Some(c_dark)
            }
        }
        (Some((c, _)), None) | (None, Some((c, _))) => Some(c),
        (None, None) => None,
    }
}

fn raise_alpha_minimally(base: Rgba8, start_alpha: u8, bg: Rgba8, target: f64) -> Rgba8 {
    let mut lo = start_alpha;
    let mut hi = 255_u8;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if contrast_ratio(base.with_alpha(mid), bg) >= target {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    base.with_alpha(hi)
}

fn search_lightness_direction(
    h: f32,
    s: f32,
    start_l: f32,
    end_l: f32,
    alpha_u8: u8,
    bg: Rgba8,
    min_ratio: f64,
) -> Option<(Rgba8, f32)> {
    let alpha_f = f32::from(alpha_u8) / 255.0;
    let extreme = Rgba8::from_hsla(h, s, end_l, alpha_f).with_alpha(alpha_u8);
    if contrast_ratio(extreme, bg) < min_ratio {
        return None;
    }

    let mut bad_l = start_l;
    let mut good_l = end_l;
    let mut best_color = extreme;
    let mut best_l = end_l;

    // 24 iterations yields ~6e-8 precision, well below 8-bit quantization step (1/255 ≈ 0.0039).
    for _ in 0..24 {
        let mid_l = f32::midpoint(bad_l, good_l);
        let cand = Rgba8::from_hsla(h, s, mid_l, alpha_f).with_alpha(alpha_u8);
        if contrast_ratio(cand, bg) >= min_ratio {
            good_l = mid_l;
            best_color = cand;
            best_l = mid_l;
        } else {
            bad_l = mid_l;
        }
    }

    // Verify 8-bit quantized result strictly meets min_ratio.
    if contrast_ratio(best_color, bg) >= min_ratio {
        Some((best_color, best_l))
    } else {
        Some((extreme, end_l))
    }
}

fn linearize_srgb_channel(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn hex_nibble(ch: char) -> Option<u8> {
    match ch {
        '0'..='9' => Some((ch as u8) - b'0'),
        'a'..='f' => Some((ch as u8) - b'a' + 10),
        'A'..='F' => Some((ch as u8) - b'A' + 10),
        _ => None,
    }
}

fn clamp_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn unit_f32_to_u8(v: f32) -> u8 {
    let scaled = (clamp_unit(v) * 255.0).round();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        scaled.clamp(0.0, 255.0) as u8
    }
}

fn normalize_hue_deg(h: f32) -> f32 {
    if h.is_finite() {
        let wrapped = h.rem_euclid(360.0);
        if wrapped >= 360.0 { 0.0 } else { wrapped }
    } else {
        0.0
    }
}

fn compute_hue_deg(r: f32, g: f32, b: f32, max: f32, delta: f32) -> f32 {
    if delta <= f32::EPSILON {
        return 0.0;
    }
    let raw = if (max - r).abs() <= f32::EPSILON {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= f32::EPSILON {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    normalize_hue_deg(raw)
}

fn hue_sector_rgb(h: f32, c: f32, x: f32) -> (f32, f32, f32) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let sector = (h / 60.0).floor() as u32 % 6;
    match sector {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    }
}

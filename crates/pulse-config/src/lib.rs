// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Configuration schema and shared application identity constants for Pulse.
//!
//! This crate intentionally has zero GUI / `libcosmic` dependencies, depending
//! strictly on `cosmic-config`, `serde`, and `ron`.

use cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic_config::{Config, CosmicConfigEntry};
use serde::{Deserialize, Serialize};

/// Canonical reverse-DNS COSMIC application ID for Pulse (single shared constant).
pub const APP_ID: &str = "io.github.fernandox7.CosmicExtAppletPulse";

/// Current `cosmic-config` schema version.
pub const CONFIG_VERSION: u64 = 1;

/// Default telemetry polling interval in milliseconds.
pub const DEFAULT_POLL_INTERVAL_MS: u64 = 2_000;

/// Minimum allowed telemetry polling interval in milliseconds.
pub const MIN_POLL_INTERVAL_MS: u64 = 500;

/// Maximum allowed telemetry polling interval in milliseconds.
pub const MAX_POLL_INTERVAL_MS: u64 = 60_000;

/// Display unit for temperature readings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemperatureUnit {
    /// Degrees Celsius (`°C`).
    #[default]
    Celsius,
    /// Degrees Fahrenheit (`°F`).
    Fahrenheit,
}

impl TemperatureUnit {
    /// Converts a Celsius reading into the selected unit and formats it cleanly.
    pub fn format_celsius(self, celsius: f32) -> String {
        match self {
            Self::Celsius => format!("{celsius:.1} °C"),
            Self::Fahrenheit => {
                let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
                format!("{fahrenheit:.1} °F")
            }
        }
    }
}

/// Persisted user configuration for Pulse stored via `cosmic-config`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, CosmicConfigEntry)]
#[version = 1]
pub struct PulseConfig {
    /// Telemetry polling interval in milliseconds (clamped to `[500, 60_000]`).
    pub poll_interval_ms: u64,
    /// Preferred temperature display unit.
    pub temperature_unit: TemperatureUnit,
    /// Whether to display CPU telemetry.
    pub show_cpu: bool,
    /// Whether to display memory telemetry.
    pub show_memory: bool,
    /// Whether to display temperature sensors.
    pub show_temperature: bool,
}

impl Default for PulseConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: DEFAULT_POLL_INTERVAL_MS,
            temperature_unit: TemperatureUnit::Celsius,
            show_cpu: true,
            show_memory: true,
            show_temperature: true,
        }
    }
}

impl PulseConfig {
    /// Returns the polling interval clamped to safe operational bounds.
    pub fn effective_poll_interval_ms(&self) -> u64 {
        self.poll_interval_ms
            .clamp(MIN_POLL_INTERVAL_MS, MAX_POLL_INTERVAL_MS)
    }

    /// Loads configuration from `cosmic-config`, falling back to defaults on error.
    pub fn load() -> Self {
        Config::new(APP_ID, CONFIG_VERSION)
            .ok()
            .map_or_else(Self::default, |handler| {
                Self::get_entry(&handler).unwrap_or_else(|(_errs, partial)| partial)
            })
    }

    /// Serializes this configuration as RON text.
    pub fn to_ron_string(&self) -> Result<String, ron::Error> {
        ron::to_string(self)
    }

    /// Deserializes configuration from RON text.
    pub fn from_ron_str(input: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_id_matches_store_safe_identifier() {
        assert_eq!(APP_ID, "io.github.fernandox7.CosmicExtAppletPulse");
        assert_eq!(PulseConfig::VERSION, CONFIG_VERSION);
    }

    #[test]
    fn clamps_poll_interval() {
        let low = PulseConfig {
            poll_interval_ms: 10,
            ..PulseConfig::default()
        };
        assert_eq!(low.effective_poll_interval_ms(), MIN_POLL_INTERVAL_MS);

        let high = PulseConfig {
            poll_interval_ms: 999_999,
            ..PulseConfig::default()
        };
        assert_eq!(high.effective_poll_interval_ms(), MAX_POLL_INTERVAL_MS);
    }

    #[test]
    fn formats_temperatures() {
        assert_eq!(TemperatureUnit::Celsius.format_celsius(42.5), "42.5 °C");
        assert_eq!(TemperatureUnit::Fahrenheit.format_celsius(0.0), "32.0 °F");
        assert_eq!(
            TemperatureUnit::Fahrenheit.format_celsius(100.0),
            "212.0 °F"
        );
    }

    #[test]
    fn ron_round_trip() {
        let cfg = PulseConfig {
            poll_interval_ms: 1_500,
            temperature_unit: TemperatureUnit::Fahrenheit,
            show_cpu: true,
            show_memory: false,
            show_temperature: true,
        };
        let encoded = cfg.to_ron_string().expect("config should encode as RON");
        let decoded = PulseConfig::from_ron_str(&encoded).expect("config should decode from RON");
        assert_eq!(cfg, decoded);
    }
}

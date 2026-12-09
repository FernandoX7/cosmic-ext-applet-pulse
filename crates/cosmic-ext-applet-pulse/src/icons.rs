// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Clean-room original monochrome symbolic SVG icons (16×16 viewBox) for Pulse.
//!
//! All icons use `.symbolic(true)` so COSMIC and `ColorResolver` tint them cleanly
//! across light, dark, high-contrast, and custom palettes.

use std::sync::LazyLock;

use cosmic::widget;

/// Embedded Pulse brand symbolic icon shared with the hicolor icon install path.
const PULSE_SVG: &[u8] = include_bytes!(
    "../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg"
);

/// Clean-room 16×16 CPU die + pins symbolic SVG.
const CPU_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="4.25" y="4.25" width="7.5" height="7.5" rx="1.4" stroke="#232323" stroke-width="1.4"/>
  <rect x="6.5" y="6.5" width="3" height="3" rx="0.5" fill="#232323"/>
  <path d="M6.25 1.8V4.25M9.75 1.8V4.25M6.25 11.75V14.2M9.75 11.75V14.2M1.8 6.25H4.25M1.8 9.75H4.25M11.75 6.25H14.2M11.75 9.75H14.2" stroke="#232323" stroke-width="1.35" stroke-linecap="round"/>
</svg>"##;

/// Clean-room 16×16 GPU board + fan shroud symbolic SVG.
const GPU_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="2" y="3.75" width="12" height="7.5" rx="1.5" stroke="#232323" stroke-width="1.4"/>
  <circle cx="6.25" cy="7.5" r="2" stroke="#232323" stroke-width="1.25"/>
  <path d="M10.5 6.25H12.25M10.5 8.75H12.25M4.5 11.25V13.25H9.5V11.25" stroke="#232323" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

/// Clean-room 16×16 RAM DIMM module symbolic SVG.
const MEMORY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="1.75" y="4" width="12.5" height="6.75" rx="1.2" stroke="#232323" stroke-width="1.4"/>
  <rect x="3.75" y="6" width="2" height="2.75" rx="0.35" fill="#232323"/>
  <rect x="7" y="6" width="2" height="2.75" rx="0.35" fill="#232323"/>
  <rect x="10.25" y="6" width="2" height="2.75" rx="0.35" fill="#232323"/>
  <path d="M4 10.75V12.75M6.5 10.75V12.75M9.5 10.75V12.75M12 10.75V12.75" stroke="#232323" stroke-width="1.3" stroke-linecap="round"/>
</svg>"##;

/// Clean-room 16×16 three-blade cooling fan symbolic SVG.
const FAN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <circle cx="8" cy="8" r="6" stroke="#232323" stroke-width="1.35"/>
  <circle cx="8" cy="8" r="1.4" fill="#232323"/>
  <path d="M8 6.6C8 4.4 9.5 3.3 10.7 4.2M9.2 8.7C11.1 9.8 11.3 11.6 9.8 12.2M6.8 8.7C4.9 9.8 3.7 8.4 4.4 7.0" stroke="#232323" stroke-width="1.35" stroke-linecap="round"/>
</svg>"##;

/// Clean-room 16×16 thermometer sensor symbolic SVG.
const THERMAL_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <path d="M6.5 3.25A1.5 1.5 0 0 1 9.5 3.25V8.6A2.75 2.75 0 1 1 6.5 8.6V3.25Z" stroke="#232323" stroke-width="1.35" stroke-linejoin="round"/>
  <circle cx="8" cy="11.2" r="1.3" fill="#232323"/>
  <path d="M8 6.2V10.5" stroke="#232323" stroke-width="1.3" stroke-linecap="round"/>
</svg>"##;

/// Clean-room 16×16 SSD/drive symbolic SVG.
const STORAGE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="2.25" y="3.5" width="11.5" height="9" rx="1.6" stroke="#232323" stroke-width="1.4"/>
  <path d="M2.5 9.5H13.5" stroke="#232323" stroke-width="1.25"/>
  <circle cx="11.25" cy="11" r="0.85" fill="#232323"/>
  <path d="M4.75 6.5H8.75" stroke="#232323" stroke-width="1.3" stroke-linecap="round"/>
</svg>"##;

/// Clean-room 16×16 dual down/up network transfer symbolic SVG.
const NETWORK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <path d="M5.25 2.5V12.5M2.75 10L5.25 12.75L7.75 10" stroke="#232323" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M10.75 13.5V3.5M8.25 6L10.75 3.25L13.25 6" stroke="#232323" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

/// Clean-room 16×16 battery pack symbolic SVG.
const BATTERY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="1.75" y="4.5" width="10.75" height="7" rx="1.4" stroke="#232323" stroke-width="1.4"/>
  <path d="M14 6.75V9.25" stroke="#232323" stroke-width="1.6" stroke-linecap="round"/>
  <rect x="3.75" y="6.5" width="5.5" height="3" rx="0.5" fill="#232323"/>
</svg>"##;

/// Clean-room 16×16 charging battery symbolic SVG.
const BATTERY_CHARGING_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none">
  <rect x="1.75" y="4.5" width="10.75" height="7" rx="1.4" stroke="#232323" stroke-width="1.4"/>
  <path d="M14 6.75V9.25" stroke="#232323" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M7.6 5.8L5.6 8.2H7.4L6.7 10.2L8.9 7.8H7.1L7.6 5.8Z" fill="#232323"/>
</svg>"##;

/// Semantic symbolic icon kind used across the Pulse top bar and popup shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PulseIcon {
    Pulse,
    Cpu,
    Gpu,
    Memory,
    Fan,
    Thermal,
    Storage,
    Network,
    Battery,
    BatteryCharging,
}

static HANDLE_PULSE: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(PULSE_SVG).symbolic(true));
static HANDLE_CPU: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(CPU_SVG).symbolic(true));
static HANDLE_GPU: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(GPU_SVG).symbolic(true));
static HANDLE_MEMORY: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(MEMORY_SVG).symbolic(true));
static HANDLE_FAN: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(FAN_SVG).symbolic(true));
static HANDLE_THERMAL: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(THERMAL_SVG).symbolic(true));
static HANDLE_STORAGE: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(STORAGE_SVG).symbolic(true));
static HANDLE_NETWORK: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(NETWORK_SVG).symbolic(true));
static HANDLE_BATTERY: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(BATTERY_SVG).symbolic(true));
static HANDLE_BATTERY_CHARGING: LazyLock<widget::icon::Handle> =
    LazyLock::new(|| widget::icon::from_svg_bytes(BATTERY_CHARGING_SVG).symbolic(true));

impl PulseIcon {
    /// Returns a cloned cached symbolic [`widget::icon::Handle`].
    pub(crate) fn handle(self) -> widget::icon::Handle {
        match self {
            Self::Pulse => HANDLE_PULSE.clone(),
            Self::Cpu => HANDLE_CPU.clone(),
            Self::Gpu => HANDLE_GPU.clone(),
            Self::Memory => HANDLE_MEMORY.clone(),
            Self::Fan => HANDLE_FAN.clone(),
            Self::Thermal => HANDLE_THERMAL.clone(),
            Self::Storage => HANDLE_STORAGE.clone(),
            Self::Network => HANDLE_NETWORK.clone(),
            Self::Battery => HANDLE_BATTERY.clone(),
            Self::BatteryCharging => HANDLE_BATTERY_CHARGING.clone(),
        }
    }
}

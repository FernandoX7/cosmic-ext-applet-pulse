// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Inline Settings & Customization Studio shell, shared state, context, and message contracts.

pub(crate) mod alerts;
pub(crate) mod colors;
pub(crate) mod general;
pub(crate) mod sensors;
pub(crate) mod top_bar;

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::canvas;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    AlertThreshold, ClickBehavior, FontScale, LayoutPreset, ModuleId, NetUnit, PaletteId,
    PillContainerStyle, PulseConfig, Rgba8, SizeStandard, TempUnit, ThemeBundleFormat,
    ThemeContext, ThresholdMode, TopBarFitPlan, TopBarItem,
};
use pulse_telemetry::{HistoryPoint, SystemSnapshot};

use crate::fl;
use crate::model::PanelFrame;
use crate::views::tabs::tab_scroll;
use crate::widgets::color_studio::{ColorElement, ColorStudioState, ColorTarget, ThresholdStop};

/// Section tabs inside the inline Settings & Customization Studio (`TabId::Settings`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum SettingsTab {
    #[default]
    TopBar,
    Colors,
    Sensors,
    Alerts,
    General,
}

impl SettingsTab {
    /// All 5 Settings Studio sub-tabs in presentation order.
    pub(crate) const ALL: [Self; 5] = [
        Self::TopBar,
        Self::Colors,
        Self::Sensors,
        Self::Alerts,
        Self::General,
    ];

    /// Short single-line label for the segmented section bar inside the `416 px` inner width.
    pub(crate) fn label(self) -> String {
        match self {
            Self::TopBar => fl!("settings-tab-top-bar"),
            Self::Colors => fl!("settings-tab-colors"),
            Self::Sensors => fl!("settings-tab-sensors"),
            Self::Alerts => fl!("settings-tab-alerts"),
            Self::General => fl!("settings-tab-general"),
        }
    }

    /// Screen-reader description for activating this Settings sub-tab.
    pub(crate) fn a11y_description(self) -> String {
        match self {
            Self::TopBar => fl!("settings-tab-top-bar-desc"),
            Self::Colors => fl!("settings-tab-colors-desc"),
            Self::Sensors => fl!("settings-tab-sensors-desc"),
            Self::Alerts => fl!("settings-tab-alerts-desc"),
            Self::General => fl!("settings-tab-general-desc"),
        }
    }
}

/// Target alert threshold rule edited by [`SettingsMessage::UpdateAlertRule`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum AlertRuleTarget {
    CpuUsage,
    CpuTemp,
    GpuUsage,
    GpuTemp,
    MemoryUsage,
    SwapUsage,
    DiskUsage,
    BatteryLow,
    Sensor(String),
}

/// Persistent-while-open UI state for the Settings & Customization Studio owned by `PulseApplet`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SettingsState {
    pub(crate) active_tab: SettingsTab,
    pub(crate) expanded_module_idx: Option<usize>,
    pub(crate) show_add_module_picker: bool,
    pub(crate) show_add_sensor_picker: bool,
    pub(crate) color_studio: ColorStudioState,
    pub(crate) sensor_search: String,
    pub(crate) editing_sensor_alias: Option<(String, String)>,
    pub(crate) selected_new_sensor_alert_key: Option<String>,
    pub(crate) alert_test_status: Option<Result<String, String>>,
    pub(crate) config_export_text: String,
    pub(crate) config_status: Option<Result<String, String>>,
    pub(crate) reset_confirm_armed: bool,
    pub(crate) sysmon_cmd_draft: String,
    /// Live top-bar space-budget fit plan synced from [`crate::applet::PulseApplet`].
    pub(crate) panel_fit: Option<TopBarFitPlan>,
}

impl SettingsState {
    /// Clears transient scratch buffers and status banners when the popover closes so closed-idle
    /// memory remains zero-leak.
    pub(crate) fn clear_transient_on_close(&mut self) {
        self.config_export_text.clear();
        self.config_export_text.shrink_to_fit();
        self.color_studio.bundle_io_text.clear();
        self.color_studio.bundle_io_text.shrink_to_fit();
        self.color_studio.bundle_status = None;
        self.alert_test_status = None;
        self.config_status = None;
        self.editing_sensor_alias = None;
        self.reset_confirm_armed = false;
    }
}

/// Read-only view context passed into the Settings & Customization Studio and its 5 sub-tabs.
pub(crate) struct SettingsContext<'a> {
    pub(crate) config: &'a PulseConfig,
    pub(crate) snapshot: Option<&'a SystemSnapshot>,
    #[allow(dead_code)]
    pub(crate) history_60s: &'a [HistoryPoint],
    pub(crate) panel_frame: &'a PanelFrame,
    pub(crate) visual_caches: &'a [canvas::Cache],
    pub(crate) panel_theme_ctx: ThemeContext,
    pub(crate) popup_theme_ctx: ThemeContext,
    pub(crate) state: &'a SettingsState,
    pub(crate) in_flatpak: bool,
}

impl<'a> SettingsContext<'a> {
    /// Returns the live top-bar space-budget fit plan synced from [`crate::applet::PulseApplet`],
    /// if available.
    #[allow(dead_code)]
    pub(crate) fn panel_fit(&self) -> Option<&'a TopBarFitPlan> {
        self.state.panel_fit.as_ref()
    }
}

/// Complete message contract for the inline Settings & Customization Studio.
#[derive(Debug, Clone)]
pub(crate) enum SettingsMessage {
    // Navigation & Persistence
    SelectSection(SettingsTab),
    DebouncedSaveTick(u64),
    ClipboardCopied(String),
    ClipboardReadForThemeBundle(Option<String>),
    ClipboardReadForHex(Option<String>),

    // Top-Bar Composer (settings/top_bar.rs)
    ApplyPreset(LayoutPreset),
    MoveItemUp(usize),
    MoveItemDown(usize),
    ToggleItemEnabled(usize, bool),
    RemoveItem(usize),
    ToggleExpandItem(usize),
    ToggleAddModulePicker,
    ToggleAddSensorPicker,
    AddItem(TopBarItem),
    UpdateItem(usize, TopBarItem),
    SetContainerStyle(PillContainerStyle),
    SetPillRadius(f32),
    SetPillPadding(u16),
    SetFontScale(FontScale),
    SetClickBehavior(ClickBehavior),

    // Color & Hex Studio (settings/colors.rs + widgets/color_studio.rs)
    SelectPalette(PaletteId),
    ToggleExpandModuleColors(Option<ModuleId>),
    SelectColorTarget(ColorTarget),
    #[allow(dead_code)]
    ApplyColorSpec(ColorTarget, pulse_config::ColorSpec),
    ApplyTargetColorToAll(ColorElement),
    ResetModuleColors(Option<ModuleId>),
    ResetAllColorsToPalette,
    SetEditorHsva(f32, f32, f32, f32),
    SetEditorHexInput(String),
    CommitEditorHex,
    PickSwatch(Rgba8),
    CopyEditorHex,
    PasteEditorHex,
    ToggleThresholdEditor(bool),
    SelectThresholdStop(ThresholdStop),
    SetThresholdMode(ThresholdMode),
    SetGraphFillAlpha(Option<ModuleId>, f32),
    ToggleContrastGuard(bool),
    SetMinContrastRatio(f32),
    AutoAdjustCurrentColor,
    SetThemeBundleName(String),
    SetThemeBundleFormat(ThemeBundleFormat),
    SetThemeBundleText(String),
    ExportThemeBundle,
    CopyThemeBundle,
    PasteThemeBundle,
    ImportThemeBundle,

    // Sensors (settings/sensors.rs)
    SetSensorSearch(String),
    BeginEditSensorAlias(String, String),
    UpdateSensorAliasDraft(String),
    CommitSensorAlias,
    ClearSensorAlias(String),
    ToggleSensorHidden(String),
    TogglePinSensor {
        sensor_key: String,
        label: String,
    },
    ToggleNicHidden(String),
    ToggleShowVirtualNics(bool),
    ToggleShowVpnNics(bool),
    ToggleRtd3SleepGuard(bool),
    ToggleGpuFdinfo(bool),

    // Alerts (settings/alerts.rs)
    ToggleDesktopNotifications(bool),
    SetAlertCooldownSecs(u64),
    UpdateAlertRule(AlertRuleTarget, AlertThreshold),
    SelectNewSensorAlertKey(Option<String>),
    RemoveSensorAlertRule(String),
    SendTestAlert,
    AlertDispatchFinished(Result<String, String>),

    // General (settings/general.rs)
    SetClosedPollMs(u64),
    SetOpenPollMs(u64),
    SetSmartCacheSecs(u64),
    SetTempUnit(TempUnit),
    SetSizeStandard(SizeStandard),
    SetNetUnit(NetUnit),
    SetSystemMonitorDraft(String),
    CommitSystemMonitorCommand,
    ExportFullConfig,
    CopyFullConfig,
    ArmResetDefaults(bool),
    ConfirmResetDefaults,
}

/// Renders the inline Settings & Customization Studio shell (`Top Bar | Colors | Sensors | Alerts | General`)
/// with its active section wrapped cleanly inside `tab_scroll` (`500 px` max height, `416 px` inner width).
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let section_bar = render_section_bar(ctx.state.active_tab);
    let active_section = match ctx.state.active_tab {
        SettingsTab::TopBar => top_bar::view(ctx),
        SettingsTab::Colors => colors::view(ctx),
        SettingsTab::Sensors => sensors::view(ctx),
        SettingsTab::Alerts => alerts::view(ctx),
        SettingsTab::General => general::view(ctx),
    };

    widget::column::with_capacity(2)
        .spacing(8)
        .width(Length::Fill)
        .push(section_bar)
        .push(tab_scroll(active_section))
        .into()
}

fn render_section_bar<'a>(active: SettingsTab) -> Element<'a, SettingsMessage> {
    let mut row = widget::row::with_capacity(SettingsTab::ALL.len())
        .align_y(Alignment::Center)
        .spacing(2)
        .width(Length::Fill);

    for tab in SettingsTab::ALL {
        let is_active = tab == active;
        let label = tab.label();
        let label_widget = widget::text::caption(label.clone())
            .size(11.0)
            .font(if is_active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None);

        let btn = widget::button::custom(
            widget::container(label_widget)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .name(label.clone())
        .description(if is_active {
            fl!("settings-tab-selected-desc", section = label)
        } else {
            tab.a11y_description()
        })
        .selected(is_active)
        .width(Length::FillPortion(1))
        .padding(Padding::from([5, 2]))
        .on_press(SettingsMessage::SelectSection(tab))
        .class(section_tab_button_class(is_active));

        row = row.push(btn);
    }

    widget::container(row)
        .width(Length::Fill)
        .padding(Padding::from(2))
        .class(theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            let bg_layer = cosmic.background(theme.transparent);
            let base = Color::from(bg_layer.component.base);
            let fill = if theme.transparent {
                Color {
                    a: base.a.min(0.45),
                    ..base
                }
            } else {
                base.scale_alpha(0.65)
            };
            let border = if cosmic.is_high_contrast {
                Color::from(bg_layer.divider)
            } else {
                Color::from(bg_layer.divider).scale_alpha(0.45)
            };
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(fill)),
                text_color: Some(bg_layer.on.into()),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_s.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn section_tab_button_class(is_active: bool) -> theme::Button {
    let make_style = move |focused: bool, theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let bg_layer = cosmic.background(theme.transparent);
        let comp = &bg_layer.component;

        let mut s = widget::button::Style::new();
        s.border_radius = cosmic.corner_radii.radius_xs.into();
        if is_active {
            s.background = Some(Background::Color(cosmic.accent.base.into()));
            s.text_color = Some(cosmic.accent.on.into());
            s.border_width = if focused { 1.5 } else { 0.0 };
            s.border_color = Color::from(cosmic.accent.on);
        } else {
            s.background = if pressed {
                Some(Background::Color(comp.pressed.into()))
            } else if hovered {
                Some(Background::Color(comp.hover.into()))
            } else {
                None
            };
            let text = if hovered || pressed {
                Color::from(comp.on)
            } else {
                Color::from(bg_layer.on)
            };
            s.text_color = Some(text);
            s.border_width = if focused { 1.5 } else { 0.0 };
            s.border_color = Color::from(cosmic.accent.base);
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
    use super::*;

    #[test]
    fn settings_studio_shell_renders_all_five_sections_and_fits_416px_bar() {
        assert_eq!(SettingsTab::ALL.len(), 5);
        let available_px = 416.0_f32 - 4.0 - 4.0 * 2.0;
        let slot_px = available_px / 5.0;
        for tab in SettingsTab::ALL {
            #[allow(clippy::cast_precision_loss)]
            let min_required = (tab.label().chars().count() as f32) * 6.5 + 4.0;
            assert!(
                slot_px >= min_required,
                "section {:?} slot {slot_px:.1}px < min {min_required:.1}px",
                tab.label()
            );
        }

        let cfg = PulseConfig::default();
        let panel_frame = PanelFrame::default();
        let sample_fit = cfg.top_bar.fit_to_budget(
            &cfg.units,
            540.0,
            pulse_config::PanelOrientation::Horizontal,
        );
        for tab in SettingsTab::ALL {
            let state = SettingsState {
                active_tab: tab,
                panel_fit: Some(sample_fit.clone()),
                ..SettingsState::default()
            };
            let ctx = SettingsContext {
                config: &cfg,
                snapshot: None,
                history_60s: &[],
                panel_frame: &panel_frame,
                visual_caches: &[],
                panel_theme_ctx: ThemeContext::cosmic_dark(),
                popup_theme_ctx: ThemeContext::cosmic_dark(),
                state: &state,
                in_flatpak: false,
            };
            assert_eq!(ctx.panel_fit(), Some(&sample_fit));
            let _el = view(&ctx);
        }
    }
}

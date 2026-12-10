// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Inline Settings & Customization Studio reducers for [`PulseApplet`]:
//! top-bar composer, 3-tier RGBA/WCAG Color Studio, sensor/NIC visibility, alerts, and general.

use cosmic::app::Task;
use pulse_config::{
    AlertThreshold, MAX_ALERT_COOLDOWN_SECS, MAX_CONFIG_CONTRAST_RATIO, MAX_PILL_PADDING,
    MAX_PILL_RADIUS, MAX_POLL_MS, MAX_SMART_CACHE_SECS, MIN_ALERT_COOLDOWN_SECS,
    MIN_CONFIG_CONTRAST_RATIO, MIN_POLL_MS, MIN_SMART_CACHE_SECS, PulseConfig, WCAG_AA,
};

use crate::alerts::{build_test_alert_event, dispatch_alert_dbus};
use crate::fl;
use crate::views::settings::{AlertRuleTarget, SettingsMessage, SettingsTab};
use crate::widgets::color_studio::{
    ColorElement, apply_graph_fill_alpha_to_all, apply_target_color_to_all, auto_fix_contrast,
    effective_panel_surface, export_theme_text, import_theme_text, read_graph_fill_alpha,
    reset_all_colors_to_palette, reset_module_colors, write_graph_fill_alpha,
    write_target_override_spec,
};

use super::super::{Message, PulseApplet};
use super::PersistMode;

impl PulseApplet {
    #[allow(clippy::too_many_lines)]
    pub(super) fn handle_settings_message(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            // Navigation, Persistence & Clipboard
            SettingsMessage::SelectSection(tab) => {
                if self.settings_ui.active_tab != tab {
                    self.settings_ui.active_tab = tab;
                    self.sync_schedule(true);
                }
                Task::none()
            }
            SettingsMessage::DebouncedSaveTick(seq) => {
                if self.config_dirty && seq == self.config_save_seq {
                    self.persist_config_now();
                }
                Task::none()
            }
            SettingsMessage::ClipboardCopied(status) => {
                match self.settings_ui.active_tab {
                    SettingsTab::Colors => {
                        self.settings_ui.color_studio.bundle_status = Some(Ok(status));
                    }
                    _ => {
                        self.settings_ui.config_status = Some(Ok(status));
                    }
                }
                Task::none()
            }
            SettingsMessage::ClipboardReadForThemeBundle(opt_text) => {
                match opt_text {
                    Some(text) if !text.trim().is_empty() => {
                        self.settings_ui.color_studio.bundle_io_text = text;
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-pasted-theme-bundle")));
                    }
                    _ => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(fl!("applet-clipboard-empty")));
                    }
                }
                Task::none()
            }
            SettingsMessage::ClipboardReadForHex(opt_text) => {
                let Some(raw) = opt_text else {
                    self.settings_ui.color_studio.hex_error = Some(fl!("applet-clipboard-empty"));
                    return Task::none();
                };
                self.commit_color_studio_hex(&raw)
            }

            // Top-Bar Composer
            msg @ (SettingsMessage::ApplyPreset(_)
            | SettingsMessage::MoveItemUp(_)
            | SettingsMessage::MoveItemDown(_)
            | SettingsMessage::ToggleItemEnabled(..)
            | SettingsMessage::RemoveItem(_)
            | SettingsMessage::ToggleExpandItem(_)
            | SettingsMessage::ToggleAddModulePicker
            | SettingsMessage::ToggleAddSensorPicker
            | SettingsMessage::AddItem(_)
            | SettingsMessage::UpdateItem(..)
            | SettingsMessage::SetContainerStyle(_)
            | SettingsMessage::SetPillRadius(_)
            | SettingsMessage::SetPillPadding(_)
            | SettingsMessage::SetFontScale(_)
            | SettingsMessage::SetClickBehavior(_)) => self.handle_top_bar_settings(msg),

            // Color & Hex Studio
            msg @ (SettingsMessage::SelectPalette(_)
            | SettingsMessage::ToggleExpandModuleColors(_)
            | SettingsMessage::SelectColorTarget(_)
            | SettingsMessage::ApplyColorSpec(..)
            | SettingsMessage::ApplyTargetColorToAll(_)
            | SettingsMessage::ResetModuleColors(_)
            | SettingsMessage::ResetAllColorsToPalette
            | SettingsMessage::SetEditorHsva(..)
            | SettingsMessage::SetEditorHexInput(_)
            | SettingsMessage::CommitEditorHex
            | SettingsMessage::PickSwatch(_)
            | SettingsMessage::CopyEditorHex
            | SettingsMessage::PasteEditorHex
            | SettingsMessage::ToggleThresholdEditor(_)
            | SettingsMessage::SelectThresholdStop(_)
            | SettingsMessage::SetThresholdMode(_)
            | SettingsMessage::SetGraphFillAlpha(..)
            | SettingsMessage::ToggleContrastGuard(_)
            | SettingsMessage::SetMinContrastRatio(_)
            | SettingsMessage::AutoAdjustCurrentColor
            | SettingsMessage::SetThemeBundleName(_)
            | SettingsMessage::SetThemeBundleFormat(_)
            | SettingsMessage::SetThemeBundleText(_)
            | SettingsMessage::ExportThemeBundle
            | SettingsMessage::CopyThemeBundle
            | SettingsMessage::PasteThemeBundle
            | SettingsMessage::ImportThemeBundle) => self.handle_color_settings(msg),

            // Sensors, NICs & GPU Controls
            msg @ (SettingsMessage::SetSensorSearch(_)
            | SettingsMessage::BeginEditSensorAlias(..)
            | SettingsMessage::UpdateSensorAliasDraft(_)
            | SettingsMessage::CommitSensorAlias
            | SettingsMessage::ClearSensorAlias(_)
            | SettingsMessage::ToggleSensorHidden(_)
            | SettingsMessage::TogglePinSensor { .. }
            | SettingsMessage::ToggleNicHidden(_)
            | SettingsMessage::ToggleShowVirtualNics(_)
            | SettingsMessage::ToggleShowVpnNics(_)
            | SettingsMessage::ToggleRtd3SleepGuard(_)
            | SettingsMessage::ToggleGpuFdinfo(_)) => self.handle_sensor_settings(msg),

            // Alerts
            msg @ (SettingsMessage::ToggleDesktopNotifications(_)
            | SettingsMessage::SetAlertCooldownSecs(_)
            | SettingsMessage::UpdateAlertRule(..)
            | SettingsMessage::SelectNewSensorAlertKey(_)
            | SettingsMessage::RemoveSensorAlertRule(_)
            | SettingsMessage::SendTestAlert
            | SettingsMessage::AlertDispatchFinished(_)) => self.handle_alert_settings(msg),

            // General
            msg @ (SettingsMessage::SetClosedPollMs(_)
            | SettingsMessage::SetOpenPollMs(_)
            | SettingsMessage::SetSmartCacheSecs(_)
            | SettingsMessage::SetTempUnit(_)
            | SettingsMessage::SetSizeStandard(_)
            | SettingsMessage::SetNetUnit(_)
            | SettingsMessage::SetSystemMonitorDraft(_)
            | SettingsMessage::CommitSystemMonitorCommand
            | SettingsMessage::ExportFullConfig
            | SettingsMessage::CopyFullConfig
            | SettingsMessage::ArmResetDefaults(_)
            | SettingsMessage::ConfirmResetDefaults) => self.handle_general_settings(msg),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn handle_top_bar_settings(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            SettingsMessage::ApplyPreset(preset) => {
                self.settings_ui.expanded_module_idx = None;
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.apply_preset(preset);
                })
            }
            SettingsMessage::MoveItemUp(idx) => {
                if idx == 0 || idx >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = Some(idx - 1);
                } else if self.settings_ui.expanded_module_idx == Some(idx - 1) {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx > 0 && idx < cfg.top_bar.items.len() {
                        cfg.top_bar.items.swap(idx - 1, idx);
                    }
                })
            }
            SettingsMessage::MoveItemDown(idx) => {
                if idx + 1 >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = Some(idx + 1);
                } else if self.settings_ui.expanded_module_idx == Some(idx + 1) {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx + 1 < cfg.top_bar.items.len() {
                        cfg.top_bar.items.swap(idx, idx + 1);
                    }
                })
            }
            SettingsMessage::ToggleItemEnabled(idx, enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if let Some(item) = cfg.top_bar.items.get_mut(idx) {
                        item.set_enabled(enabled);
                    }
                })
            }
            SettingsMessage::RemoveItem(idx) => {
                if idx >= self.config.top_bar.items.len() {
                    return Task::none();
                }
                self.settings_ui.expanded_module_idx = match self.settings_ui.expanded_module_idx {
                    Some(exp) if exp == idx => None,
                    Some(exp) if exp > idx => Some(exp - 1),
                    other => other,
                };
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if idx < cfg.top_bar.items.len() {
                        cfg.top_bar.items.remove(idx);
                    }
                })
            }
            SettingsMessage::ToggleExpandItem(idx) => {
                if self.settings_ui.expanded_module_idx == Some(idx) {
                    self.settings_ui.expanded_module_idx = None;
                } else if idx < self.config.top_bar.items.len() {
                    self.settings_ui.expanded_module_idx = Some(idx);
                }
                Task::none()
            }
            SettingsMessage::ToggleAddModulePicker => {
                self.settings_ui.show_add_module_picker = !self.settings_ui.show_add_module_picker;
                Task::none()
            }
            SettingsMessage::ToggleAddSensorPicker => {
                self.settings_ui.show_add_sensor_picker = !self.settings_ui.show_add_sensor_picker;
                self.sync_schedule(true);
                Task::none()
            }
            SettingsMessage::AddItem(item) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.items.push(item);
                })
            }
            SettingsMessage::UpdateItem(idx, item) => {
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    if let Some(slot) = cfg.top_bar.items.get_mut(idx) {
                        *slot = item;
                    }
                })
            }
            SettingsMessage::SetContainerStyle(style) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.container_style = style;
                })
            }
            SettingsMessage::SetPillRadius(radius) => {
                let clamped = if radius.is_finite() {
                    radius.clamp(0.0, MAX_PILL_RADIUS)
                } else {
                    pulse_config::DEFAULT_PILL_RADIUS
                };
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.top_bar.pill_radius = clamped;
                })
            }
            SettingsMessage::SetPillPadding(pad) => {
                let clamped = pad.min(MAX_PILL_PADDING);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.top_bar.pill_padding = clamped;
                })
            }
            SettingsMessage::SetFontScale(scale) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.top_bar.font_scale = scale;
                })
            }
            SettingsMessage::SetClickBehavior(behavior) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.click_behavior = behavior;
                })
            }
            _ => unreachable!("non-top-bar SettingsMessage routed to handle_top_bar_settings"),
        }
    }

    fn commit_color_studio_hex(&mut self, raw: &str) -> Task<Message> {
        match self.settings_ui.color_studio.apply_hex_input(raw) {
            Ok(rgba) => {
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                    cfg.top_bar.record_recent_hex_color(rgba);
                })
            }
            Err(_) => Task::none(),
        }
    }

    fn export_theme_bundle_to_text(&self) -> Result<String, pulse_config::ThemeBundleError> {
        let default_name = fl!("applet-custom-theme-name");
        let name = if self.settings_ui.color_studio.bundle_name.trim().is_empty() {
            default_name.as_str()
        } else {
            self.settings_ui.color_studio.bundle_name.as_str()
        };
        export_theme_text(
            name,
            &self.config.theme,
            self.settings_ui.color_studio.bundle_format,
        )
    }

    #[allow(clippy::too_many_lines)]
    fn handle_color_settings(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            SettingsMessage::SelectPalette(palette) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.theme.palette = palette;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ToggleExpandModuleColors(opt_mod) => {
                self.settings_ui.color_studio.expanded_module = opt_mod;
                Task::none()
            }
            SettingsMessage::SelectColorTarget(target) => {
                self.settings_ui.color_studio.target = target;
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                Task::none()
            }
            SettingsMessage::ApplyColorSpec(target, spec) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                });
                if self.settings_ui.color_studio.target == target {
                    self.settings_ui
                        .color_studio
                        .sync_from_config(self.appearance.panel, &self.config.theme);
                }
                task
            }
            SettingsMessage::ApplyTargetColorToAll(el) => {
                let task = if el == ColorElement::GraphFill {
                    let alpha = read_graph_fill_alpha(
                        &self.config.theme,
                        self.settings_ui.color_studio.target.module(),
                    );
                    self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                        apply_graph_fill_alpha_to_all(&mut cfg.theme, alpha);
                    })
                } else {
                    let spec = self.settings_ui.color_studio.build_color_spec();
                    self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                        apply_target_color_to_all(&mut cfg.theme, el, spec);
                    })
                };
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ResetModuleColors(scope) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    reset_module_colors(&mut cfg.theme, scope);
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::ResetAllColorsToPalette => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    reset_all_colors_to_palette(&mut cfg.theme);
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::SetEditorHsva(h, s, v, a) => {
                let _rgba = self.settings_ui.color_studio.set_hsva(h, s, v, a);
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SetEditorHexInput(raw) => {
                self.settings_ui.color_studio.set_hex_input_live(raw);
                Task::none()
            }
            SettingsMessage::CommitEditorHex => {
                let raw = self.settings_ui.color_studio.hex_input.clone();
                self.commit_color_studio_hex(&raw)
            }
            SettingsMessage::PickSwatch(rgba) => {
                self.settings_ui.color_studio.set_active_rgba_for_stop(rgba);
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                    cfg.top_bar.record_recent_hex_color(rgba);
                })
            }
            SettingsMessage::CopyEditorHex => {
                let hex = self.settings_ui.color_studio.active_rgba.to_hex_string();
                let msg = fl!("applet-copied-hex", hex = hex.as_str());
                cosmic::iced::clipboard::write(hex).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(msg)),
                )))
            }
            SettingsMessage::PasteEditorHex => cosmic::iced::clipboard::read().map(|opt| {
                cosmic::Action::App(Message::Settings(SettingsMessage::ClipboardReadForHex(opt)))
            }),
            SettingsMessage::ToggleThresholdEditor(enabled) => {
                self.settings_ui.color_studio.set_threshold_editing(
                    enabled,
                    self.appearance.panel,
                    &self.config.theme,
                );
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SelectThresholdStop(stop) => {
                self.settings_ui.color_studio.select_threshold_stop(stop);
                Task::none()
            }
            SettingsMessage::SetThresholdMode(mode) => {
                self.settings_ui.color_studio.threshold_mode = mode;
                let target = self.settings_ui.color_studio.target;
                if !self.settings_ui.color_studio.threshold_editing
                    || target.element() == ColorElement::GraphFill
                {
                    return Task::none();
                }
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                })
            }
            SettingsMessage::SetGraphFillAlpha(scope, alpha) => {
                let task = self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    write_graph_fill_alpha(&mut cfg.theme, scope, alpha);
                });
                if self.settings_ui.color_studio.target.element() == ColorElement::GraphFill
                    && self.settings_ui.color_studio.target.module() == scope
                {
                    self.settings_ui
                        .color_studio
                        .sync_from_config(self.appearance.panel, &self.config.theme);
                }
                task
            }
            SettingsMessage::ToggleContrastGuard(enabled) => {
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.theme.contrast_guard_enabled = enabled;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::SetMinContrastRatio(ratio) => {
                #[allow(clippy::cast_possible_truncation)]
                let fallback = WCAG_AA as f32;
                let clamped = if ratio.is_finite() {
                    ratio.clamp(MIN_CONFIG_CONTRAST_RATIO, MAX_CONFIG_CONTRAST_RATIO)
                } else {
                    fallback
                };
                let task = self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.theme.min_contrast_ratio = clamped;
                });
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                task
            }
            SettingsMessage::AutoAdjustCurrentColor => {
                let target = self.settings_ui.color_studio.target;
                if target.element() == ColorElement::GraphFill {
                    return Task::none();
                }
                let panel_surface = effective_panel_surface(self.appearance.panel, &self.config);
                let min_ratio = f64::from(self.config.theme.effective_min_contrast_ratio());
                let fixed = auto_fix_contrast(
                    self.settings_ui.color_studio.active_rgba,
                    panel_surface,
                    min_ratio,
                );
                self.settings_ui
                    .color_studio
                    .set_active_rgba_for_stop(fixed);
                let spec = self.settings_ui.color_studio.build_color_spec();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    write_target_override_spec(&mut cfg.theme, target, Some(spec));
                    cfg.top_bar.record_recent_hex_color(fixed);
                })
            }
            SettingsMessage::SetThemeBundleName(name) => {
                self.settings_ui.color_studio.bundle_name = name;
                Task::none()
            }
            SettingsMessage::SetThemeBundleFormat(fmt) => {
                self.settings_ui.color_studio.bundle_format = fmt;
                Task::none()
            }
            SettingsMessage::SetThemeBundleText(text) => {
                self.settings_ui.color_studio.bundle_io_text = text;
                Task::none()
            }
            SettingsMessage::ExportThemeBundle => {
                match self.export_theme_bundle_to_text() {
                    Ok(text) => {
                        self.settings_ui.color_studio.bundle_io_text = text;
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-exported-theme-bundle")));
                    }
                    Err(err) => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(crate::localize::theme_bundle_error_message(&err)));
                    }
                }
                Task::none()
            }
            SettingsMessage::CopyThemeBundle => {
                if self
                    .settings_ui
                    .color_studio
                    .bundle_io_text
                    .trim()
                    .is_empty()
                {
                    match self.export_theme_bundle_to_text() {
                        Ok(text) => self.settings_ui.color_studio.bundle_io_text = text,
                        Err(err) => {
                            self.settings_ui.color_studio.bundle_status =
                                Some(Err(crate::localize::theme_bundle_error_message(&err)));
                            return Task::none();
                        }
                    }
                }
                let text = self.settings_ui.color_studio.bundle_io_text.clone();
                cosmic::iced::clipboard::write(text).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(fl!(
                        "applet-copied-theme-bundle"
                    ))),
                )))
            }
            SettingsMessage::PasteThemeBundle => cosmic::iced::clipboard::read().map(|opt| {
                cosmic::Action::App(Message::Settings(
                    SettingsMessage::ClipboardReadForThemeBundle(opt),
                ))
            }),
            SettingsMessage::ImportThemeBundle => {
                let raw = self.settings_ui.color_studio.bundle_io_text.clone();
                match import_theme_text(&raw) {
                    Ok(imported_theme) => {
                        let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                            cfg.theme = imported_theme;
                        });
                        self.settings_ui
                            .color_studio
                            .sync_from_config(self.appearance.panel, &self.config.theme);
                        self.settings_ui.color_studio.bundle_status =
                            Some(Ok(fl!("applet-imported-theme-bundle")));
                        task
                    }
                    Err(err) => {
                        self.settings_ui.color_studio.bundle_status =
                            Some(Err(crate::localize::theme_bundle_error_message(&err)));
                        Task::none()
                    }
                }
            }
            _ => unreachable!("non-color SettingsMessage routed to handle_color_settings"),
        }
    }

    fn handle_sensor_settings(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            SettingsMessage::SetSensorSearch(query) => {
                self.settings_ui.sensor_search = query;
                Task::none()
            }
            SettingsMessage::BeginEditSensorAlias(key, draft) => {
                self.settings_ui.editing_sensor_alias = Some((key, draft));
                Task::none()
            }
            SettingsMessage::UpdateSensorAliasDraft(draft) => {
                if let Some((_, ref mut cur)) = self.settings_ui.editing_sensor_alias {
                    *cur = draft;
                }
                Task::none()
            }
            SettingsMessage::CommitSensorAlias => {
                let Some((key, draft)) = self.settings_ui.editing_sensor_alias.take() else {
                    return Task::none();
                };
                let trimmed = draft.trim().to_owned();
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if trimmed.is_empty() {
                        cfg.sensor_aliases.remove(&key);
                    } else {
                        cfg.sensor_aliases.insert(key, trimmed);
                    }
                })
            }
            SettingsMessage::ClearSensorAlias(key) => {
                if self
                    .settings_ui
                    .editing_sensor_alias
                    .as_ref()
                    .is_some_and(|(k, _)| k == &key)
                {
                    self.settings_ui.editing_sensor_alias = None;
                }
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.sensor_aliases.remove(&key);
                })
            }
            SettingsMessage::ToggleSensorHidden(key) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if !cfg.hidden_sensors.remove(&key) {
                        cfg.hidden_sensors.insert(key);
                    }
                })
            }
            SettingsMessage::TogglePinSensor { sensor_key, label } => {
                self.handle_pin_sensor_to_top_bar(sensor_key, &label)
            }
            SettingsMessage::ToggleNicHidden(nic) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    if !cfg.hidden_nics.remove(&nic) {
                        cfg.hidden_nics.insert(nic);
                    }
                })
            }
            SettingsMessage::ToggleShowVirtualNics(show) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.show_virtual_nics = show;
                })
            }
            SettingsMessage::ToggleShowVpnNics(show) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.show_vpn_nics = show;
                })
            }
            SettingsMessage::ToggleRtd3SleepGuard(enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.rtd3_sleep_guard = enabled;
                })
            }
            SettingsMessage::ToggleGpuFdinfo(enabled) => self.handle_toggle_gpu_fdinfo(enabled),
            _ => unreachable!("non-sensor SettingsMessage routed to handle_sensor_settings"),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn handle_alert_settings(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            SettingsMessage::ToggleDesktopNotifications(enabled) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.alerts.desktop_notifications = enabled;
                })
            }
            SettingsMessage::SetAlertCooldownSecs(secs) => {
                let clamped = secs.clamp(MIN_ALERT_COOLDOWN_SECS, MAX_ALERT_COOLDOWN_SECS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.alerts.cooldown_secs = clamped;
                })
            }
            SettingsMessage::UpdateAlertRule(target, rule) => {
                let is_low = matches!(target, AlertRuleTarget::BatteryLow);
                let sanitized = sanitize_alert_threshold(rule, is_low);
                let immediate = match &target {
                    AlertRuleTarget::CpuUsage => {
                        self.config.alerts.cpu_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::CpuTemp => {
                        self.config.alerts.cpu_temp_c.notify != sanitized.notify
                    }
                    AlertRuleTarget::GpuUsage => {
                        self.config.alerts.gpu_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::GpuTemp => {
                        self.config.alerts.gpu_temp_c.notify != sanitized.notify
                    }
                    AlertRuleTarget::MemoryUsage => {
                        self.config.alerts.memory_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::SwapUsage => {
                        self.config.alerts.swap_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::DiskUsage => {
                        self.config.alerts.disk_usage.notify != sanitized.notify
                    }
                    AlertRuleTarget::BatteryLow => {
                        self.config.alerts.battery_low.notify != sanitized.notify
                    }
                    AlertRuleTarget::Sensor(key) => {
                        if self.settings_ui.selected_new_sensor_alert_key.as_deref()
                            == Some(key.as_str())
                        {
                            self.settings_ui.selected_new_sensor_alert_key = None;
                        }
                        self.config
                            .alerts
                            .sensor_overrides
                            .get(key)
                            .is_none_or(|prev| prev.notify != sanitized.notify)
                    }
                };
                let mode = if immediate {
                    PersistMode::Immediate
                } else {
                    PersistMode::Debounced250ms
                };
                self.apply_config_mutation(mode, move |cfg| match target {
                    AlertRuleTarget::CpuUsage => cfg.alerts.cpu_usage = sanitized,
                    AlertRuleTarget::CpuTemp => cfg.alerts.cpu_temp_c = sanitized,
                    AlertRuleTarget::GpuUsage => cfg.alerts.gpu_usage = sanitized,
                    AlertRuleTarget::GpuTemp => cfg.alerts.gpu_temp_c = sanitized,
                    AlertRuleTarget::MemoryUsage => cfg.alerts.memory_usage = sanitized,
                    AlertRuleTarget::SwapUsage => cfg.alerts.swap_usage = sanitized,
                    AlertRuleTarget::DiskUsage => cfg.alerts.disk_usage = sanitized,
                    AlertRuleTarget::BatteryLow => cfg.alerts.battery_low = sanitized,
                    AlertRuleTarget::Sensor(key) => {
                        cfg.alerts.sensor_overrides.insert(key, sanitized);
                    }
                })
            }
            SettingsMessage::SelectNewSensorAlertKey(key) => {
                self.settings_ui.selected_new_sensor_alert_key = key;
                Task::none()
            }
            SettingsMessage::RemoveSensorAlertRule(key) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.alerts.sensor_overrides.remove(&key);
                })
            }
            SettingsMessage::SendTestAlert => {
                let event = build_test_alert_event(&self.config);
                Task::perform(
                    async move {
                        dispatch_alert_dbus(event).await.map(|backend| {
                            fl!("applet-sent-test-alert", backend = backend.display_name())
                        })
                    },
                    |res| {
                        cosmic::Action::App(Message::Settings(
                            SettingsMessage::AlertDispatchFinished(res),
                        ))
                    },
                )
            }
            SettingsMessage::AlertDispatchFinished(res) => {
                self.settings_ui.alert_test_status = Some(res);
                Task::none()
            }
            _ => unreachable!("non-alert SettingsMessage routed to handle_alert_settings"),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn handle_general_settings(&mut self, msg: SettingsMessage) -> Task<Message> {
        match msg {
            SettingsMessage::SetClosedPollMs(ms) => {
                let clamped = ms.clamp(MIN_POLL_MS, MAX_POLL_MS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.closed_poll_ms = clamped;
                })
            }
            SettingsMessage::SetOpenPollMs(ms) => {
                let clamped = ms.clamp(MIN_POLL_MS, MAX_POLL_MS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.open_poll_ms = clamped;
                })
            }
            SettingsMessage::SetSmartCacheSecs(secs) => {
                let clamped = secs.clamp(MIN_SMART_CACHE_SECS, MAX_SMART_CACHE_SECS);
                self.apply_config_mutation(PersistMode::Debounced250ms, |cfg| {
                    cfg.smart_cache_secs = clamped;
                })
            }
            SettingsMessage::SetTempUnit(unit) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.temp = unit;
                })
            }
            SettingsMessage::SetSizeStandard(std) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.size_standard = std;
                })
            }
            SettingsMessage::SetNetUnit(unit) => {
                self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.units.net = unit;
                })
            }
            SettingsMessage::SetSystemMonitorDraft(draft) => {
                self.settings_ui.sysmon_cmd_draft = draft;
                Task::none()
            }
            SettingsMessage::CommitSystemMonitorCommand => {
                let trimmed = self.settings_ui.sysmon_cmd_draft.trim();
                if trimmed.contains(['\0', '\n', '\r']) {
                    self.settings_ui.config_status = Some(Err(fl!("applet-sysmon-invalid-chars")));
                    return Task::none();
                }
                let next_val = (!trimmed.is_empty()).then(|| trimmed.to_owned());
                self.settings_ui.sysmon_cmd_draft = next_val.clone().unwrap_or_default();
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    cfg.system_monitor_command = next_val;
                });
                self.settings_ui.config_status = Some(Ok(fl!(
                    "applet-sysmon-set",
                    command = self.config.effective_system_monitor_command(),
                )));
                task
            }
            SettingsMessage::ExportFullConfig => {
                match self.config.to_ron_pretty() {
                    Ok(ron) => {
                        self.settings_ui.config_export_text = ron;
                        self.settings_ui.config_status = Some(Ok(fl!("applet-exported-config")));
                    }
                    Err(err) => {
                        self.settings_ui.config_status = Some(Err(fl!(
                            "applet-export-config-failed",
                            error = err.to_string(),
                        )));
                    }
                }
                Task::none()
            }
            SettingsMessage::CopyFullConfig => {
                if self.settings_ui.config_export_text.is_empty() {
                    match self.config.to_ron_pretty() {
                        Ok(ron) => self.settings_ui.config_export_text = ron,
                        Err(err) => {
                            self.settings_ui.config_status = Some(Err(fl!(
                                "applet-export-config-failed",
                                error = err.to_string(),
                            )));
                            return Task::none();
                        }
                    }
                }
                let text = self.settings_ui.config_export_text.clone();
                cosmic::iced::clipboard::write(text).chain(Task::done(cosmic::Action::App(
                    Message::Settings(SettingsMessage::ClipboardCopied(fl!(
                        "applet-copied-config"
                    ))),
                )))
            }
            SettingsMessage::ArmResetDefaults(armed) => {
                self.settings_ui.reset_confirm_armed = armed;
                Task::none()
            }
            SettingsMessage::ConfirmResetDefaults => {
                self.settings_ui.reset_confirm_armed = false;
                let task = self.apply_config_mutation(PersistMode::Immediate, |cfg| {
                    *cfg = PulseConfig::default();
                });
                self.settings_ui.sysmon_cmd_draft.clear();
                self.settings_ui.editing_sensor_alias = None;
                self.settings_ui.expanded_module_idx = None;
                self.settings_ui.selected_new_sensor_alert_key = None;
                self.settings_ui
                    .color_studio
                    .sync_from_config(self.appearance.panel, &self.config.theme);
                self.settings_ui.config_status = Some(Ok(fl!("applet-reset-defaults-done")));
                task
            }
            _ => unreachable!("non-general SettingsMessage routed to handle_general_settings"),
        }
    }
}

fn sanitize_alert_threshold(rule: AlertThreshold, is_low_rule: bool) -> AlertThreshold {
    let (fallback_warn, fallback_crit) = if is_low_rule {
        (20.0, 10.0)
    } else {
        (75.0, 90.0)
    };
    let warn = if rule.warn.is_finite() {
        rule.warn
    } else {
        fallback_warn
    };
    let raw_crit = if rule.critical.is_finite() {
        rule.critical
    } else {
        fallback_crit
    };
    let critical = if is_low_rule {
        raw_crit.min(warn)
    } else {
        raw_crit.max(warn)
    };
    AlertThreshold::new(warn, critical, rule.notify)
}

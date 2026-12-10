// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Polling intervals, units, external system monitor, and config export sub-tab (`SettingsTab::General`).

use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, MIN_SMART_CACHE_SECS, NetUnit, PresetSwatch, PulseConfig, Rgba8,
    SizeStandard, TempUnit,
};

use super::{SettingsContext, SettingsMessage};
use crate::icons::PulseIcon;
use crate::views::tabs::truncate_ellipsis;
use crate::widgets::{bento_card, muted_caption, rgba8_to_color, status_badge, tinted_icon};

/// Minimum closed-popover polling interval slider value (ms).
const CLOSED_POLL_MIN_MS: u64 = 2_000;

/// Maximum closed-popover polling interval slider value (ms).
const CLOSED_POLL_MAX_MS: u64 = 5_000;

/// Step size for closed-popover polling interval slider (ms).
const CLOSED_POLL_STEP_MS: u64 = 100;

/// Minimum open-popover polling interval slider value (ms).
const OPEN_POLL_MIN_MS: u64 = 500;

/// Maximum open-popover polling interval slider value (ms).
const OPEN_POLL_MAX_MS: u64 = 2_000;

/// Step size for open-popover polling interval slider (ms).
const OPEN_POLL_STEP_MS: u64 = 100;

/// Minimum SMART cache TTL slider value (s), aligned with `MIN_SMART_CACHE_SECS`.
const SMART_TTL_MIN_SECS: u64 = MIN_SMART_CACHE_SECS;

/// Maximum SMART cache TTL slider value (s).
const SMART_TTL_MAX_SECS: u64 = 300;

/// Step size for SMART cache TTL slider (s).
const SMART_TTL_STEP_SECS: u64 = 15;

/// Maximum height of the scrollable exported RON config preview inside `416 px` width.
const EXPORT_SCROLL_MAX_HEIGHT: f32 = 140.0;

#[derive(Debug, Clone, Copy)]
struct GeneralColors {
    primary_text: Rgba8,
    secondary_text: Rgba8,
    accent: Rgba8,
    warn: Rgba8,
    critical: Rgba8,
    ok: Rgba8,
}

/// Renders the General settings section (`SettingsTab::General`) within `416 px` inner width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let colors = resolve_general_colors(ctx);

    let mut col = widget::column::with_capacity(4)
        .spacing(8)
        .width(Length::Fill);

    col = col.push(render_polling_card(ctx, colors));
    col = col.push(render_units_card(ctx, colors));
    col = col.push(render_sysmon_card(ctx, colors));
    col = col.push(render_export_reset_card(ctx, colors));

    col.into()
}

// ============================================================================
// Pure Formatting & Bounds Helpers
// ============================================================================

/// Formats a millisecond polling interval into seconds (e.g. `3000 -> "3.0 s"`).
pub(crate) fn format_poll_interval_secs(ms: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let secs = ms as f32 / 1_000.0;
    format!("{secs:.1} s")
}

/// Formats a SMART cache TTL duration in seconds (e.g. `60 -> "60 s"`).
pub(crate) fn format_smart_ttl_secs(secs: u64) -> String {
    format!("{secs} s")
}

/// Summarizes the active persisted System Monitor command vs. unsaved draft edits.
pub(crate) fn format_effective_sysmon_caption(config: &PulseConfig, draft: &str) -> String {
    let effective = config.effective_system_monitor_command();
    let trimmed_draft = draft.trim();
    let persisted_raw = config
        .system_monitor_command
        .as_deref()
        .map_or("", str::trim);

    let eff_display = truncate_ellipsis(effective, 32);
    if trimmed_draft == persisted_raw {
        format!("Active command: {eff_display}")
    } else {
        format!("Active: {eff_display} (unsaved draft — click Apply)")
    }
}

// ============================================================================
// UI Rendering (416 px Inner Width, Frosted-Glass Safe)
// ============================================================================

fn resolve_general_colors(ctx: &SettingsContext<'_>) -> GeneralColors {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    GeneralColors {
        primary_text: resolve_swatch(&resolver, ctx.config, PresetSwatch::PrimaryText),
        secondary_text: resolve_swatch(&resolver, ctx.config, PresetSwatch::SecondaryText),
        accent: resolve_swatch(&resolver, ctx.config, PresetSwatch::Accent),
        warn: resolve_swatch(&resolver, ctx.config, PresetSwatch::Warn),
        critical: resolve_swatch(&resolver, ctx.config, PresetSwatch::Critical),
        ok: resolve_swatch(&resolver, ctx.config, PresetSwatch::Ok),
    }
}

fn resolve_swatch(resolver: &ColorResolver, config: &PulseConfig, swatch: PresetSwatch) -> Rgba8 {
    let spec = ColorSpec::Preset(swatch);
    if config.theme.contrast_guard_enabled {
        resolver.resolve_with_contrast_guard(
            &spec,
            None,
            resolver.theme().bg_base,
            f64::from(config.theme.effective_min_contrast_ratio()),
        )
    } else {
        resolver.resolve(&spec, None)
    }
}

fn render_polling_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: GeneralColors,
) -> Element<'a, SettingsMessage> {
    let header = card_header(
        PulseIcon::Pulse,
        colors.accent,
        "Polling & Cache Intervals",
        None,
    );

    let closed_ms = ctx.config.effective_closed_poll_ms();
    #[allow(clippy::cast_possible_truncation)]
    let closed_slider_val = closed_ms.clamp(CLOSED_POLL_MIN_MS, CLOSED_POLL_MAX_MS) as u32;

    let open_ms = ctx.config.effective_open_poll_ms();
    #[allow(clippy::cast_possible_truncation)]
    let open_slider_val = open_ms.clamp(OPEN_POLL_MIN_MS, OPEN_POLL_MAX_MS) as u32;

    let smart_secs = ctx.config.effective_smart_cache_secs();
    #[allow(clippy::cast_possible_truncation)]
    let smart_slider_val = smart_secs.clamp(SMART_TTL_MIN_SECS, SMART_TTL_MAX_SECS) as u32;

    #[allow(clippy::cast_possible_truncation)]
    let col = widget::column::with_capacity(8)
        .spacing(7)
        .width(Length::Fill)
        .push(header)
        .push(slider_header(
            "Closed Popover Poll (Top Bar)",
            format_poll_interval_secs(closed_ms),
            colors.primary_text,
        ))
        .push(
            widget::slider(
                (CLOSED_POLL_MIN_MS as u32)..=(CLOSED_POLL_MAX_MS as u32),
                closed_slider_val,
                |v| SettingsMessage::SetClosedPollMs(u64::from(v)),
            )
            .step(CLOSED_POLL_STEP_MS as u32)
            .width(Length::Fill),
        )
        .push(slider_header(
            "Open Popover Poll (Dashboard)",
            format_poll_interval_secs(open_ms),
            colors.primary_text,
        ))
        .push(
            widget::slider(
                (OPEN_POLL_MIN_MS as u32)..=(OPEN_POLL_MAX_MS as u32),
                open_slider_val,
                |v| SettingsMessage::SetOpenPollMs(u64::from(v)),
            )
            .step(OPEN_POLL_STEP_MS as u32)
            .width(Length::Fill),
        )
        .push(slider_header(
            "SMART Health Cache TTL",
            format_smart_ttl_secs(smart_secs),
            colors.primary_text,
        ))
        .push(
            widget::slider(
                (SMART_TTL_MIN_SECS as u32)..=(SMART_TTL_MAX_SECS as u32),
                smart_slider_val,
                |v| SettingsMessage::SetSmartCacheSecs(u64::from(v)),
            )
            .step(SMART_TTL_STEP_SECS as u32)
            .width(Length::Fill),
        )
        .push(muted_caption(
            "Longer closed intervals reduce wakeups; SMART queries run over UDisks2 only when the Storage tab is active.",
            colors.secondary_text,
        ));

    bento_card(col).into()
}

fn render_units_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: GeneralColors,
) -> Element<'a, SettingsMessage> {
    let header = card_header(PulseIcon::Cpu, colors.accent, "Display Units", None);

    let temp_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption("Temperature")
                .size(11.5)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(pill_button(
            "°C",
            ctx.config.units.temp == TempUnit::Celsius,
            "Use degrees Celsius",
            SettingsMessage::SetTempUnit(TempUnit::Celsius),
        ))
        .push(pill_button(
            "°F",
            ctx.config.units.temp == TempUnit::Fahrenheit,
            "Use degrees Fahrenheit",
            SettingsMessage::SetTempUnit(TempUnit::Fahrenheit),
        ));

    let size_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption("Storage & Memory")
                .size(11.5)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(pill_button(
            "IEC GiB",
            ctx.config.units.size_standard == SizeStandard::Iec,
            "Use binary IEC prefixes (KiB, MiB, GiB)",
            SettingsMessage::SetSizeStandard(SizeStandard::Iec),
        ))
        .push(pill_button(
            "SI GB",
            ctx.config.units.size_standard == SizeStandard::Si,
            "Use decimal SI prefixes (kB, MB, GB)",
            SettingsMessage::SetSizeStandard(SizeStandard::Si),
        ));

    let net_pills = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(4)
        .push(pill_button(
            "B/s (MB/s)",
            ctx.config.units.net == NetUnit::BytesPerSec,
            "Display network throughput in bytes per second",
            SettingsMessage::SetNetUnit(NetUnit::BytesPerSec),
        ))
        .push(pill_button(
            "bps (Mbps)",
            ctx.config.units.net == NetUnit::BitsPerSec,
            "Display network throughput in bits per second",
            SettingsMessage::SetNetUnit(NetUnit::BitsPerSec),
        ))
        .push(pill_button(
            "Compact",
            ctx.config.units.net == NetUnit::AutoCompact,
            "Display ultra-compact network rate suffix",
            SettingsMessage::SetNetUnit(NetUnit::AutoCompact),
        ));

    let net_col = widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption("Network Throughput")
                .size(11.5)
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        )
        .push(net_pills);

    let col = widget::column::with_capacity(6)
        .spacing(7)
        .width(Length::Fill)
        .push(header)
        .push(temp_row)
        .push(widget::divider::horizontal::light())
        .push(size_row)
        .push(widget::divider::horizontal::light())
        .push(net_col);

    bento_card(col).into()
}

fn render_sysmon_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: GeneralColors,
) -> Element<'a, SettingsMessage> {
    let header = card_header(
        PulseIcon::Storage,
        colors.accent,
        "External System Monitor",
        None,
    );

    let input_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text_input("cosmic-monitor", &ctx.state.sysmon_cmd_draft)
                .on_input(SettingsMessage::SetSystemMonitorDraft)
                .on_submit(|_| SettingsMessage::CommitSystemMonitorCommand)
                .size(11.5)
                .width(Length::Fill),
        )
        .push(pill_button(
            "Apply",
            true,
            "Save custom system monitor command",
            SettingsMessage::CommitSystemMonitorCommand,
        ))
        .push(pill_button(
            "Default",
            false,
            "Clear draft to reset command to cosmic-monitor",
            SettingsMessage::SetSystemMonitorDraft(String::new()),
        ));

    let effective_caption =
        format_effective_sysmon_caption(ctx.config, &ctx.state.sysmon_cmd_draft);
    let hint = if ctx.in_flatpak {
        "Runs via flatpak-spawn --host on footer click. Leave blank and click Apply to restore cosmic-monitor."
    } else {
        "Launched on footer click (whitespace-split args, no shell). Leave blank and click Apply to restore cosmic-monitor."
    };

    let col = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(input_row)
        .push(
            widget::text::caption(effective_caption)
                .size(10.5)
                .font(font::mono())
                .class(theme::Text::Color(rgba8_to_color(colors.primary_text))),
        )
        .push(muted_caption(hint, colors.secondary_text));

    bento_card(col).into()
}

fn render_export_reset_card<'a>(
    ctx: &SettingsContext<'a>,
    colors: GeneralColors,
) -> Element<'a, SettingsMessage> {
    let header = card_header(
        PulseIcon::Memory,
        colors.accent,
        "Configuration Backup & Reset",
        Some(status_badge("v1 RON", colors.secondary_text)),
    );

    let has_export = !ctx.state.config_export_text.is_empty();
    let export_actions = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(pill_button(
            "Export Full Config (RON)",
            false,
            "Serialize complete PulseConfig into readable RON text",
            SettingsMessage::ExportFullConfig,
        ))
        .push(optional_pill_button(
            "Copy",
            has_export,
            "Copy exported RON configuration to clipboard",
            has_export.then_some(SettingsMessage::CopyFullConfig),
        ))
        .push(widget::space::horizontal().width(Length::Fill));

    let mut col = widget::column::with_capacity(7)
        .spacing(7)
        .width(Length::Fill)
        .push(header)
        .push(export_actions);

    if has_export {
        col = col.push(render_export_preview_box(
            &ctx.state.config_export_text,
            colors.primary_text,
        ));
    }

    col = col.push(widget::divider::horizontal::light());

    if ctx.state.reset_confirm_armed {
        let confirm_row = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(
                widget::text::caption("Reset all Pulse settings, palettes, and alerts?")
                    .size(11.0)
                    .font(font::semibold())
                    .width(Length::Fill)
                    .class(theme::Text::Color(rgba8_to_color(colors.warn))),
            )
            .push(destructive_pill_button(
                "Confirm Reset",
                "Confirm resetting all Pulse settings to factory defaults",
                SettingsMessage::ConfirmResetDefaults,
            ))
            .push(pill_button(
                "Cancel",
                false,
                "Cancel reset to defaults",
                SettingsMessage::ArmResetDefaults(false),
            ));
        col = col.push(confirm_row);
    } else {
        let reset_row = widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(8)
            .width(Length::Fill)
            .push(muted_caption(
                "Restore factory defaults (asks confirmation first).",
                colors.secondary_text,
            ))
            .push(widget::space::horizontal().width(Length::Fill))
            .push(pill_button(
                "Reset to Defaults",
                false,
                "Arm confirmation to reset all Pulse settings to defaults",
                SettingsMessage::ArmResetDefaults(true),
            ));
        col = col.push(reset_row);
    }

    if let Some(status) = ctx.state.config_status.as_ref() {
        let (msg, tone) = match status {
            Ok(ok_msg) => (ok_msg.as_str(), colors.ok),
            Err(err_msg) => (err_msg.as_str(), colors.critical),
        };
        col = col.push(inline_status_banner(msg, tone));
    }

    bento_card(col).into()
}

fn render_export_preview_box<'a>(
    export_text: &str,
    primary_text: Rgba8,
) -> Element<'a, SettingsMessage> {
    let ron_text = widget::container(
        widget::text::caption(export_text.to_owned())
            .size(10.0)
            .font(font::mono())
            .class(theme::Text::Color(rgba8_to_color(primary_text))),
    )
    .width(Length::Fill)
    .padding(Padding::from([6, 8]));

    let scroller = widget::scrollable(ron_text)
        .direction(Direction::Vertical(
            Scrollbar::new().width(5).scroller_width(5).spacing(4),
        ))
        .width(Length::Fill)
        .height(Length::Shrink);

    widget::container(scroller)
        .width(Length::Fill)
        .max_height(EXPORT_SCROLL_MAX_HEIGHT)
        .class(theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            let bg = cosmic.background(theme.transparent);
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(
                    Color::from(bg.component.base).scale_alpha(0.45),
                )),
                border: Border {
                    color: Color::from(bg.divider).scale_alpha(0.45),
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_xs.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

fn slider_header<'a>(
    label: &'static str,
    value_text: String,
    primary_text: Rgba8,
) -> Element<'a, SettingsMessage> {
    widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(
            widget::text::caption(label)
                .size(11.5)
                .class(theme::Text::Color(rgba8_to_color(primary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(
            widget::text::caption(value_text)
                .size(11.5)
                .font(font::mono())
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(primary_text))),
        )
        .into()
}

fn inline_status_banner<'a>(message: &str, color: Rgba8) -> Element<'a, SettingsMessage> {
    widget::container(
        widget::text::caption(message.to_owned())
            .size(10.5)
            .class(theme::Text::Color(rgba8_to_color(color))),
    )
    .padding(Padding::from([5, 7]))
    .width(Length::Fill)
    .class(theme::Container::custom(move |theme| {
        let tint = rgba8_to_color(color);
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(tint.scale_alpha(0.12))),
            border: Border {
                color: tint.scale_alpha(0.45),
                width: 1.0,
                radius: theme.cosmic().corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

fn card_header(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    right: Option<Element<'_, SettingsMessage>>,
) -> Element<'_, SettingsMessage> {
    let mut row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(tinted_icon(icon, icon_color, 14.0))
        .push(
            widget::text::caption(title.into())
                .size(12.5)
                .font(font::semibold())
                .wrapping(Wrapping::None),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if let Some(badge) = right {
        row = row.push(badge);
    }
    row.into()
}

fn pill_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_description: impl Into<String>,
    on_press: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    optional_pill_button(label, active, a11y_description, Some(on_press))
}

fn optional_pill_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_description: impl Into<String>,
    on_press: Option<SettingsMessage>,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    let mut btn = widget::button::custom(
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
    .description(a11y_description.into())
    .selected(active)
    .padding(Padding::from([3, 7]))
    .class(pill_button_class(active));

    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

fn destructive_pill_button<'a>(
    label: impl Into<String>,
    a11y_description: impl Into<String>,
    on_press: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    widget::button::destructive(text.clone())
        .name(text)
        .description(a11y_description.into())
        .padding(Padding::from([3, 8]))
        .on_press(on_press)
        .into()
}

fn pill_button_class(active: bool) -> theme::Button {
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
        disabled: Box::new(move |theme| {
            let mut style = make_style(false, theme, false, false);
            if let Some(c) = style.text_color {
                style.text_color = Some(c.scale_alpha(0.45));
            }
            style
        }),
        hovered: Box::new(move |focused, theme| make_style(focused, theme, true, false)),
        pressed: Box::new(move |focused, theme| make_style(focused, theme, true, true)),
    }
}

#[cfg(test)]
mod tests {
    use pulse_config::ThemeContext;

    use super::*;
    use crate::model::PanelFrame;
    use crate::views::settings::SettingsState;

    #[test]
    fn poll_interval_and_smart_ttl_formatting_and_bounds() {
        assert_eq!(format_poll_interval_secs(3_000), "3.0 s");
        assert_eq!(format_poll_interval_secs(500), "0.5 s");
        assert_eq!(format_smart_ttl_secs(60), "60 s");
        const { assert!(SMART_TTL_MIN_SECS >= MIN_SMART_CACHE_SECS) };
    }

    #[test]
    fn sysmon_command_draft_caption_distinguishes_saved_and_unsaved_states() {
        let mut cfg = PulseConfig::default();
        assert_eq!(
            format_effective_sysmon_caption(&cfg, ""),
            "Active command: cosmic-monitor"
        );
        assert_eq!(
            format_effective_sysmon_caption(&cfg, "  htop  "),
            "Active: cosmic-monitor (unsaved draft — click Apply)"
        );

        cfg.system_monitor_command = Some(String::from("btop --utf-force"));
        assert_eq!(
            format_effective_sysmon_caption(&cfg, "btop --utf-force"),
            "Active command: btop --utf-force"
        );
        assert_eq!(
            format_effective_sysmon_caption(&cfg, ""),
            "Active: btop --utf-force (unsaved draft — click Apply)"
        );
    }

    #[test]
    fn general_view_constructs_with_export_and_armed_reset() {
        let cfg = PulseConfig::default();
        let panel_frame = PanelFrame::default();
        let state = SettingsState {
            config_export_text: String::from("(closed_poll_ms: 2000)"),
            reset_confirm_armed: true,
            config_status: Some(Ok(String::from("Exported RON configuration"))),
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
            in_flatpak: true,
        };
        let _el = view(&ctx);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! 3-tier RGBA Color & Hex Studio settings sub-tab (`SettingsTab::Colors`).
//!
//! Renders:
//! - Tier 1: Visual Global Palette Gallery (all 13 curated palettes + `SystemNative` live sync)
//! - Readability & WCAG 2.1 Contrast Guard controls + Reset All to Palette
//! - Tier 2: Global & Per-Module 8-module Override Accordion across all 9 color/alpha elements
//! - Tier 3: Embedded Popover-Native RGBA + HSVA + Hex + Threshold Studio (`color_studio`)
//! - Shareable Theme Export & Import (RON / Compact JSON) with inline validation feedback

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, ModuleId, PaletteId, PresetSwatch, Rgba8, ThemeBundleFormat,
    ThemeContext, WCAG_AA, WCAG_AAA, WCAG_LARGE_AA,
};

use super::{SettingsContext, SettingsMessage};
use crate::fl;
use crate::icons::PulseIcon;
use crate::localize::palette_display_name;
use crate::widgets::color_studio::{
    self, ColorElement, ColorTarget, color_dot, compact_action_button, count_override_fields,
    module_display_name, module_icon, read_graph_fill_alpha, read_target_override_spec,
    resolve_target_rgba, studio_pill_button_class,
};
use crate::widgets::{bento_card, bento_card_header, rgba8_to_color, status_badge, tinted_icon};

/// Renders the Color & Hex Studio settings section inside `<= 416 px` inner width.
pub(crate) fn view<'a>(ctx: &SettingsContext<'a>) -> Element<'a, SettingsMessage> {
    let resolver = ColorResolver::from_theme_config(ctx.popup_theme_ctx, &ctx.config.theme);
    let accent_color = resolve_popup_swatch(&resolver, ctx.config, PresetSwatch::Accent);
    let secondary_color = resolve_popup_swatch(&resolver, ctx.config, PresetSwatch::SecondaryText);
    let ok_color = resolve_popup_swatch(&resolver, ctx.config, PresetSwatch::Ok);
    let crit_color = resolve_popup_swatch(&resolver, ctx.config, PresetSwatch::Critical);

    widget::column::with_capacity(6)
        .spacing(8)
        .width(Length::Fill)
        .push(render_palette_gallery(ctx, accent_color, secondary_color))
        .push(render_contrast_controls(ctx, accent_color, secondary_color))
        .push(render_global_overrides_card(
            ctx,
            accent_color,
            secondary_color,
        ))
        .push(render_module_accordion(ctx, accent_color, secondary_color))
        .push(color_studio::view_editor(ctx))
        .push(render_theme_bundle_card(
            ctx,
            accent_color,
            secondary_color,
            ok_color,
            crit_color,
        ))
        .into()
}

fn resolve_popup_swatch(
    resolver: &ColorResolver,
    config: &pulse_config::PulseConfig,
    swatch: PresetSwatch,
) -> Rgba8 {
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

/// Returns 4 representative preview swatches (`cpu`, `gpu`, `thermal`, `accent`) for `palette`.
pub(crate) fn palette_preview_dots(palette: PaletteId, theme_ctx: ThemeContext) -> [Rgba8; 4] {
    let def = palette.resolve(theme_ctx);
    [def.cpu, def.gpu, def.thermal, def.accent]
}

// ============================================================================
// Tier 1: Global Palette Gallery (13 Curated Palettes)
// ============================================================================

fn render_palette_gallery<'a>(
    ctx: &SettingsContext<'a>,
    accent_color: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let active_palette = ctx.config.theme.palette;
    let header = bento_card_header(
        PulseIcon::Pulse,
        accent_color,
        fl!("settings-colors-palette-title"),
        Some(status_badge(
            palette_display_name(active_palette),
            accent_color,
        )),
    );

    let mut col = widget::column::with_capacity(8)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(render_palette_chip(
            PaletteId::SystemNative,
            active_palette == PaletteId::SystemNative,
            ctx.panel_theme_ctx,
            secondary_color,
            true,
        ));

    // Remaining 12 curated palettes arranged in a balanced 2-column grid (6 × 2).
    for pair in PaletteId::ALL[1..].chunks(2) {
        let mut row = widget::row::with_capacity(2).spacing(6).width(Length::Fill);
        for &palette_id in pair {
            row = row.push(render_palette_chip(
                palette_id,
                active_palette == palette_id,
                ctx.panel_theme_ctx,
                secondary_color,
                false,
            ));
        }
        col = col.push(row);
    }

    bento_card(col).into()
}

fn render_palette_chip<'a>(
    palette: PaletteId,
    selected: bool,
    panel_ctx: ThemeContext,
    secondary_color: Rgba8,
    featured_full_width: bool,
) -> Element<'a, SettingsMessage> {
    let dots = palette_preview_dots(palette, panel_ctx);
    let mut dot_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(3);
    for dot in dots {
        dot_row = dot_row.push(color_dot(dot, 9.0));
    }

    let palette_name = palette_display_name(palette);
    let name_text = widget::text::caption(palette_name.clone())
        .size(11.0)
        .font(if selected {
            font::semibold()
        } else {
            font::default()
        })
        .wrapping(Wrapping::None);

    let body: Element<'a, SettingsMessage> = if featured_full_width {
        let live_tag = widget::text::caption(if panel_ctx.is_dark {
            fl!("settings-colors-live-dark-sync")
        } else {
            fl!("settings-colors-live-light-sync")
        })
        .size(10.0)
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(secondary_color)));

        widget::row::with_capacity(4)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(name_text)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(live_tag)
            .push(dot_row)
            .into()
    } else {
        let sub_row = widget::row::with_capacity(3)
            .align_y(Alignment::Center)
            .spacing(6)
            .width(Length::Fill)
            .push(dot_row)
            .push(widget::space::horizontal().width(Length::Fill))
            .push(
                widget::text::caption(if selected {
                    fl!("common-active")
                } else {
                    String::new()
                })
                .size(9.5)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
            );

        widget::column::with_capacity(2)
            .spacing(4)
            .width(Length::Fill)
            .push(name_text)
            .push(sub_row)
            .into()
    };

    widget::button::custom(body)
        .name(palette_name.clone())
        .description(fl!(
            "settings-colors-palette-apply-desc",
            palette = palette_name
        ))
        .selected(selected)
        .width(if featured_full_width {
            Length::Fill
        } else {
            Length::FillPortion(1)
        })
        .padding(Padding::from([6, 8]))
        .on_press(SettingsMessage::SelectPalette(palette))
        .class(selectable_card_button_class(selected))
        .into()
}

// ============================================================================
// Readability & WCAG 2.1 Contrast Guard Controls
// ============================================================================

fn render_contrast_controls<'a>(
    ctx: &SettingsContext<'a>,
    accent_color: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let guard_enabled = ctx.config.theme.contrast_guard_enabled;
    let min_ratio = ctx.config.theme.effective_min_contrast_ratio();
    let has_any_overrides = !ctx.config.theme.global_override.is_empty()
        || !ctx.config.theme.module_overrides.is_empty();

    let toggle = widget::toggler(guard_enabled)
        .label(fl!("settings-colors-contrast-auto-adjust"))
        .on_toggle(SettingsMessage::ToggleContrastGuard)
        .width(Length::Fill)
        .text_size(11.5)
        .size(20.0)
        .spacing(8);

    let preset_row = render_contrast_preset_row(min_ratio, secondary_color);

    let slider = widget::slider(
        1.0..=10.0,
        min_ratio.clamp(1.0, 10.0),
        SettingsMessage::SetMinContrastRatio,
    )
    .step(0.5_f32)
    .height(16.0)
    .handle_height(14.0)
    .handle_width(14.0)
    .name(fl!("settings-colors-min-contrast-slider-name"))
    .description(fl!("settings-colors-min-contrast-slider-desc"));

    let reset_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(
            widget::text::caption(if has_any_overrides {
                fl!("settings-colors-overrides-active")
            } else {
                fl!("settings-colors-overrides-clean")
            })
            .size(10.5)
            .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(compact_action_button(
            fl!("settings-colors-reset-all"),
            fl!("settings-colors-reset-all-desc"),
            SettingsMessage::ResetAllColorsToPalette,
        ));

    let header = bento_card_header(
        PulseIcon::Thermal,
        accent_color,
        fl!("settings-colors-contrast-title"),
        None,
    );

    bento_card(
        widget::column::with_capacity(5)
            .spacing(6)
            .width(Length::Fill)
            .push(header)
            .push(toggle)
            .push(preset_row)
            .push(slider)
            .push(reset_row),
    )
    .into()
}

fn render_contrast_preset_row<'a>(
    min_ratio: f32,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    #[allow(clippy::cast_possible_truncation)]
    let presets = [
        (
            fl!("settings-colors-contrast-preset-aa-large"),
            WCAG_LARGE_AA as f32,
        ),
        (fl!("settings-colors-contrast-preset-aa"), WCAG_AA as f32),
        (fl!("settings-colors-contrast-preset-aaa"), WCAG_AAA as f32),
    ];

    let mut preset_row = widget::row::with_capacity(5)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!(
                "settings-colors-min-contrast",
                ratio = format!("{min_ratio:.1}")
            ))
            .size(11.0)
            .font(font::mono())
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    for (label, target) in presets {
        let active = (min_ratio - target).abs() < 0.15;
        preset_row = preset_row.push(
            widget::button::custom(
                widget::text::caption(label.clone())
                    .size(10.0)
                    .font(if active {
                        font::semibold()
                    } else {
                        font::default()
                    })
                    .wrapping(Wrapping::None),
            )
            .name(label)
            .description(fl!(
                "settings-colors-min-contrast-preset-desc",
                ratio = format!("{target:.1}")
            ))
            .selected(active)
            .padding(Padding::from([3, 6]))
            .on_press(SettingsMessage::SetMinContrastRatio(target))
            .class(studio_pill_button_class(active)),
        );
    }

    preset_row.into()
}

// ============================================================================
// Tier 2: Global & Per-Module Color Override Accordion
// ============================================================================

fn render_global_overrides_card<'a>(
    ctx: &SettingsContext<'a>,
    accent_color: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let count = count_override_fields(&ctx.config.theme.global_override);
    let badge = if count > 0 {
        Some(status_badge(
            fl!("settings-colors-custom-count", count = count),
            accent_color,
        ))
    } else {
        None
    };

    let mut col = widget::column::with_capacity(4)
        .spacing(6)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Pulse,
            accent_color,
            fl!("settings-colors-global-overrides-title"),
            badge,
        ));

    col = col.push(render_element_grid(ctx, None, secondary_color));
    col = col.push(render_scope_controls(ctx, None, secondary_color));

    bento_card(col).into()
}

fn render_module_accordion<'a>(
    ctx: &SettingsContext<'a>,
    accent_color: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let expanded = ctx.state.color_studio.expanded_module;
    let total_mod_overrides = ctx.config.theme.module_overrides.len();
    let badge = if total_mod_overrides > 0 {
        Some(status_badge(
            fl!("settings-colors-modules-count", count = total_mod_overrides),
            accent_color,
        ))
    } else {
        None
    };

    let mut col = widget::column::with_capacity(1 + ModuleId::ALL.len() * 2)
        .spacing(5)
        .width(Length::Fill)
        .push(bento_card_header(
            PulseIcon::Cpu,
            accent_color,
            fl!("settings-colors-module-overrides-title"),
            badge,
        ));

    for mod_id in ModuleId::ALL {
        let is_expanded = expanded == Some(mod_id);
        col = col.push(render_module_accordion_header(
            ctx,
            mod_id,
            is_expanded,
            accent_color,
            secondary_color,
        ));
        if is_expanded {
            col = col.push(
                widget::container(
                    widget::column::with_capacity(2)
                        .spacing(6)
                        .width(Length::Fill)
                        .push(render_element_grid(ctx, Some(mod_id), secondary_color))
                        .push(render_scope_controls(ctx, Some(mod_id), secondary_color)),
                )
                .padding(Padding::from([6, 6]))
                .width(Length::Fill)
                .class(theme::Container::custom(expanded_accordion_body_style)),
            );
        }
    }

    bento_card(col).into()
}

fn render_module_accordion_header<'a>(
    ctx: &SettingsContext<'a>,
    mod_id: ModuleId,
    is_expanded: bool,
    accent_color: Rgba8,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let mod_override_count = ctx
        .config
        .theme
        .module_overrides
        .get(&mod_id)
        .map_or(0, count_override_fields);

    let mod_icon_color = resolve_target_rgba(
        ctx.panel_theme_ctx,
        &ctx.config.theme,
        ColorTarget::Module(mod_id, ColorElement::Icon),
    );
    let mod_text_color = resolve_target_rgba(
        ctx.panel_theme_ctx,
        &ctx.config.theme,
        ColorTarget::Module(mod_id, ColorElement::PrimaryText),
    );
    let mod_stroke_color = resolve_target_rgba(
        ctx.panel_theme_ctx,
        &ctx.config.theme,
        ColorTarget::Module(mod_id, ColorElement::GraphStroke),
    );
    let mod_bg_color = resolve_target_rgba(
        ctx.panel_theme_ctx,
        &ctx.config.theme,
        ColorTarget::Module(mod_id, ColorElement::PillBg),
    );

    let mod_name = module_display_name(mod_id);
    let mut header_row = widget::row::with_capacity(7)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(tinted_icon(module_icon(mod_id), mod_icon_color, 13.0))
        .push(
            widget::text::caption(mod_name.clone())
                .size(11.5)
                .font(if is_expanded {
                    font::semibold()
                } else {
                    font::default()
                })
                .wrapping(Wrapping::None),
        )
        .push(widget::space::horizontal().width(Length::Fill));

    if mod_override_count > 0 {
        header_row = header_row.push(
            widget::text::caption(format!("{mod_override_count}"))
                .size(10.0)
                .font(font::mono())
                .class(theme::Text::Color(rgba8_to_color(accent_color))),
        );
    }

    header_row = header_row
        .push(color_dot(mod_icon_color, 8.0))
        .push(color_dot(mod_text_color, 8.0))
        .push(color_dot(mod_stroke_color, 8.0))
        .push(color_dot(mod_bg_color, 8.0))
        .push(
            widget::text::caption(if is_expanded { "▾" } else { "▸" })
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        );

    let toggle_target = if is_expanded { None } else { Some(mod_id) };
    widget::button::custom(header_row)
        .name(fl!(
            "settings-colors-module-overrides-name",
            module = mod_name.clone()
        ))
        .description(fl!(
            "settings-colors-module-overrides-desc",
            module = mod_name
        ))
        .selected(is_expanded)
        .width(Length::Fill)
        .padding(Padding::from([5, 8]))
        .on_press(SettingsMessage::ToggleExpandModuleColors(toggle_target))
        .class(selectable_card_button_class(is_expanded))
        .into()
}

fn render_element_grid<'a>(
    ctx: &SettingsContext<'a>,
    scope: Option<ModuleId>,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let active_target = ctx.state.color_studio.target;
    let mut grid = widget::column::with_capacity(5)
        .spacing(4)
        .width(Length::Fill);

    for pair in ColorElement::ALL.chunks(2) {
        let mut row = widget::row::with_capacity(2).spacing(4).width(Length::Fill);

        for &el in pair {
            let target = match scope {
                None => ColorTarget::Global(el),
                Some(id) => ColorTarget::Module(id, el),
            };
            let is_selected = active_target == target;
            let resolved = resolve_target_rgba(ctx.panel_theme_ctx, &ctx.config.theme, target);
            let is_overridden = if el == ColorElement::GraphFill {
                match scope {
                    None => ctx.config.theme.global_override.graph_fill_alpha.is_some(),
                    Some(id) => ctx
                        .config
                        .theme
                        .module_overrides
                        .get(&id)
                        .is_some_and(|ov| ov.graph_fill_alpha.is_some()),
                }
            } else {
                read_target_override_spec(&ctx.config.theme, target).is_some()
            };

            let tag = if is_overridden { "•" } else { "" };
            let btn_row = widget::row::with_capacity(4)
                .align_y(Alignment::Center)
                .spacing(5)
                .width(Length::Fill)
                .push(color_dot(resolved, 11.0))
                .push(
                    widget::text::caption(el.short_name())
                        .size(10.5)
                        .font(if is_selected {
                            font::semibold()
                        } else {
                            font::default()
                        })
                        .wrapping(Wrapping::None),
                )
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::text::caption(tag)
                        .size(11.0)
                        .class(theme::Text::Color(rgba8_to_color(secondary_color))),
                );

            let target_label = target.display_label();
            row = row.push(
                widget::button::custom(btn_row)
                    .name(target_label.clone())
                    .description(fl!(
                        "settings-colors-select-target-desc",
                        target = target_label
                    ))
                    .selected(is_selected)
                    .width(Length::FillPortion(1))
                    .padding(Padding::from([4, 7]))
                    .on_press(SettingsMessage::SelectColorTarget(target))
                    .class(selectable_card_button_class(is_selected)),
            );
        }

        if pair.len() == 1 {
            row = row.push(widget::space::horizontal().width(Length::FillPortion(1)));
        }

        grid = grid.push(row);
    }

    grid.into()
}

fn render_scope_controls<'a>(
    ctx: &SettingsContext<'a>,
    scope: Option<ModuleId>,
    secondary_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let alpha = read_graph_fill_alpha(&ctx.config.theme, scope);
    let alpha_pct = (alpha * 100.0).round();
    let active_el = ctx.state.color_studio.target.element();

    let opacity_row = widget::column::with_capacity(2)
        .spacing(2)
        .width(Length::Fill)
        .push(
            widget::row::with_capacity(3)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(
                    widget::text::caption(fl!("settings-colors-graph-fill-opacity"))
                        .size(10.5)
                        .class(theme::Text::Color(rgba8_to_color(secondary_color))),
                )
                .push(widget::space::horizontal().width(Length::Fill))
                .push(
                    widget::container(
                        widget::text::caption(fl!(
                            "color-studio-percent-value",
                            value = format!("{alpha_pct:.0}")
                        ))
                        .size(10.5)
                        .font(font::mono())
                        .wrapping(Wrapping::None),
                    )
                    .width(Length::Fixed(34.0))
                    .align_x(Horizontal::Right),
                ),
        )
        .push(
            widget::slider(0.0..=100.0, alpha_pct, move |pct| {
                SettingsMessage::SetGraphFillAlpha(scope, pct / 100.0)
            })
            .step(1.0_f32)
            .height(16.0)
            .handle_height(14.0)
            .handle_width(14.0)
            .name(fl!("color-studio-graph-fill-opacity-a11y"))
            .description(fl!("color-studio-graph-fill-opacity-desc")),
        );

    let reset_label = match scope {
        None => fl!("settings-colors-reset-global"),
        Some(_) => fl!("settings-colors-reset-module"),
    };
    let reset_desc = match scope {
        None => fl!("settings-colors-reset-global-desc"),
        Some(id) => fl!(
            "settings-colors-reset-module-desc",
            module = module_display_name(id)
        ),
    };

    let actions_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(6)
        .width(Length::Fill)
        .push(compact_action_button(
            fl!(
                "settings-colors-apply-all",
                element = active_el.short_name()
            ),
            fl!("settings-colors-apply-all-desc"),
            SettingsMessage::ApplyTargetColorToAll(active_el),
        ))
        .push(widget::space::horizontal().width(Length::Fill))
        .push(compact_action_button(
            reset_label,
            reset_desc,
            SettingsMessage::ResetModuleColors(scope),
        ));

    widget::column::with_capacity(2)
        .spacing(5)
        .width(Length::Fill)
        .push(opacity_row)
        .push(actions_row)
        .into()
}

// ============================================================================
// Theme Share Export & Import (RON / Compact JSON)
// ============================================================================

fn render_theme_bundle_card<'a>(
    ctx: &SettingsContext<'a>,
    accent_color: Rgba8,
    secondary_color: Rgba8,
    ok_color: Rgba8,
    crit_color: Rgba8,
) -> Element<'a, SettingsMessage> {
    let studio = &ctx.state.color_studio;
    let format_toggle = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(3)
        .push(format_pill(
            "RON",
            studio.bundle_format == ThemeBundleFormat::Ron,
            SettingsMessage::SetThemeBundleFormat(ThemeBundleFormat::Ron),
        ))
        .push(format_pill(
            "JSON",
            studio.bundle_format == ThemeBundleFormat::CompactJson,
            SettingsMessage::SetThemeBundleFormat(ThemeBundleFormat::CompactJson),
        ));

    let header = bento_card_header(
        PulseIcon::Storage,
        accent_color,
        fl!("settings-colors-theme-share-title"),
        Some(format_toggle.into()),
    );

    let name_input = widget::text_input(
        fl!("settings-colors-theme-name-placeholder"),
        &studio.bundle_name,
    )
    .on_input(SettingsMessage::SetThemeBundleName)
    .size(11.5)
    .padding(Padding::from([5, 8]))
    .width(Length::Fill);

    let actions_row = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(4)
        .width(Length::Fill)
        .push(expand_action_button(
            fl!("settings-colors-bundle-export"),
            fl!("settings-colors-bundle-export-desc"),
            SettingsMessage::ExportThemeBundle,
        ))
        .push(expand_action_button(
            fl!("common-copy"),
            fl!("settings-colors-bundle-copy-desc"),
            SettingsMessage::CopyThemeBundle,
        ))
        .push(expand_action_button(
            fl!("color-studio-paste"),
            fl!("settings-colors-bundle-paste-desc"),
            SettingsMessage::PasteThemeBundle,
        ))
        .push(expand_action_button(
            fl!("settings-colors-bundle-import"),
            fl!("settings-colors-bundle-import-desc"),
            SettingsMessage::ImportThemeBundle,
        ));

    let payload_input = widget::text_input(
        fl!("settings-colors-bundle-payload-placeholder"),
        &studio.bundle_io_text,
    )
    .on_input(SettingsMessage::SetThemeBundleText)
    .font(font::mono())
    .size(11.0)
    .padding(Padding::from([5, 8]))
    .width(Length::Fill);

    let mut col = widget::column::with_capacity(5)
        .spacing(6)
        .width(Length::Fill)
        .push(header)
        .push(name_input)
        .push(actions_row)
        .push(payload_input);

    if let Some(ref status) = studio.bundle_status {
        let (msg, color) = match status {
            Ok(ok) => (ok.as_str(), ok_color),
            Err(err) => (err.as_str(), crit_color),
        };
        col = col.push(bundle_status_banner(msg, color));
    } else {
        col = col.push(
            widget::text::caption(fl!("settings-colors-bundle-hint"))
                .size(10.5)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        );
    }

    bento_card(col).into()
}

fn bundle_status_banner<'a>(message: &str, color: Rgba8) -> Element<'a, SettingsMessage> {
    let tint = rgba8_to_color(color);
    widget::container(
        widget::text::caption(message.to_owned())
            .size(10.5)
            .class(theme::Text::Color(tint)),
    )
    .padding(Padding::from([5, 7]))
    .width(Length::Fill)
    .class(theme::Container::custom(move |theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(Background::Color(tint.scale_alpha(0.12))),
            border: Border {
                color: tint.scale_alpha(if cosmic.is_high_contrast { 0.90 } else { 0.45 }),
                width: 1.0,
                radius: cosmic.corner_radii.radius_xs.into(),
            },
            snap: true,
            ..Default::default()
        }
    }))
    .into()
}

fn expanded_accordion_body_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if cosmic.is_high_contrast {
        base
    } else if theme.transparent {
        Color {
            a: base.a.min(0.28),
            ..base
        }
    } else {
        base.scale_alpha(0.45)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.36)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

fn format_pill<'a>(
    label: &'static str,
    active: bool,
    msg: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    widget::button::custom(
        widget::text::caption(label)
            .size(10.0)
            .font(if active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None),
    )
    .name(label)
    .description(fl!("settings-colors-bundle-format-desc", format = label))
    .selected(active)
    .padding(Padding::from([2, 7]))
    .on_press(msg)
    .class(studio_pill_button_class(active))
    .into()
}

fn expand_action_button<'a>(
    label: impl Into<String>,
    desc: impl Into<String>,
    msg: SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let text = label.into();
    widget::button::custom(
        widget::container(
            widget::text::caption(text.clone())
                .size(10.5)
                .font(font::semibold())
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .align_x(Horizontal::Center),
    )
    .name(text)
    .description(desc.into())
    .width(Length::FillPortion(1))
    .padding(Padding::from([4, 4]))
    .on_press(msg)
    .class(studio_pill_button_class(false))
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointerState {
    Idle,
    Hovered,
    Pressed,
}

fn selectable_card_button_style(
    selected: bool,
    focused: bool,
    theme: &cosmic::Theme,
    pointer: PointerState,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;

    let fill = match pointer {
        PointerState::Pressed => Color::from(comp.pressed),
        PointerState::Hovered => Color::from(comp.hover),
        PointerState::Idle if selected => {
            Color::from(cosmic.accent.base).scale_alpha(if theme.transparent { 0.18 } else { 0.14 })
        }
        PointerState::Idle if cosmic.is_high_contrast => Color::from(comp.base),
        PointerState::Idle if theme.transparent => {
            let base = Color::from(comp.base);
            Color {
                a: base.a.min(0.42),
                ..base
            }
        }
        PointerState::Idle => Color::from(comp.base).scale_alpha(0.68),
    };

    let border_color = if focused || selected {
        Color::from(cosmic.accent.base)
    } else if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        let alpha = if pointer == PointerState::Idle {
            0.40
        } else {
            0.78
        };
        Color::from(bg_layer.divider).scale_alpha(alpha)
    };

    let mut s = widget::button::Style::new();
    s.background = Some(Background::Color(fill));
    s.text_color = Some(comp.on.into());
    s.icon_color = Some(comp.on.into());
    s.border_radius = cosmic.corner_radii.radius_xs.into();
    s.border_width = if focused || selected { 1.5 } else { 1.0 };
    s.border_color = border_color;
    s
}

fn selectable_card_button_class(selected: bool) -> theme::Button {
    theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            selectable_card_button_style(selected, focused, theme, PointerState::Idle)
        }),
        disabled: Box::new(move |theme| {
            selectable_card_button_style(selected, false, theme, PointerState::Idle)
        }),
        hovered: Box::new(move |focused, theme| {
            selectable_card_button_style(selected, focused, theme, PointerState::Hovered)
        }),
        pressed: Box::new(move |focused, theme| {
            selectable_card_button_style(selected, focused, theme, PointerState::Pressed)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_gallery_covers_all_13_palettes_and_system_native_adapts() {
        assert_eq!(PaletteId::ALL.len(), 13);
        assert_eq!(PaletteId::ALL[0], PaletteId::SystemNative);

        let dark_dots = palette_preview_dots(PaletteId::SystemNative, ThemeContext::cosmic_dark());
        let light_dots =
            palette_preview_dots(PaletteId::SystemNative, ThemeContext::cosmic_light());
        assert_ne!(dark_dots, light_dots);

        for &id in &PaletteId::ALL {
            assert_ne!(palette_display_name(id).trim(), "");
            let dots = palette_preview_dots(id, ThemeContext::cosmic_dark());
            assert!(dots.iter().all(|c| c.a > 0));
        }
    }

    #[test]
    fn tier2_element_grid_and_module_list_cover_all_9_elements_and_8_modules() {
        assert_eq!(ColorElement::ALL.len(), 9);
        assert_eq!(ModuleId::ALL.len(), 8);
        for el in ColorElement::ALL {
            assert_ne!(el.display_name(), "");
            assert_ne!(el.short_name(), "");
        }
        for m in ModuleId::ALL {
            assert_ne!(module_display_name(m), "");
        }
    }

    #[test]
    fn two_column_palette_and_element_chips_fit_inside_416px_inner_width() {
        // 416 px inner popover width -> 4 px right scrollbar pad -> 20 px bento card padding = 392 px.
        let card_inner_w = 416.0_f32 - 4.0 - 20.0;
        let col_w = (card_inner_w - 6.0) / 2.0; // ~193 px per 2-col chip
        let chip_inner_w = col_w - 16.0; // ~177 px after [6, 8] padding

        // Longest curated palette name (excluding SystemNative which spans full width):
        let max_palette_chars = PaletteId::ALL[1..]
            .iter()
            .map(|p| palette_display_name(*p).chars().count())
            .max()
            .unwrap_or(0);
        #[allow(clippy::cast_precision_loss)]
        let max_palette_px = max_palette_chars as f32 * 6.5;
        assert!(
            max_palette_px <= chip_inner_w,
            "palette label {max_palette_px:.1}px > {chip_inner_w:.1}px"
        );

        // Longest Tier-2 short element name + 11 px dot + 5 px gap + dot indicator:
        let max_el_chars = ColorElement::ALL
            .iter()
            .map(|e| e.short_name().chars().count())
            .max()
            .unwrap_or(0);
        #[allow(clippy::cast_precision_loss)]
        let max_el_px = max_el_chars as f32 * 6.3 + 11.0 + 5.0 + 10.0;
        assert!(
            max_el_px <= chip_inner_w,
            "element chip {max_el_px:.1}px > {chip_inner_w:.1}px"
        );
    }

    #[test]
    fn popup_chrome_swatches_meet_wcag_contrast_on_both_dark_and_light_popups() {
        let cfg = pulse_config::PulseConfig::default();
        let min_ratio = f64::from(cfg.theme.effective_min_contrast_ratio());

        for popup_ctx in [ThemeContext::cosmic_dark(), ThemeContext::cosmic_light()] {
            let resolver = ColorResolver::from_theme_config(popup_ctx, &cfg.theme);
            for swatch in [
                PresetSwatch::Accent,
                PresetSwatch::SecondaryText,
                PresetSwatch::Ok,
                PresetSwatch::Critical,
            ] {
                let swatch_rgba = resolve_popup_swatch(&resolver, &cfg, swatch);
                let ratio = pulse_config::contrast_ratio(swatch_rgba, popup_ctx.bg_base);
                assert!(
                    ratio >= min_ratio - 0.05,
                    "swatch {swatch:?} contrast {ratio:.2} < {min_ratio:.2} on is_dark={}",
                    popup_ctx.is_dark
                );
            }
        }
    }
}

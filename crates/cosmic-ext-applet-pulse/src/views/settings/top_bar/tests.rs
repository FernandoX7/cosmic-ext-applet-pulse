// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Unit tests for the modular Top-Bar Composer and live Panel Space Budget Studio.

use cosmic::iced::widget::canvas;
use pulse_config::{
    BatteryPillConfig, CpuPillConfig, FanSensorPillConfig, FanSensorTarget, FontScale,
    GpuPillConfig, LayoutPreset, MemoryPillConfig, NetworkPillConfig, PanelOrientation,
    PulseConfig, Rgba8, SeparatorStyle, StoragePillConfig, ThemeContext, TopBarFitPlan, TopBarItem,
};
use pulse_telemetry::{
    HwmonBusClass, HwmonChip, HwmonSensor, SensorId, SensorKind, SystemSnapshot,
};

use super::module_list::{HwmonSensorOption, collect_hwmon_sensor_options, item_title};
use super::presets::{preset_estimated_extent_px, preset_fit_plan};
use super::preview::{SpaceBudgetSummary, budget_status_pill, render_preview_card};
use super::*;
use crate::fl;
use crate::localize::layout_preset_display_name;
use crate::model::PanelFrame;
use crate::views::settings::{SettingsContext, SettingsState, SettingsTab};

#[test]
fn matching_layout_preset_detects_all_five_presets_and_custom() {
    let mut cfg = PulseConfig::default();
    for preset in LayoutPreset::ALL {
        cfg.top_bar.apply_preset(preset);
        assert_eq!(matching_layout_preset(&cfg.top_bar), Some(preset));
    }

    // Mutating container style, font scale, or toggling an item off yields Custom (`None`).
    cfg.top_bar.apply_preset(LayoutPreset::PowerBar);
    assert_eq!(cfg.top_bar.font_scale, FontScale::Compact);
    cfg.top_bar.font_scale = FontScale::Large;
    assert_eq!(matching_layout_preset(&cfg.top_bar), None);

    cfg.top_bar.apply_preset(LayoutPreset::PerformancePro);
    cfg.top_bar.items[0].set_enabled(false);
    assert_eq!(matching_layout_preset(&cfg.top_bar), None);
}

#[test]
fn count_enabled_pills_ignores_separators() {
    let mut cfg = PulseConfig::default();
    cfg.top_bar.apply_preset(LayoutPreset::Minimalist);
    assert_eq!(count_enabled_pills(&cfg.top_bar.items), (2, 2));

    cfg.top_bar.items[0].set_enabled(false);
    assert_eq!(count_enabled_pills(&cfg.top_bar.items), (1, 2));
}

#[test]
fn collect_hwmon_sensor_options_filters_hidden_resolves_aliases_and_marks_pinned() {
    let mut cfg = PulseConfig::default();
    let dimm_id = SensorId {
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        kind: SensorKind::Temperature,
        channel: 1,
    };
    let hidden_id = SensorId {
        chip_name: String::from("acpitz"),
        device_id: String::from("acpitz.0"),
        kind: SensorKind::Temperature,
        channel: 1,
    };
    let dimm_key = dimm_id.canonical_key();
    let hidden_key = hidden_id.canonical_key();

    cfg.sensor_aliases
        .insert(dimm_key.clone(), String::from("DDR5 Slot A"));
    cfg.hidden_sensors.insert(hidden_key.clone());
    cfg.top_bar
        .items
        .push(TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(dimm_key.clone()),
            label: Some(String::from("DIMM")),
            ..FanSensorPillConfig::default()
        }));

    let mut snap = SystemSnapshot::default();
    snap.hwmon.chips.push(HwmonChip {
        hwmon_dir: String::from("hwmon3"),
        chip_name: String::from("spd5118"),
        device_id: String::from("10-0050"),
        device_path: None,
        bus_class: HwmonBusClass::SlowBus,
        sensors: vec![
            HwmonSensor {
                id: dimm_id,
                label: String::from("temp1"),
                value: 41.5,
                min: None,
                max: Some(85.0),
                crit: Some(95.0),
                fault: false,
            },
            HwmonSensor {
                id: hidden_id,
                label: String::from("temp1"),
                value: 35.0,
                min: None,
                max: None,
                crit: None,
                fault: false,
            },
        ],
    });

    let options = collect_hwmon_sensor_options(Some(&snap), &cfg);
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].canonical_key, dimm_key);
    assert_eq!(options[0].friendly_label, "DDR5 Slot A");
    assert!(options[0].already_added);
    assert_eq!(options[0].reading_text, "41.5°C");
}

#[test]
fn item_subtitle_and_title_cover_all_variants() {
    let mut cfg = PulseConfig::default();
    cfg.sensor_aliases.insert(
        String::from("nvme/nvme0/temp1"),
        String::from("OS SSD Temp"),
    );

    let items = [
        TopBarItem::Cpu(CpuPillConfig::default()),
        TopBarItem::Gpu(GpuPillConfig::default()),
        TopBarItem::Memory(MemoryPillConfig::default()),
        TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(String::from("nvme/nvme0/temp1")),
            ..FanSensorPillConfig::default()
        }),
        TopBarItem::Storage(StoragePillConfig::default()),
        TopBarItem::Network(NetworkPillConfig {
            auto_hide_below_kbs: Some(25.0),
            ..NetworkPillConfig::default()
        }),
        TopBarItem::Battery(BatteryPillConfig::default()),
        TopBarItem::Separator(SeparatorStyle::Pipe),
    ];

    for item in &items {
        assert_ne!(item_title(item, &cfg), "");
        assert_ne!(item_subtitle(item, &cfg), "");
    }
    assert!(item_title(&items[3], &cfg).contains("OS SSD Temp"));
    assert!(item_subtitle(&items[5], &cfg).contains("Hide <25K"));
}

#[test]
fn view_renders_with_all_pickers_and_expanded_editors_without_panicking() {
    let mut cfg = PulseConfig::default();
    cfg.top_bar.apply_preset(LayoutPreset::PowerBar);
    cfg.top_bar
        .items
        .push(TopBarItem::FanSensor(FanSensorPillConfig::default()));

    let live_fit = cfg
        .top_bar
        .fit_to_budget(&cfg.units, 340.0, PanelOrientation::Horizontal);
    assert!(live_fit.shed_count() > 0);

    let snap = SystemSnapshot::default();
    let panel_frame = PanelFrame::default();
    let caches: Vec<canvas::Cache> = (0..cfg.top_bar.items.len())
        .map(|_| canvas::Cache::new())
        .collect();

    for idx in 0..cfg.top_bar.items.len() {
        let state = SettingsState {
            active_tab: SettingsTab::TopBar,
            expanded_module_idx: Some(idx),
            show_add_module_picker: true,
            show_add_sensor_picker: true,
            panel_fit: Some(live_fit.clone()),
            ..SettingsState::default()
        };
        let ctx = SettingsContext {
            config: &cfg,
            snapshot: Some(&snap),
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &caches,
            panel_theme_ctx: ThemeContext::cosmic_dark(),
            popup_theme_ctx: ThemeContext::cosmic_dark(),
            state: &state,
            in_flatpak: false,
        };
        let _el = view(&ctx);
    }
}

#[test]
fn view_handles_empty_items_and_missing_snapshot_gracefully() {
    let mut cfg = PulseConfig::default();
    cfg.top_bar.items.clear();
    let panel_frame = PanelFrame::default();
    let state = SettingsState {
        active_tab: SettingsTab::TopBar,
        expanded_module_idx: None,
        show_add_module_picker: true,
        show_add_sensor_picker: true,
        ..SettingsState::default()
    };
    let ctx = SettingsContext {
        config: &cfg,
        snapshot: None,
        history_60s: &[],
        panel_frame: &panel_frame,
        visual_caches: &[],
        panel_theme_ctx: ThemeContext::cosmic_light(),
        popup_theme_ctx: ThemeContext::cosmic_light(),
        state: &state,
        in_flatpak: true,
    };
    assert_eq!(count_enabled_pills(&cfg.top_bar.items), (0, 0));
    assert_eq!(
        collect_hwmon_sensor_options(ctx.snapshot, ctx.config),
        Vec::<HwmonSensorOption>::new()
    );
    let _el = view(&ctx);
}

#[test]
fn truncate_chars_and_optional_text_handle_utf8_boundaries() {
    assert_eq!(truncate_chars("CPU Temp °C", 20), "CPU Temp °C");
    assert_eq!(truncate_chars("café-sensor°C", 6), "café-…");
    assert_eq!(truncate_chars("anything", 0), "");
    assert_eq!(optional_text_from_input(String::new()), None);
    assert_eq!(
        optional_text_from_input(String::from("CPU")),
        Some(String::from("CPU"))
    );
}

#[test]
fn preview_space_budget_prefers_live_panel_fit_and_falls_back_cleanly_when_none() {
    let mut cfg = PulseConfig::default();
    cfg.top_bar.apply_preset(LayoutPreset::PowerBar);
    let panel_frame = PanelFrame::default();

    // When `SettingsState::panel_fit` is None, falls back to horizontal fit at DEFAULT_PREVIEW_BUDGET_PX.
    let state_fallback = SettingsState::default();
    let ctx_fallback = SettingsContext {
        config: &cfg,
        snapshot: None,
        history_60s: &[],
        panel_frame: &panel_frame,
        visual_caches: &[],
        panel_theme_ctx: ThemeContext::cosmic_dark(),
        popup_theme_ctx: ThemeContext::cosmic_dark(),
        state: &state_fallback,
        in_flatpak: false,
    };
    let fb_plan = preview_space_budget(&ctx_fallback);
    let fb_summary = SpaceBudgetSummary::from_fit_plan(&fb_plan);
    assert!((fb_summary.budget_px - DEFAULT_PREVIEW_BUDGET_PX).abs() < f32::EPSILON);
    assert_eq!(fb_summary.orientation, PanelOrientation::Horizontal);
    assert!(
        fb_summary.fits_completely(),
        "ergonomic PowerBar ({:.1} px) should fit default {DEFAULT_PREVIEW_BUDGET_PX:.0} px ceiling",
        fb_summary.requested_px
    );

    // When `SettingsState::panel_fit` is Some(live), borrows live plan directly (horizontal or vertical).
    let live_vertical = cfg
        .top_bar
        .fit_to_budget(&cfg.units, 180.0, PanelOrientation::Vertical);
    assert!(live_vertical.shed_count() > 0);
    let state_live = SettingsState {
        panel_fit: Some(live_vertical.clone()),
        ..SettingsState::default()
    };
    let ctx_live = SettingsContext {
        config: &cfg,
        snapshot: None,
        history_60s: &[],
        panel_frame: &panel_frame,
        visual_caches: &[],
        panel_theme_ctx: ThemeContext::cosmic_dark(),
        popup_theme_ctx: ThemeContext::cosmic_dark(),
        state: &state_live,
        in_flatpak: false,
    };
    let resolved_live = preview_space_budget(&ctx_live);
    assert_eq!(*resolved_live, live_vertical);
    let live_summary = SpaceBudgetSummary::from_fit_plan(&resolved_live);
    assert_eq!(live_summary.orientation, PanelOrientation::Vertical);
    assert_eq!(live_summary.shed_count, live_vertical.shed_count());
    assert!((live_summary.budget_px - 180.0).abs() < f32::EPSILON);
    assert!(!live_summary.fits_completely());

    // Ultra-narrow live plan triggers icon fallback with all enabled pills marked shed.
    let live_fallback = cfg
        .top_bar
        .fit_to_budget(&cfg.units, 24.0, PanelOrientation::Horizontal);
    let (enabled_pills, _) = count_enabled_pills(&cfg.top_bar.items);
    assert!(live_fallback.uses_icon_fallback);
    assert_eq!(live_fallback.shed_count(), enabled_pills);
    let icon_summary = SpaceBudgetSummary::from_fit_plan(&live_fallback);
    assert!(icon_summary.uses_icon_fallback);
    assert_eq!(icon_summary.used_px, 0.0);
    assert_eq!(icon_summary.fill_ratio(), 1.0);
}

#[test]
fn space_budget_visualizer_renders_all_three_states_and_status_pills() {
    let cfg = PulseConfig::default();
    let panel_frame = PanelFrame::default();
    let state = SettingsState::default();
    let colors = TopBarColors {
        accent: Rgba8::rgb(0x4a, 0x9e, 0xff),
        ok: Rgba8::rgb(0x2e, 0xcc, 0x71),
        warn: Rgba8::rgb(0xf3, 0x9c, 0x12),
        secondary: Rgba8::rgb(0x9a, 0xa5, 0xb1),
    };

    let plans = [
        TopBarFitPlan {
            visible_indices: vec![0, 1, 2],
            shed_for_space_indices: Vec::new(),
            used_px: 420.0,
            requested_px: 420.0,
            budget_px: 540.0,
            uses_icon_fallback: false,
            orientation: PanelOrientation::Horizontal,
        },
        TopBarFitPlan {
            visible_indices: vec![0, 1, 2],
            shed_for_space_indices: vec![6, 8],
            used_px: 498.0,
            requested_px: 680.0,
            budget_px: 540.0,
            uses_icon_fallback: false,
            orientation: PanelOrientation::Horizontal,
        },
        TopBarFitPlan {
            visible_indices: Vec::new(),
            shed_for_space_indices: vec![0, 2],
            used_px: 0.0,
            requested_px: 140.0,
            budget_px: 36.0,
            uses_icon_fallback: true,
            orientation: PanelOrientation::Horizontal,
        },
    ];

    let summaries: Vec<SpaceBudgetSummary> = plans
        .iter()
        .map(SpaceBudgetSummary::from_fit_plan)
        .collect();

    let (fits_text, fits_color) = budget_status_pill(&summaries[0], colors);
    assert!(fits_text.contains("420 / 540 px"));
    assert!(fits_text.contains("Fits"));
    assert_eq!(fits_color, colors.ok);

    let (shed_text, shed_color) = budget_status_pill(&summaries[1], colors);
    assert!(shed_text.contains("680 / 540 px"));
    assert!(shed_text.contains("2 hidden for space"));
    assert_eq!(shed_color, colors.warn);

    let (fb_text, fb_color) = budget_status_pill(&summaries[2], colors);
    assert_eq!(fb_text, fl!("settings-top-bar-budget-icon-fallback"));
    assert_eq!(fb_color, colors.warn);

    for theme_ctx in [ThemeContext::cosmic_dark(), ThemeContext::cosmic_light()] {
        let ctx = SettingsContext {
            config: &cfg,
            snapshot: None,
            history_60s: &[],
            panel_frame: &panel_frame,
            visual_caches: &[],
            panel_theme_ctx: theme_ctx,
            popup_theme_ctx: theme_ctx,
            state: &state,
            in_flatpak: false,
        };
        for plan in &plans {
            let _card = render_preview_card(&ctx, plan, colors);
        }
    }
}

#[test]
fn presets_grid_and_budget_header_fit_416px_inner_width_and_honor_live_orientation() {
    // 416 px inner popover width - 4 px scrollbar margin - 20 px bento card padding = 392 px.
    let card_inner_w = 416.0_f32 - 4.0 - 20.0;

    // Row 1 holds 3 presets with two 6 px gaps; Row 2 holds 2 presets with one 6 px gap.
    let row1_tile_inner = (card_inner_w - 12.0) / 3.0 - 12.0;
    let row2_tile_inner = (card_inner_w - 6.0) / 2.0 - 12.0;
    let cfg = PulseConfig::default();

    for (idx, &preset) in LayoutPreset::ALL.iter().enumerate() {
        let label = layout_preset_display_name(preset);
        let tile_limit = if idx < 3 {
            row1_tile_inner
        } else {
            row2_tile_inner
        };
        #[allow(clippy::cast_precision_loss)]
        let est_label_px = (label.chars().count() as f32) * 6.0;
        assert!(
            est_label_px <= tile_limit,
            "preset {label:?} ({est_label_px:.1}px) overflows tile width {tile_limit:.1}px"
        );
        let (horiz_px, horiz_exceeds) = preset_estimated_extent_px(
            preset,
            &cfg.top_bar,
            cfg.units,
            DEFAULT_PREVIEW_BUDGET_PX,
            PanelOrientation::Horizontal,
        );
        assert!(horiz_px > 0);
        assert!(
            !horiz_exceeds,
            "all 5 ergonomic presets should fit default {DEFAULT_PREVIEW_BUDGET_PX:.0} px budget (got {preset:?} = {horiz_px} px)"
        );

        // Tight vertical budget flags wide presets as exceeding budget cleanly.
        let narrow_plan = preset_fit_plan(
            preset,
            &cfg.top_bar,
            cfg.units,
            60.0,
            PanelOrientation::Vertical,
        );
        assert_eq!(narrow_plan.orientation, PanelOrientation::Vertical);
        assert!(!narrow_plan.fits_completely());
    }

    // Worst-case Space Budget header row: "Panel Space" + 6 px gap + "999 / 640 px · 4 hidden for space"
    let title_chars = fl!("settings-top-bar-budget-title").chars().count();
    let worst_badge = fl!(
        "settings-top-bar-budget-shed",
        requested = 999_u32,
        budget = 640_u32,
        count = 4_usize
    );
    #[allow(clippy::cast_precision_loss)]
    let header_row_px =
        (title_chars as f32) * 6.0 + 6.0 + (worst_badge.chars().count() as f32) * 6.3 + 14.0;
    assert!(
        header_row_px <= card_inner_w,
        "budget header row {header_row_px:.1}px exceeds card inner width {card_inner_w:.1}px"
    );
}

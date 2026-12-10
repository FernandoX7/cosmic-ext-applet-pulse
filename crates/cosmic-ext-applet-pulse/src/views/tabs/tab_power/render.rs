// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Frosted-Glass COSMIC widget rendering for the Power detail tab.

use cosmic::iced::alignment::Horizontal;
use cosmic::iced::{Alignment, Length};
use cosmic::{Element, font, theme, widget};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::views::tabs::{
    TabContext, empty_state_card, kv_row, mono_text, section_card, section_card_with_accent,
    section_header, tab_scroll,
};
use crate::widgets::charts::{ThinProgressBarConfig, thin_progress_bar};
use crate::widgets::primitives::{
    badge_stat_row, hero_metric, inline_ratio_bar, single_line_text, tabular_value,
};
use crate::widgets::{muted_caption, rgba8_to_color, status_badge};

use super::model::{
    AcMainsState, BadgeModel, BatteryCardModel, DgpuPowerStatus, PowerTabModel, SystemPowerModel,
};

pub(super) fn render_power_tab<'a>(
    ctx: &TabContext<'a>,
    model: &PowerTabModel,
) -> Element<'a, Message> {
    let mut body = widget::column::with_capacity(model.batteries.len() + 2)
        .spacing(8)
        .width(Length::Fill);

    let sys = &model.system_power;
    let has_desktop_power_telemetry = sys.profile_available
        || sys.graphics_mode_badge.is_some()
        || sys.dgpu_status != DgpuPowerStatus::NoneDetected
        || sys.cpu_governor.is_some()
        || sys.cpu_epp.is_some()
        || sys.gpu_power_draw_text.is_some();

    if let Some(ref empty) = model.desktop_empty {
        if has_desktop_power_telemetry {
            // Desktop / workstation with active power/CPU/GPU telemetry: promote the System Power
            // card cleanly instead of leading with an empty "No battery detected" wall.
            let ac_badge = (model.ac_state != AcMainsState::Unknown).then_some(&model.ac_badge);
            body = body.push(render_system_power_card(sys, ac_badge));
        } else {
            body = body.push(empty_state_card(
                PulseIcon::Battery,
                empty.icon_color,
                empty.title.clone(),
                empty.subtitle.clone(),
                empty.secondary_text,
            ));
        }
    } else {
        for bat in &model.batteries {
            body = body.push(render_battery_card(ctx, bat, &model.ac_badge));
        }
        body = body.push(render_system_power_card(sys, None));
    }

    tab_scroll(body)
}

fn render_battery_card<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
    ac_badge: &BadgeModel,
) -> Element<'a, Message> {
    let right_accessory = if bat.is_primary {
        widget::row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(4)
            .push(status_badge(ac_badge.label.clone(), ac_badge.color))
            .push(status_badge(
                bat.status_badge.label.clone(),
                bat.status_badge.color,
            ))
            .into()
    } else {
        status_badge(bat.status_badge.label.clone(), bat.status_badge.color)
    };

    let mut content = widget::column::with_capacity(11)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(
            bat.icon,
            bat.icon_color,
            bat.title.clone(),
            Some(right_accessory),
        ));

    if let Some(ref hw) = bat.hardware_subtitle {
        content = content.push(single_line_text(hw.clone(), 10.5, bat.secondary_text));
    }

    content = content.push(render_battery_hero_row(bat));

    // Primary battery uses its dedicated TabChartCaches slot; secondary batteries render
    // cleanly via lightweight container progress bars without reusing the same canvas::Cache.
    let charge_bar = if bat.is_primary {
        thin_progress_bar(
            ThinProgressBarConfig::simple(
                bat.charge_ratio,
                bat.charge_bar_fill,
                bat.secondary_text,
            ),
            &ctx.ui_state.caches.power_battery_bar,
            Length::Fill,
            7.0,
        )
    } else {
        inline_ratio_bar(
            bat.charge_ratio,
            bat.charge_bar_fill,
            bat.secondary_text,
            7.0,
            false,
        )
    };
    content = content.push(charge_bar);

    if let Some(ref alert_note) = bat.low_alert_note {
        content = content.push(
            widget::text::caption(alert_note.clone())
                .size(10.5)
                .font(font::semibold())
                .class(theme::Text::Color(rgba8_to_color(bat.charge_color))),
        );
    }

    content = content.push(render_battery_details_block(ctx, bat));

    section_card_with_accent(content, bat.accent_border)
}

fn render_battery_details_block<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
) -> Element<'a, Message> {
    let mut details = widget::column::with_capacity(6)
        .spacing(6)
        .width(Length::Fill);

    if let Some(ref electrical) = bat.electrical_text {
        details = details.push(kv_row(
            fl!("tab-power-label-voltage-current"),
            electrical.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    if let Some(ref stored_full) = bat.energy_stored_full_text {
        details = details.push(kv_row(
            fl!("tab-power-label-stored-full"),
            stored_full.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    if let Some(ref design) = bat.energy_design_text {
        details = details.push(kv_row(
            fl!("tab-power-label-design-capacity"),
            design.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    // Battery health block (percentage + bar + cycle count + per-battery read-only thresholds).
    details = details.push(render_battery_health_block(ctx, bat));

    details = details.push(kv_row(
        fl!("tab-power-label-cycle-count"),
        bat.cycle_count_text.clone(),
        bat.secondary_text,
        bat.primary_text,
    ));

    if let Some(ref thresholds) = bat.thresholds_text {
        details = details.push(kv_row(
            fl!("tab-power-label-charge-thresholds"),
            thresholds.clone(),
            bat.secondary_text,
            bat.primary_text,
        ));
    }

    details.into()
}

fn render_battery_hero_row<'a>(bat: &BatteryCardModel) -> Element<'a, Message> {
    let pct_widget = hero_metric(bat.charge_text.clone(), 22.0, bat.charge_color);

    let mut right_col = widget::column::with_capacity(2)
        .spacing(2)
        .align_x(Horizontal::Right)
        .push(tabular_value(
            bat.wattage_text.clone(),
            13.0,
            bat.wattage_color,
        ));

    if let Some(ref eta) = bat.eta_text {
        right_col = right_col.push(single_line_text(eta.clone(), 10.5, bat.secondary_text));
    }

    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(pct_widget)
        .push(widget::space::horizontal().width(Length::Fill))
        .push(right_col)
        .into()
}

fn render_battery_health_block<'a>(
    ctx: &TabContext<'a>,
    bat: &BatteryCardModel,
) -> Element<'a, Message> {
    let header_row = widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(fl!("tab-power-label-battery-health"))
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(bat.secondary_text))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text(bat.health_text.clone(), 11.5, bat.health_color));

    let Some(ratio) = bat.health_ratio else {
        return header_row.into();
    };

    let bar = if bat.is_primary {
        thin_progress_bar(
            ThinProgressBarConfig::simple(ratio, bat.health_color, bat.secondary_text),
            &ctx.ui_state.caches.power_health_bar,
            Length::Fill,
            5.0,
        )
    } else {
        inline_ratio_bar(ratio, bat.health_color, bat.secondary_text, 5.0, false)
    };

    widget::column::with_capacity(2)
        .spacing(4)
        .width(Length::Fill)
        .push(header_row)
        .push(bar)
        .into()
}

fn render_system_power_card<'a>(
    sys: &SystemPowerModel,
    desktop_ac_badge: Option<&BadgeModel>,
) -> Element<'a, Message> {
    let header_right = desktop_ac_badge.map_or_else(
        || muted_caption(fl!("tab-power-badge-read-only"), sys.secondary_text),
        |ac| status_badge(ac.label.clone(), ac.color),
    );

    let mut content = widget::column::with_capacity(9)
        .spacing(7)
        .width(Length::Fill)
        .push(section_header(
            PulseIcon::Pulse,
            sys.icon_color,
            fl!("tab-power-section-system-power"),
            Some(header_right),
        ));

    if sys.profile_available || sys.has_battery {
        content = content.push(badge_stat_row(
            fl!("tab-power-label-power-profile"),
            sys.profile_badge.label.clone(),
            sys.profile_badge.color,
            sys.secondary_text,
        ));
    }

    if let Some(ref gov) = sys.cpu_governor {
        content = content.push(kv_row(
            fl!("tab-power-label-cpu-governor"),
            gov.clone(),
            sys.secondary_text,
            sys.primary_text,
        ));
    }

    if let Some(ref epp) = sys.cpu_epp {
        content = content.push(kv_row(
            fl!("tab-power-label-cpu-epp"),
            epp.clone(),
            sys.secondary_text,
            sys.primary_text,
        ));
    }

    if let Some(ref gpu_w) = sys.gpu_power_draw_text {
        content = content.push(kv_row(
            fl!("tab-power-label-gpu-power"),
            gpu_w.clone(),
            sys.secondary_text,
            sys.primary_text,
        ));
    }

    if let Some(ref gfx) = sys.graphics_mode_badge {
        content = content.push(badge_stat_row(
            fl!("tab-power-label-graphics-mode"),
            gfx.label.clone(),
            gfx.color,
            sys.secondary_text,
        ));
    }

    if sys.dgpu_status != DgpuPowerStatus::NoneDetected {
        content = content.push(badge_stat_row(
            fl!("tab-power-label-discrete-gpu"),
            sys.dgpu_badge.label.clone(),
            sys.dgpu_badge.color,
            sys.secondary_text,
        ));

        if let Some(ref detail) = sys.dgpu_detail {
            content = content.push(single_line_text(detail.clone(), 10.5, sys.secondary_text));
        }
    }

    // Only display Charge Thresholds in System Power when a battery is present, thresholds
    // are supported, AND the Battery card above did not already render the exact same row.
    if sys.has_battery && sys.thresholds_available && !sys.battery_showed_thresholds {
        content = content.push(kv_row(
            fl!("tab-power-label-charge-thresholds"),
            sys.thresholds_text.clone(),
            sys.secondary_text,
            sys.primary_text,
        ));
    }

    section_card(content)
}

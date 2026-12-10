// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Reusable Frosted-Glass-safe Bento card surfaces, COSMIC UI primitives, status badges,
//! color studio, and cached `tiny-skia` chart primitives for Pulse's COSMIC popover dashboard.
//!
//! All surface helpers read COSMIC theme layer tokens (`cosmic.background(theme.transparent)`)
//! so `libcosmic`'s native `theme.frosted_applets` Frosted Glass blur remains crisp across
//! Light, Dark, High-Contrast, and translucent desktop modes without redundant clip masks.

pub(crate) mod charts;
pub(crate) mod color_studio;
pub(crate) mod primitives;

pub(crate) use crate::visuals::rgba8_to_color;
#[allow(unused_imports)]
pub(crate) use primitives::{
    BENTO_CARD_PADDING, BENTO_GRID_GAP, bento_button_class, bento_card, bento_card_button,
    bento_card_button_with_accent, bento_card_header, bento_card_with_accent,
    bento_container_style, bento_surface_colors, muted_caption, status_badge, tinted_icon,
};

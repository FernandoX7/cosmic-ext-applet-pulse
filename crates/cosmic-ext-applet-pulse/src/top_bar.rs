// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Zero-wobble composable COSMIC panel top bar renderer (horizontal & vertical).
//!
//! Renders every configured [`pulse_config::TopBarItem`] honoring sub-field toggles,
//! 2-line stacked layouts, [`PillContainerStyle`], [`SeparatorStyle`], cached
//! [`crate::visuals`] micro-visuals, and resolved WCAG-guarded colors inside
//! non-overflowing fixed horizontal slots.

use std::borrow::Cow;
use std::fmt::Write as _;

use cosmic::applet::PanelType;
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::{
    canvas,
    scrollable::{Direction, Scrollbar},
    text::{LineHeight, Wrapping},
};
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding, Size};
use cosmic::{Core, Element, font, theme, widget};
use pulse_config::{
    ClickBehavior, PILL_BORDER_ALLOWANCE_PX, PanelOrientation, PillContainerStyle, PulseConfig,
    Rgba8, SeparatorStyle, TabId, ThemeContext, TopBarFitPlan, estimate_slot_width_px,
};

use crate::fl;
use crate::format::PanelStr;
use crate::icons::PulseIcon;
use crate::model::{PanelEntry, PanelFrame, PanelPillModel, PillSegment, VisualData};
use crate::visuals::{micro_visual, rgba8_to_color, visual_dimensions};

/// Default conservative horizontal panel wing ceiling (logical px) used before
/// `cosmic-panel` delivers explicit `suggested_bounds`. Sized to keep Pulse safely
/// inside a 1920 logical px (`4K@200%` `HiDPI`) right wing alongside 7 sibling applets.
pub(crate) const DEFAULT_HORIZONTAL_PANEL_BUDGET_PX: f32 = 540.0;

/// Default conservative vertical side-panel wing ceiling (logical px) used before
/// `cosmic-panel` delivers explicit `suggested_bounds`.
pub(crate) const DEFAULT_VERTICAL_PANEL_BUDGET_PX: f32 = 500.0;

/// Default horizontal dock headroom (logical px) when `PanelType::Dock` has no explicit bound.
pub(crate) const DEFAULT_HORIZONTAL_DOCK_BUDGET_PX: f32 = 720.0;

/// Default vertical dock headroom (logical px) when `PanelType::Dock` has no explicit bound.
pub(crate) const DEFAULT_VERTICAL_DOCK_BUDGET_PX: f32 = 640.0;

/// Safety margin subtracted from positive compositor `suggested_bounds` so `autosize_window`
/// never fights sub-pixel rounding at the panel boundary.
pub(crate) const SUGGESTED_BOUNDS_SAFETY_MARGIN_PX: f32 = 2.0;

/// Maximum logical pixel width of the inline top-bar preview strip inside the 440 px popover.
const PREVIEW_MAX_WIDTH_PX: f32 = 416.0;

/// Conservative upper-bound monospace glyph advance ratio (`advance_px / font_size_px`) used to
/// keep vertical panel readouts strictly inside narrow side-panel widths without clip-mask thrash.
const VERTICAL_CHAR_WIDTH_RATIO: f32 = 0.70;

/// Pure deterministic major-axis panel budget calculation from orientation, panel type,
/// optional compositor `suggested_bounds`, and open-popup width lock.
pub(crate) fn compute_panel_budget_from_metrics(
    is_horizontal: bool,
    panel_type: &PanelType,
    suggested_bounds: Option<Size>,
    popup_open: bool,
    popup_open_locked_budget: Option<f32>,
) -> f32 {
    let default_ceiling = match (panel_type, is_horizontal) {
        (PanelType::Dock, true) => DEFAULT_HORIZONTAL_DOCK_BUDGET_PX,
        (PanelType::Dock, false) => DEFAULT_VERTICAL_DOCK_BUDGET_PX,
        (_, true) => DEFAULT_HORIZONTAL_PANEL_BUDGET_PX,
        (_, false) => DEFAULT_VERTICAL_PANEL_BUDGET_PX,
    };

    let suggested_major = suggested_bounds.and_then(|bounds| {
        let major = if is_horizontal {
            bounds.width
        } else {
            bounds.height
        };
        (major.is_finite() && major >= 1.0).then_some(major)
    });

    let live_budget = match suggested_major {
        Some(major) => (major - SUGGESTED_BOUNDS_SAFETY_MARGIN_PX).max(0.0),
        None => default_ceiling,
    };

    if popup_open
        && let Some(locked) = popup_open_locked_budget
        && locked.is_finite()
        && locked >= 0.0
    {
        live_budget.min(locked)
    } else {
        live_budget
    }
}

/// Computes the deterministic safe major-axis layout budget (logical px) for Pulse's panel
/// strip combining live `core.applet.suggested_bounds`, conservative wing ceilings, and the
/// popup-safe width guard.
pub(crate) fn compute_panel_budget_px(
    core: &Core,
    popup_open: bool,
    popup_open_locked_budget: Option<f32>,
) -> f32 {
    compute_panel_budget_from_metrics(
        core.applet.is_horizontal(),
        &core.applet.panel_type,
        core.applet.suggested_bounds,
        popup_open,
        popup_open_locked_budget,
    )
}

/// Computes the live [`TopBarFitPlan`] for `config` against `core`'s active panel geometry,
/// live `suggested_bounds`, and popup-safe width guard.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn compute_top_bar_fit(
    core: &Core,
    config: &PulseConfig,
    popup_open: bool,
    popup_open_locked_budget: Option<f32>,
) -> TopBarFitPlan {
    compute_top_bar_fit_for_frame(core, config, None, popup_open, popup_open_locked_budget)
}

/// Computes the live [`TopBarFitPlan`] for `config`, excluding pills currently hidden at runtime
/// in `frame` (such as auto-hidden Battery on desktops, `D3SleepMode::HidePill`, or unsupported
/// VM GPU pills) so invisible pills consume `0 px` and never shed trailing visible pills.
pub(crate) fn compute_top_bar_fit_for_frame(
    core: &Core,
    config: &PulseConfig,
    frame: Option<&PanelFrame>,
    popup_open: bool,
    popup_open_locked_budget: Option<f32>,
) -> TopBarFitPlan {
    let is_horizontal = core.applet.is_horizontal();
    let orientation = if is_horizontal {
        PanelOrientation::Horizontal
    } else {
        PanelOrientation::Vertical
    };
    let budget_px = compute_panel_budget_px(core, popup_open, popup_open_locked_budget);
    let (icon_w, icon_h) = core.applet.suggested_size(true);
    let (_, pad_minor) = core.applet.suggested_padding(true);
    let icon_cross = if is_horizontal { icon_h } else { icon_w };
    let cross_axis_px = f32::from(icon_cross.saturating_add(pad_minor.saturating_mul(2)));

    let runtime_hidden = frame.map_or_else(Default::default, |f| f.runtime_hidden_flags(config));

    config.top_bar.fit_to_budget_with_visibility(
        &config.units,
        budget_px,
        orientation,
        cross_axis_px,
        &runtime_hidden,
    )
}

/// Computes the total horizontal width in logical pixels of currently visible items in `frame`
/// (optionally constrained to `fit`, used to anchor floating popovers centered under the bar).
pub(crate) fn visible_horizontal_bar_width_px(
    frame: &PanelFrame,
    fit: Option<&TopBarFitPlan>,
) -> f32 {
    let config = frame.config.as_ref();
    let visible = match fit {
        Some(plan) => collect_visible_entries_for_fit(&frame.entries, plan),
        None => collect_visible_entries(&frame.entries),
    };
    if visible.is_empty() {
        return 0.0;
    }

    let top_bar = &config.top_bar;
    let style = top_bar.container_style;
    let scale = top_bar.font_scale.scale_factor();
    let pad = top_bar.effective_pill_padding();
    let item_padding = match style {
        PillContainerStyle::Individual => pad,
        PillContainerStyle::Unified => pad / 2,
        PillContainerStyle::Borderless => 2,
    };
    let min_pill_w =
        (14.0 * scale).round() + f32::from(item_padding) * 2.0 + PILL_BORDER_ALLOWANCE_PX;

    let mut total = 0.0_f32;
    for &idx in &visible {
        let base = top_bar.items.get(idx).map_or(0.0, |item| {
            estimate_slot_width_px(item, top_bar.font_scale, &config.units, item_padding)
        });
        total += match &frame.entries[idx] {
            PanelEntry::Separator(_) => base,
            PanelEntry::Pill(_) => (base + PILL_BORDER_ALLOWANCE_PX).max(min_pill_w),
        };
    }

    if style == PillContainerStyle::Individual && visible.len() > 1 {
        #[allow(clippy::cast_precision_loss)]
        {
            total += (visible.len() - 1) as f32 * 4.0;
        }
    } else if style == PillContainerStyle::Unified {
        total += f32::from(pad) * 2.0;
        if rgba8_to_color(frame.unified_border).a > 0.01 {
            total += 2.0;
        }
    }

    (total + 4.0).ceil()
}

/// Computes non-overflowing 2-line stacked font size bounded by `inner_pill_height`.
fn compute_stacked_font_px(scale: f32, inner_pill_height: f32) -> f32 {
    let max_fit = ((inner_pill_height - 2.0) / 2.25).max(7.5);
    (9.2 * scale).clamp(7.5, 12.5).min(max_fit)
}

/// Computes inner pill width inside a vertical side-panel bar so Unified container padding
/// and borders never clip child pill buttons.
fn compute_vertical_inner_pill_width(
    pill_w: f32,
    unified_pad_x: u16,
    style: PillContainerStyle,
) -> f32 {
    match style {
        PillContainerStyle::Unified => {
            let chrome = f32::from(unified_pad_x) * 2.0 + PILL_BORDER_ALLOWANCE_PX;
            (pill_w - chrome).max(10.0).min(pill_w)
        }
        PillContainerStyle::Individual | PillContainerStyle::Borderless => pill_w,
    }
}

/// Computed geometry and typography budget for pills inside a vertical side panel.
#[derive(Debug, Clone, Copy, PartialEq)]
struct VerticalPillMetrics {
    pill_w: f32,
    unified_pad_x: u16,
    unified_pad_y: u16,
    inner_pill_w: f32,
    pad_x: u16,
    pad_y: u16,
    content_w: f32,
    icon_px: f32,
    font_px: f32,
    max_chars: usize,
}

/// Computes non-overflowing vertical side-panel pill metrics bounded strictly by `panel_width`.
fn compute_vertical_pill_metrics(
    panel_width: f32,
    suggested_icon_px: f32,
    scale: f32,
    style: PillContainerStyle,
) -> VerticalPillMetrics {
    let safe_panel_w = panel_width.max(16.0).floor();
    let pill_w = if safe_panel_w >= 28.0 {
        (safe_panel_w - 4.0)
            .max(suggested_icon_px.min(safe_panel_w))
            .min(safe_panel_w)
            .floor()
    } else {
        safe_panel_w
    };
    let (unified_pad_x, unified_pad_y) = if pill_w <= 24.0 {
        (1_u16, 3_u16)
    } else {
        (2_u16, 4_u16)
    };
    let inner_pill_w = compute_vertical_inner_pill_width(pill_w, unified_pad_x, style);
    let (pad_x, pad_y) = if inner_pill_w <= 24.0 {
        (1_u16, 3_u16)
    } else {
        (2_u16, 4_u16)
    };
    let content_w = (inner_pill_w - f32::from(pad_x) * 2.0 - PILL_BORDER_ALLOWANCE_PX).max(6.0);
    let icon_px = (14.0 * scale)
        .min(suggested_icon_px.max(8.0))
        .min(content_w)
        .floor()
        .max(6.0)
        .min(content_w);

    let desired_font = (8.5 * scale).clamp(7.0, 10.5);
    let min_font = (content_w / (2.0 * VERTICAL_CHAR_WIDTH_RATIO)).clamp(4.5, 6.5);
    let max_font_for_three_chars =
        (content_w / (3.0 * VERTICAL_CHAR_WIDTH_RATIO)).clamp(min_font, 10.5);
    let font_px = desired_font.min(max_font_for_three_chars);

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let max_chars = ((content_w / (font_px * VERTICAL_CHAR_WIDTH_RATIO)).floor() as usize).max(1);

    VerticalPillMetrics {
        pill_w,
        unified_pad_x,
        unified_pad_y,
        inner_pill_w,
        pad_x,
        pad_y,
        content_w,
        icon_px,
        font_px,
        max_chars,
    }
}

/// Computes the total vertical height in logical pixels of currently visible items in `frame`
/// (optionally constrained to `fit`, used to anchor floating popovers alongside a side panel).
pub(crate) fn visible_vertical_bar_height_px(
    frame: &PanelFrame,
    fit: Option<&TopBarFitPlan>,
    suggested_icon_px: f32,
    panel_width: f32,
) -> f32 {
    let config = frame.config.as_ref();
    let visible = match fit {
        Some(plan) => collect_visible_entries_for_fit(&frame.entries, plan),
        None => collect_visible_entries(&frame.entries),
    };
    if visible.is_empty() {
        return 0.0;
    }

    let top_bar = &config.top_bar;
    let style = top_bar.container_style;
    let scale = top_bar.font_scale.scale_factor();
    let metrics = compute_vertical_pill_metrics(panel_width, suggested_icon_px, scale, style);
    let line_h = (metrics.font_px * 1.05).ceil();
    let visual_cross = metrics.content_w.floor();

    let mut total = 0.0_f32;
    for &idx in &visible {
        total += match &frame.entries[idx] {
            PanelEntry::Separator(SeparatorStyle::Gap) => 6.0,
            PanelEntry::Separator(SeparatorStyle::Pipe | SeparatorStyle::Dot) => 5.0,
            PanelEntry::Pill(pill) => {
                let mut child_h = 0.0_f32;
                let mut children = 0_usize;

                let show_custom_label = pill.label.is_some()
                    && (pill.icon.is_none()
                        || (pill.target_tab == TabId::Sensors
                            && pill.active_segments().len() <= 1));
                if pill.icon.is_some() {
                    child_h += metrics.icon_px;
                    children += 1;
                }
                if show_custom_label {
                    child_h += line_h;
                    children += 1;
                }

                if !matches!(pill.visual, VisualData::None) {
                    let (_, vis_h) = visual_dimensions(&pill.visual, scale, false, visual_cross);
                    child_h += vis_h;
                    children += 1;
                }

                let text_lines = pill.active_segments().len().min(2);
                if text_lines > 0 {
                    #[allow(clippy::cast_precision_loss)]
                    {
                        child_h += text_lines as f32 * line_h;
                    }
                    children += text_lines;
                }

                #[allow(clippy::cast_precision_loss)]
                let spacing = children.saturating_sub(1) as f32 * 2.0;
                (f32::from(metrics.pad_y) * 2.0 + child_h + spacing + PILL_BORDER_ALLOWANCE_PX)
                    .max(metrics.icon_px + f32::from(metrics.pad_y) * 2.0)
            }
        };
    }

    if visible.len() > 1 {
        let col_spacing = match style {
            PillContainerStyle::Individual => 4.0,
            PillContainerStyle::Unified | PillContainerStyle::Borderless => 2.0,
        };
        #[allow(clippy::cast_precision_loss)]
        {
            total += (visible.len() - 1) as f32 * col_spacing;
        }
    }

    if style == PillContainerStyle::Unified {
        total += f32::from(metrics.unified_pad_y) * 2.0;
        if rgba8_to_color(frame.unified_border).a > 0.01 {
            total += 2.0;
        }
    }

    // Outer container padding [2, 0]
    (total + 4.0).ceil()
}

/// Returns `raw` borrowed when it already fits in `max_chars`, or a semantically compacted owned
/// copy guaranteed to fit strictly within `max_chars` Unicode characters.
fn fit_vertical_text(raw: &str, max_chars: usize) -> Cow<'_, str> {
    if raw.chars().count() <= max_chars {
        Cow::Borrowed(raw)
    } else {
        Cow::Owned(compact_vertical_segment(raw, max_chars).as_str().to_owned())
    }
}

/// Truncates `s` to at most `max_chars` Unicode scalar values into a stack [`PanelStr`].
fn truncate_chars(s: &str, max_chars: usize) -> PanelStr {
    let mut out = PanelStr::new();
    let end = s
        .char_indices()
        .nth(max_chars)
        .map_or(s.len(), |(byte_idx, _)| byte_idx);
    out.push_str_trunc(&s[..end]);
    out
}

/// Removes decimal places from the first numeric literal in `s`:
/// when `keep_one_decimal` is true, `"1.25V"` -> `"1.2V"` and single-decimal strings stay unchanged;
/// when `false`, all fractional digits are stripped (`"12.4M"` -> `"12M"`).
fn trim_decimal_digits(s: &str, keep_one_decimal: bool) -> PanelStr {
    let Some(dot_idx) = s.find('.') else {
        return PanelStr::from_str_trunc(s);
    };
    let rest = &s[dot_idx + 1..];
    let digit_bytes = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digit_bytes == 0 || (keep_one_decimal && digit_bytes <= 1) {
        return PanelStr::from_str_trunc(s);
    }

    let mut out = PanelStr::new();
    out.push_str_trunc(&s[..dot_idx]);
    if keep_one_decimal {
        out.push_str_trunc(".");
        out.push_str_trunc(&rest[..1]);
    }
    out.push_str_trunc(&rest[digit_bytes..]);
    out
}

/// Promotes a 4-char 3-digit value + unit (`"512M"`, `"590M"`, `"980M"`, `"500b"`) into a <=3-char
/// next-unit form (`".5G"`, `".6G"`, `"1G"`, `".5K"`) so XS vertical panels keep meaningful units
/// without clipping.
fn promote_three_digit_unit(s: &str) -> Option<PanelStr> {
    let bytes = s.as_bytes();
    if bytes.len() != 4 || !bytes[..3].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let next_unit = match bytes[3] {
        b'B' | b'b' => 'K',
        b'K' => 'M',
        b'M' => 'G',
        b'G' => 'T',
        _ => return None,
    };
    let val: u16 = s[..3].parse().ok()?;
    let rounded_tenths = (val + 50) / 100;
    let mut out = PanelStr::new();
    if rounded_tenths >= 10 {
        let _ = write!(out, "1{next_unit}");
    } else {
        let tenths = rounded_tenths.clamp(1, 9);
        let _ = write!(out, ".{tenths}{next_unit}");
    }
    Some(out)
}

/// Semantically compacts a formatted horizontal telemetry segment so it fits strictly within
/// `max_chars` characters on narrow vertical COSMIC side panels (`22–46 px` inner width).
fn compact_vertical_segment(raw: &str, max_chars: usize) -> PanelStr {
    let max_chars = max_chars.max(1);
    if raw.chars().count() <= max_chars {
        return PanelStr::from_str_trunc(raw);
    }

    // Step 1: Compact verbose unit suffixes while preserving telemetry meaning.
    let mut cur = compact_verbose_units(raw, max_chars);
    if cur.chars().count() <= max_chars {
        return cur;
    }

    // Step 2: Trim multi-decimal precision first (`"1.25V"` -> `"1.2V"`, `"0.42"` -> `"0.4"`).
    let one_dec = trim_decimal_digits(cur.as_str(), true);
    if one_dec.as_str() != cur.as_str() {
        cur = one_dec;
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    // Step 3: Drop remaining fractional digits (`"↓12.4M"` -> `"↓12M"`, `"52.4°C"` -> `"52°C"`).
    let no_dec = trim_decimal_digits(cur.as_str(), false);
    if no_dec.as_str() != cur.as_str() {
        cur = no_dec;
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    // Step 4: Drop secondary qualifiers in priority order until within `max_chars`.
    if let Some(stem) = cur
        .as_str()
        .strip_suffix("°C")
        .or_else(|| cur.as_str().strip_suffix("°F"))
    {
        let mut deg_only = PanelStr::from_str_trunc(stem);
        deg_only.push_str_trunc("°");
        cur = deg_only;
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    if let Some(stripped) = cur.as_str().strip_prefix("S:") {
        cur = PanelStr::from_str_trunc(stripped);
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    if let Some(stripped) = cur
        .as_str()
        .strip_prefix('↓')
        .or_else(|| cur.as_str().strip_prefix('↑'))
    {
        cur = PanelStr::from_str_trunc(stripped);
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    if max_chars == 3
        && let Some(promoted) = promote_three_digit_unit(cur.as_str())
    {
        return promoted;
    }

    if let Some(stripped) = cur
        .as_str()
        .strip_suffix('%')
        .or_else(|| cur.as_str().strip_suffix('°'))
        .or_else(|| cur.as_str().strip_suffix('W'))
    {
        cur = PanelStr::from_str_trunc(stripped);
        if cur.chars().count() <= max_chars {
            return cur;
        }
    }

    // Step 5: Hard UTF-8 character cap so overflow is mathematically impossible.
    truncate_chars(cur.as_str(), max_chars)
}

/// Throughput rate suffix replacements for narrow vertical panels (`"↓12.4 MiB/s"` -> `"↓12.4M"`).
const VERTICAL_RATE_REPLACEMENTS: &[(&str, &str)] = &[
    (" TiB/s", "T"),
    (" TB/s", "T"),
    (" Tbps", "T"),
    (" GiB/s", "G"),
    (" GB/s", "G"),
    (" Gbps", "G"),
    (" MiB/s", "M"),
    (" MB/s", "M"),
    (" Mbps", "M"),
    (" KiB/s", "K"),
    (" kB/s", "K"),
    (" KB/s", "K"),
    (" Kbps", "K"),
    (" B/s", "B"),
    (" bps", "b"),
];

/// Composite byte/count suffixes for slash-separated segments (`"17.3/32GiB"` -> `"17.3G"`).
const VERTICAL_SIZE_SUFFIXES: &[(&str, &str)] = &[
    ("TiB", "T"),
    ("GiB", "G"),
    ("MiB", "M"),
    ("KiB", "K"),
    ("TB", "T"),
    ("GB", "G"),
    ("MB", "M"),
    ("kB", "K"),
    ("KB", "K"),
    ("B", "B"),
    ("k", "k"),
];

/// Standalone byte & frequency suffixes (`"17.3GiB"` -> `"17.3G"`, `"4.2GHz"` -> `"4.2G"`).
const VERTICAL_UNIT_REPLACEMENTS: &[(&str, &str)] = &[
    ("TiB", "T"),
    ("GiB", "G"),
    ("MiB", "M"),
    ("KiB", "K"),
    ("TB", "T"),
    ("GB", "G"),
    ("MB", "M"),
    ("kB", "K"),
    ("KB", "K"),
    ("GHz", "G"),
    ("MHz", "M"),
];

fn compact_verbose_units(raw: &str, max_chars: usize) -> PanelStr {
    for &(suffix, short) in VERTICAL_RATE_REPLACEMENTS {
        if let Some(prefix) = raw.strip_suffix(suffix) {
            let mut out = PanelStr::from_str_trunc(prefix);
            out.push_str_trunc(short);
            return out;
        }
    }

    // Fan RPM strings: `"2400/2200RPM"` -> `"2.4k"`, `"950RPM"` -> `"950"`, `"--RPM"` -> `"--"`.
    if let Some(stem) = raw.strip_suffix("RPM") {
        let first = stem.split('/').next().unwrap_or(stem);
        if let Ok(rpm) = first.parse::<u32>() {
            let mut out = PanelStr::new();
            if rpm >= 1_000 {
                #[allow(clippy::cast_precision_loss)]
                let k = rpm as f32 / 1_000.0;
                if rpm >= 10_000 {
                    let _ = write!(out, "{k:.0}k");
                } else {
                    let _ = write!(out, "{k:.1}k");
                }
            } else {
                let _ = write!(out, "{rpm}");
            }
            return out;
        }
        return PanelStr::from_str_trunc(first);
    }

    // Slash-separated composites (`"17.3/32GiB"`, `"2.4/2.2k"`, `"--/--"`).
    if let Some((left, right)) = raw.split_once('/') {
        for &(suffix, short) in VERTICAL_SIZE_SUFFIXES {
            if let Some(right_num) = right.strip_suffix(suffix) {
                let mut combined = PanelStr::from_str_trunc(left);
                combined.push_str_trunc("/");
                combined.push_str_trunc(right_num);
                combined.push_str_trunc(short);
                if combined.chars().count() <= max_chars {
                    return combined;
                }
                let mut primary = PanelStr::from_str_trunc(left);
                if !left.ends_with(short) {
                    primary.push_str_trunc(short);
                }
                return primary;
            }
        }
        return PanelStr::from_str_trunc(left);
    }

    for &(suffix, short) in VERTICAL_UNIT_REPLACEMENTS {
        if let Some(prefix) = raw.strip_suffix(suffix) {
            let mut out = PanelStr::from_str_trunc(prefix);
            out.push_str_trunc(short);
            return out;
        }
    }

    // Battery duration `"3h45m"` -> `"3h"` (strictly numeric so labels like `"ChipRam"` stay intact).
    if let Some(stem) = raw.strip_suffix('m')
        && let Some((hours, mins)) = stem.split_once('h')
        && !hours.is_empty()
        && !mins.is_empty()
        && hours.bytes().all(|b| b.is_ascii_digit())
        && mins.bytes().all(|b| b.is_ascii_digit())
    {
        let mut out = PanelStr::from_str_trunc(hours);
        out.push_str_trunc("h");
        return out;
    }

    PanelStr::from_str_trunc(raw)
}

/// Renders an inert, horizontally scrollable miniature preview of the user's configured
/// horizontal COSMIC top bar over their active panel backdrop (`panel_theme_ctx.bg_base`).
///
/// Every pill button in the preview is inert (never closes the popover or switches tabs).
/// When all pills are disabled or hidden, renders a compact fallback Pulse icon + label so
/// the preview strip is never blank.
pub(crate) fn view_top_bar_preview<'a, M: Clone + 'static>(
    frame: &'a PanelFrame,
    caches: &'a [canvas::Cache],
    config: &'a PulseConfig,
    panel_theme_ctx: ThemeContext,
    on_noop: M,
) -> Element<'a, M> {
    let _ = on_noop;
    let visible_indices = collect_visible_entries(&frame.entries);

    let strip_inner: Element<'a, M> = if visible_indices.is_empty() {
        let icon_color = panel_theme_ctx.accent;
        let text_color = rgba8_to_color(panel_theme_ctx.on_bg);
        widget::container(
            widget::row::with_capacity(2)
                .align_y(Alignment::Center)
                .spacing(6)
                .push(tinted_icon(PulseIcon::Pulse, icon_color, 16.0))
                .push(
                    widget::text::caption(fl!("panel-all-pills-hidden"))
                        .size(11.5)
                        .wrapping(Wrapping::None)
                        .class(theme::Text::Color(text_color)),
                ),
        )
        .height(Length::Fixed(36.0))
        .padding([0, 8])
        .align_y(Vertical::Center)
        .into()
    } else {
        render_horizontal_bar_inner(
            config,
            frame,
            &visible_indices,
            caches,
            None,
            false,
            16.0,
            36.0,
            |_, _| None,
        )
    };

    let scroller = widget::scrollable(
        widget::container(strip_inner)
            .padding([4, 6])
            .align_y(Vertical::Center),
    )
    .direction(Direction::Horizontal(
        Scrollbar::new().width(4).scroller_width(4).spacing(2),
    ))
    .width(Length::Shrink)
    .height(Length::Shrink);

    let bg_color = rgba8_to_color(panel_theme_ctx.bg_base);
    let border_base = rgba8_to_color(panel_theme_ctx.on_bg);
    let border_color = Color {
        a: if panel_theme_ctx.is_dark { 0.20 } else { 0.16 },
        ..border_base
    };

    widget::container(scroller)
        .width(Length::Fill)
        .max_width(PREVIEW_MAX_WIDTH_PX)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .padding([2, 2])
        .class(theme::Container::custom(move |_| {
            cosmic::iced::widget::container::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                snap: true,
                ..Default::default()
            }
        }))
        .into()
}

/// Renders the entire Pulse panel bar wrapped in `core.applet.autosize_window(...)`,
/// strictly honoring `fit` so Pulse never exceeds its available panel space budget.
#[allow(clippy::too_many_arguments)]
pub(crate) fn view_top_bar<'a, Message: Clone + 'static>(
    core: &'a Core,
    frame: &'a PanelFrame,
    fit: &TopBarFitPlan,
    visual_caches: &'a [canvas::Cache],
    active_pill: Option<usize>,
    popup_open: bool,
    on_pill_click: impl Fn(usize, TabId) -> Message + Copy + 'static,
    on_fallback_click: Message,
) -> Element<'a, Message> {
    let config = frame.config.as_ref();
    let visible_indices = collect_visible_entries_for_fit(&frame.entries, fit);

    if fit.uses_icon_fallback || visible_indices.is_empty() {
        return render_fallback_icon(core, popup_open, on_fallback_click);
    }

    let is_horizontal = core.applet.is_horizontal();
    let (icon_w, icon_h) = core.applet.suggested_size(true);
    let (pad_major, pad_minor) = core.applet.suggested_padding(true);

    let bar_content: Element<'a, Message> = if is_horizontal {
        let panel_height = f32::from(icon_h.saturating_add(pad_minor.saturating_mul(2)));
        render_horizontal_bar(
            config,
            frame,
            &visible_indices,
            visual_caches,
            active_pill,
            popup_open,
            f32::from(icon_h),
            panel_height,
            on_pill_click,
        )
    } else {
        let panel_width = f32::from(icon_w.saturating_add(pad_minor.saturating_mul(2)));
        render_vertical_bar(
            config,
            frame,
            &visible_indices,
            visual_caches,
            active_pill,
            popup_open,
            f32::from(icon_w),
            panel_width,
            f32::from(pad_major),
            on_pill_click,
        )
    };

    core.applet.autosize_window(bar_content).into()
}

/// Filters `entries` to visible pills and collapses leading, trailing, or consecutive separators.
pub(crate) fn collect_visible_entries(entries: &[PanelEntry]) -> Vec<usize> {
    let mut out = Vec::with_capacity(entries.len());
    let mut last_was_pill = false;
    let mut pending_sep: Option<usize> = None;

    for (idx, entry) in entries.iter().enumerate() {
        match entry {
            PanelEntry::Pill(pill) if pill.visible => {
                if let Some(sep_idx) = pending_sep.take() {
                    out.push(sep_idx);
                }
                out.push(idx);
                last_was_pill = true;
            }
            PanelEntry::Pill(_) => {}
            PanelEntry::Separator(_) => {
                if last_was_pill && pending_sep.is_none() {
                    pending_sep = Some(idx);
                }
            }
        }
    }

    out
}

/// Filters `entries` strictly to `fit.visible_indices`, excluding runtime-hidden pills and
/// collapsing any separators orphaned by runtime hiding.
pub(crate) fn collect_visible_entries_for_fit(
    entries: &[PanelEntry],
    fit: &TopBarFitPlan,
) -> Vec<usize> {
    if fit.uses_icon_fallback || fit.visible_indices.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(fit.visible_indices.len());
    let mut last_was_pill = false;
    let mut pending_sep: Option<usize> = None;

    for &idx in &fit.visible_indices {
        let Some(entry) = entries.get(idx) else {
            continue;
        };
        match entry {
            PanelEntry::Pill(pill) if pill.visible => {
                if let Some(sep_idx) = pending_sep.take() {
                    out.push(sep_idx);
                }
                out.push(idx);
                last_was_pill = true;
            }
            PanelEntry::Pill(_) => {}
            PanelEntry::Separator(_) => {
                if last_was_pill && pending_sep.is_none() {
                    pending_sep = Some(idx);
                }
            }
        }
    }

    out
}

/// Visual active-highlight mode for the top bar while the popover is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopBarActiveVisual {
    /// Popover is closed; no active highlight.
    Closed,
    /// `JumpToTab`: highlight only the active pill corresponding to the viewed tab (if any).
    SinglePill(Option<usize>),
    /// `OpenOverview`: the entire Pulse bar operates as a single unified popover toggle.
    WholeBar,
}

/// Per-pill visual highlight and AccessKit selection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PillActiveState {
    visual: bool,
    a11y_selected: bool,
}

const fn resolve_top_bar_active_visual(
    popup_open: bool,
    active_pill: Option<usize>,
    click_behavior: ClickBehavior,
) -> TopBarActiveVisual {
    if !popup_open {
        TopBarActiveVisual::Closed
    } else if matches!(click_behavior, ClickBehavior::OpenOverview) {
        TopBarActiveVisual::WholeBar
    } else {
        TopBarActiveVisual::SinglePill(active_pill)
    }
}

const fn resolve_pill_active_state(
    item_index: usize,
    active_visual: TopBarActiveVisual,
    container_style: PillContainerStyle,
) -> PillActiveState {
    match active_visual {
        TopBarActiveVisual::Closed => PillActiveState {
            visual: false,
            a11y_selected: false,
        },
        TopBarActiveVisual::SinglePill(active_idx) => {
            let active = matches!(active_idx, Some(idx) if idx == item_index);
            PillActiveState {
                visual: active,
                a11y_selected: active,
            }
        }
        // Individual capsules highlight together as one unified group; Unified and Borderless
        // render a single outer bar highlight instead of per-pill inner borders.
        TopBarActiveVisual::WholeBar => PillActiveState {
            visual: matches!(container_style, PillContainerStyle::Individual),
            a11y_selected: true,
        },
    }
}

/// Accessible action/state description for top-bar pill buttons.
///
/// Compensates for `libcosmic@3479b2fd`'s `Button::a11y_nodes` not forwarding `self.selected`
/// into AccessKit node state so screen readers always announce active/open popover state.
fn pill_a11y_description(
    is_active_pill: bool,
    popup_open: bool,
    click_behavior: ClickBehavior,
) -> String {
    if popup_open {
        match click_behavior {
            ClickBehavior::OpenOverview => fl!("panel-pill-desc-open-close"),
            ClickBehavior::JumpToTab(_) if is_active_pill => fl!("panel-pill-desc-selected"),
            ClickBehavior::JumpToTab(_) => fl!("panel-pill-desc-switch-tab"),
        }
    } else {
        fl!("panel-pill-desc-open")
    }
}

fn render_fallback_icon<Message: Clone + 'static>(
    core: &Core,
    popup_open: bool,
    on_click: Message,
) -> Element<'_, Message> {
    let button = core
        .applet
        .icon_button_from_handle(PulseIcon::Pulse.handle())
        .name(fl!("panel-fallback-name"))
        .description(if popup_open {
            fl!("panel-pill-desc-open-close")
        } else {
            fl!("panel-pill-desc-open")
        })
        .selected(popup_open)
        .on_press(on_click);
    core.applet.autosize_window(button).into()
}

#[allow(clippy::too_many_arguments)]
fn render_horizontal_bar<'a, Message: Clone + 'static>(
    config: &'a PulseConfig,
    frame: &'a PanelFrame,
    visible_indices: &[usize],
    visual_caches: &'a [canvas::Cache],
    active_pill: Option<usize>,
    popup_open: bool,
    suggested_icon_px: f32,
    panel_height: f32,
    on_pill_click: impl Fn(usize, TabId) -> Message + Copy + 'static,
) -> Element<'a, Message> {
    render_horizontal_bar_inner(
        config,
        frame,
        visible_indices,
        visual_caches,
        active_pill,
        popup_open,
        suggested_icon_px,
        panel_height,
        move |idx, tab| Some(on_pill_click(idx, tab)),
    )
}

#[allow(clippy::too_many_arguments)]
fn render_horizontal_bar_inner<'a, Message: Clone + 'static>(
    config: &'a PulseConfig,
    frame: &'a PanelFrame,
    visible_indices: &[usize],
    visual_caches: &'a [canvas::Cache],
    active_pill: Option<usize>,
    popup_open: bool,
    suggested_icon_px: f32,
    panel_height: f32,
    on_pill_click: impl Fn(usize, TabId) -> Option<Message> + Copy + 'static,
) -> Element<'a, Message> {
    let top_bar = &config.top_bar;
    let style = top_bar.container_style;
    let scale = top_bar.font_scale.scale_factor();
    let pad = top_bar.effective_pill_padding();
    let radius = top_bar.effective_pill_radius();
    let item_padding = match style {
        PillContainerStyle::Individual => pad,
        PillContainerStyle::Unified => pad / 2,
        PillContainerStyle::Borderless => 2,
    };

    let pill_height = (panel_height - 4.0)
        .max(suggested_icon_px.max(18.0))
        .round();
    let unified_has_border =
        style == PillContainerStyle::Unified && rgba8_to_color(frame.unified_border).a > 0.01;
    let inner_pill_height = if unified_has_border {
        (pill_height - 2.0).max(16.0)
    } else {
        pill_height
    };
    let icon_px = (14.0 * scale).min(suggested_icon_px.max(12.0)).round();
    let mono_font = font::mono();
    let single_font_px = (11.0 * scale).clamp(9.0, 15.0);
    let stacked_font_px = compute_stacked_font_px(scale, inner_pill_height);

    let active_visual =
        resolve_top_bar_active_visual(popup_open, active_pill, config.click_behavior);
    let whole_bar_active = active_visual == TopBarActiveVisual::WholeBar;

    let mut row = widget::row::with_capacity(visible_indices.len())
        .align_y(Alignment::Center)
        .spacing(match style {
            PillContainerStyle::Individual => 4,
            PillContainerStyle::Unified | PillContainerStyle::Borderless => 0,
        });

    for &entry_idx in visible_indices {
        match &frame.entries[entry_idx] {
            PanelEntry::Separator(sep_style) => {
                let slot_w = top_bar.items.get(entry_idx).map_or(8.0, |item| {
                    estimate_slot_width_px(item, top_bar.font_scale, &config.units, item_padding)
                });
                row = row.push(render_horizontal_separator(
                    *sep_style,
                    slot_w,
                    inner_pill_height,
                    frame.separator_color,
                ));
            }
            PanelEntry::Pill(pill) => {
                let slot_w = (top_bar.items.get(pill.item_index).map_or(48.0, |item| {
                    estimate_slot_width_px(item, top_bar.font_scale, &config.units, item_padding)
                }) + PILL_BORDER_ALLOWANCE_PX)
                    .max(icon_px + f32::from(item_padding) * 2.0 + PILL_BORDER_ALLOWANCE_PX);

                let cache = visual_caches.get(pill.item_index);
                let active_state = resolve_pill_active_state(pill.item_index, active_visual, style);

                let pill_el = render_horizontal_pill(
                    pill,
                    cache,
                    slot_w,
                    inner_pill_height,
                    item_padding,
                    radius,
                    style,
                    scale,
                    icon_px,
                    mono_font,
                    single_font_px,
                    stacked_font_px,
                    active_state,
                    pill_a11y_description(
                        active_state.a11y_selected,
                        popup_open,
                        config.click_behavior,
                    ),
                    on_pill_click(pill.item_index, pill.target_tab),
                );
                row = row.push(pill_el);
            }
        }
    }

    let wrapped = wrap_horizontal_bar_container(
        row.into(),
        style,
        frame,
        pad,
        pill_height,
        radius,
        whole_bar_active,
    );

    widget::container(wrapped)
        .height(Length::Fixed(panel_height))
        .align_y(Vertical::Center)
        .padding([0, 2])
        .into()
}

fn wrap_horizontal_bar_container<'a, Message: 'a>(
    row: Element<'a, Message>,
    style: PillContainerStyle,
    frame: &PanelFrame,
    pad: u16,
    pill_height: f32,
    radius: f32,
    whole_bar_active: bool,
) -> Element<'a, Message> {
    match style {
        PillContainerStyle::Unified => {
            let bg = rgba8_to_color(frame.unified_bg);
            let border_color = rgba8_to_color(frame.unified_border);
            widget::container(row)
                .padding([0, pad])
                .height(Length::Fixed(pill_height))
                .align_y(Vertical::Center)
                .class(theme::Container::custom(move |theme| {
                    unified_bar_container_style(theme, bg, border_color, radius, whole_bar_active)
                }))
                .into()
        }
        PillContainerStyle::Borderless if whole_bar_active => widget::container(row)
            .height(Length::Fixed(pill_height))
            .align_y(Vertical::Center)
            .class(theme::Container::custom(borderless_active_bar_style))
            .into(),
        PillContainerStyle::Individual | PillContainerStyle::Borderless => row,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_horizontal_pill<'a, Message: Clone + 'static>(
    pill: &'a PanelPillModel,
    cache: Option<&'a canvas::Cache>,
    slot_w: f32,
    pill_height: f32,
    item_padding: u16,
    radius: f32,
    container_style: PillContainerStyle,
    scale: f32,
    icon_px: f32,
    mono_font: font::Font,
    single_font_px: f32,
    stacked_font_px: f32,
    active_state: PillActiveState,
    a11y_description: String,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let gap = (4.0 * scale).round().max(2.0) as u16;
    let mut inner = widget::row::with_capacity(4)
        .align_y(Alignment::Center)
        .spacing(gap);

    if let Some((icon_kind, color)) = pill.icon {
        inner = inner.push(tinted_icon(icon_kind, color, icon_px));
    }

    if let Some((ref label, color)) = pill.label {
        inner = inner.push(
            widget::text(label.as_str())
                .font(mono_font)
                .size(single_font_px)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(color))),
        );
    }

    if let Some(cache) = cache
        && let Some(vis) = micro_visual(
            pill.visual,
            cache,
            scale,
            true,
            (pill_height - 4.0).max(12.0),
        )
    {
        inner = inner.push(vis);
    }

    let segs = pill.active_segments();
    if !segs.is_empty() {
        inner = inner.push(render_segments(
            segs,
            pill.stacked_two_line,
            mono_font,
            single_font_px,
            stacked_font_px,
            gap,
        ));
    }

    let centered = widget::container(inner)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let pill_bg = rgba8_to_color(pill.pill_bg);
    let pill_border = rgba8_to_color(pill.pill_border);
    let inner_radius = match container_style {
        PillContainerStyle::Individual => radius,
        PillContainerStyle::Unified => (radius - 2.0).max(2.0),
        PillContainerStyle::Borderless => 6.0,
    };

    let mut btn = widget::button::custom(centered)
        .name(pill.a11y_summary.as_str())
        .description(a11y_description)
        .selected(active_state.a11y_selected)
        .width(Length::Fixed(slot_w))
        .height(Length::Fixed(pill_height))
        .padding(Padding::from([0, item_padding]))
        .class(pill_button_class(
            container_style,
            pill_bg,
            pill_border,
            inner_radius,
            active_state.visual,
        ));
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

fn render_segments<'a, Message: 'a>(
    segs: &'a [PillSegment],
    stacked_two_line: bool,
    mono_font: font::Font,
    single_font_px: f32,
    stacked_font_px: f32,
    gap: u16,
) -> Element<'a, Message> {
    if stacked_two_line && segs.len() >= 2 {
        let mid = segs.len().div_ceil(2);
        let line1 = render_segment_row(
            &segs[..mid],
            mono_font,
            stacked_font_px,
            gap.min(3),
            LineHeight::Relative(1.05),
        );
        let line2 = render_segment_row(
            &segs[mid..],
            mono_font,
            stacked_font_px,
            gap.min(3),
            LineHeight::Relative(1.05),
        );
        widget::column::with_capacity(2)
            .push(line1)
            .push(line2)
            .spacing(0)
            .align_x(Alignment::End)
            .into()
    } else {
        render_segment_row(
            segs,
            mono_font,
            single_font_px,
            gap,
            LineHeight::Relative(1.15),
        )
    }
}

fn render_segment_row<'a, Message: 'a>(
    segs: &'a [PillSegment],
    mono_font: font::Font,
    font_px: f32,
    gap: u16,
    line_height: LineHeight,
) -> Element<'a, Message> {
    if segs.len() == 1 {
        let seg = &segs[0];
        return widget::text(seg.text.as_str())
            .font(mono_font)
            .size(font_px)
            .line_height(line_height)
            .wrapping(Wrapping::None)
            .class(theme::Text::Color(rgba8_to_color(seg.color)))
            .into();
    }

    let mut row = widget::row::with_capacity(segs.len())
        .spacing(gap)
        .align_y(Alignment::Center);
    for seg in segs {
        row = row.push(
            widget::text(seg.text.as_str())
                .font(mono_font)
                .size(font_px)
                .line_height(line_height)
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(seg.color))),
        );
    }
    row.into()
}

fn render_horizontal_separator<'a, Message: 'a>(
    style: SeparatorStyle,
    slot_w: f32,
    pill_height: f32,
    sep_color: Rgba8,
) -> Element<'a, Message> {
    let color = Color {
        a: (f32::from(sep_color.a) / 255.0).clamp(0.35, 0.75),
        ..rgba8_to_color(sep_color)
    };

    let content: Element<'a, Message> = match style {
        SeparatorStyle::Gap => widget::space::horizontal()
            .width(Length::Fixed(slot_w))
            .into(),
        SeparatorStyle::Pipe => {
            let bar_h = (pill_height * 0.52).clamp(8.0, 18.0);
            widget::container(
                widget::container(widget::space())
                    .width(Length::Fixed(1.0))
                    .height(Length::Fixed(bar_h))
                    .class(theme::Container::custom(move |_| {
                        cosmic::iced::widget::container::Style {
                            background: Some(Background::Color(color)),
                            ..Default::default()
                        }
                    })),
            )
            .width(Length::Fixed(slot_w))
            .height(Length::Fixed(pill_height))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
        }
        SeparatorStyle::Dot => widget::container(
            widget::container(widget::space())
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(3.0))
                .class(theme::Container::custom(move |_| {
                    cosmic::iced::widget::container::Style {
                        background: Some(Background::Color(color)),
                        border: Border {
                            radius: 2.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        )
        .width(Length::Fixed(slot_w))
        .height(Length::Fixed(pill_height))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into(),
    };

    content
}

#[allow(clippy::too_many_arguments)]
fn render_vertical_bar<'a, Message: Clone + 'static>(
    config: &'a PulseConfig,
    frame: &'a PanelFrame,
    visible_indices: &[usize],
    visual_caches: &'a [canvas::Cache],
    active_pill: Option<usize>,
    popup_open: bool,
    suggested_icon_px: f32,
    panel_width: f32,
    _pad_major: f32,
    on_pill_click: impl Fn(usize, TabId) -> Message + Copy + 'static,
) -> Element<'a, Message> {
    let top_bar = &config.top_bar;
    let style = top_bar.container_style;
    let scale = top_bar.font_scale.scale_factor();
    let radius = top_bar.effective_pill_radius();
    let metrics = compute_vertical_pill_metrics(panel_width, suggested_icon_px, scale, style);
    let mono_font = font::mono();

    let active_visual =
        resolve_top_bar_active_visual(popup_open, active_pill, config.click_behavior);
    let whole_bar_active = active_visual == TopBarActiveVisual::WholeBar;

    let mut col = widget::column::with_capacity(visible_indices.len())
        .align_x(Alignment::Center)
        .spacing(match style {
            PillContainerStyle::Individual => 4,
            PillContainerStyle::Unified | PillContainerStyle::Borderless => 2,
        });

    for &entry_idx in visible_indices {
        match &frame.entries[entry_idx] {
            PanelEntry::Separator(sep_style) => {
                col = col.push(render_vertical_separator(
                    *sep_style,
                    metrics.inner_pill_w,
                    frame.separator_color,
                ));
            }
            PanelEntry::Pill(pill) => {
                let cache = visual_caches.get(pill.item_index);
                let active_state = resolve_pill_active_state(pill.item_index, active_visual, style);
                let pill_el = render_vertical_pill(
                    pill,
                    cache,
                    metrics,
                    radius,
                    style,
                    scale,
                    mono_font,
                    active_state,
                    pill_a11y_description(
                        active_state.a11y_selected,
                        popup_open,
                        config.click_behavior,
                    ),
                    on_pill_click(pill.item_index, pill.target_tab),
                );
                col = col.push(pill_el);
            }
        }
    }

    let wrapped: Element<'a, Message> = match style {
        PillContainerStyle::Unified => {
            let bg = rgba8_to_color(frame.unified_bg);
            let border_color = rgba8_to_color(frame.unified_border);
            widget::container(col)
                .padding([metrics.unified_pad_y, metrics.unified_pad_x])
                .width(Length::Fixed(metrics.pill_w))
                .align_x(Horizontal::Center)
                .class(theme::Container::custom(move |theme| {
                    unified_bar_container_style(theme, bg, border_color, radius, whole_bar_active)
                }))
                .into()
        }
        PillContainerStyle::Borderless if whole_bar_active => widget::container(col)
            .width(Length::Fixed(metrics.pill_w))
            .align_x(Horizontal::Center)
            .class(theme::Container::custom(borderless_active_bar_style))
            .into(),
        PillContainerStyle::Individual | PillContainerStyle::Borderless => col.into(),
    };

    widget::container(wrapped)
        .width(Length::Fixed(panel_width))
        .align_x(Horizontal::Center)
        .padding([2, 0])
        .into()
}

#[allow(clippy::too_many_arguments)]
fn render_vertical_pill<'a, Message: Clone + 'static>(
    pill: &'a PanelPillModel,
    cache: Option<&'a canvas::Cache>,
    metrics: VerticalPillMetrics,
    radius: f32,
    container_style: PillContainerStyle,
    scale: f32,
    mono_font: font::Font,
    active_state: PillActiveState,
    a11y_description: String,
    on_press: Message,
) -> Element<'a, Message> {
    let mut inner = widget::column::with_capacity(4)
        .align_x(Alignment::Center)
        .spacing(2);

    let show_vertical_label = pill.label.is_some()
        && ((pill.icon.is_none() && pill.active_segments().is_empty())
            || (pill.target_tab == TabId::Sensors && pill.active_segments().len() <= 1));

    if let Some((icon_kind, color)) = pill.icon {
        inner = inner.push(tinted_icon(icon_kind, color, metrics.icon_px));
    }
    if show_vertical_label && let Some((ref label, color)) = pill.label {
        inner = inner.push(
            widget::text(fit_vertical_text(label.as_str(), metrics.max_chars))
                .font(mono_font)
                .size((metrics.font_px - 0.5).max(7.5))
                .line_height(LineHeight::Relative(1.05))
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(color))),
        );
    }

    if let Some(cache) = cache
        && let Some(vis) = micro_visual(pill.visual, cache, scale, false, metrics.content_w.floor())
    {
        inner = inner.push(vis);
    }

    // In vertical side panels, show up to two semantically compacted stacked lines that are
    // strictly bounded by `metrics.max_chars` so narrow panels never clip or thrash `tiny-skia`.
    for seg in pill.active_segments().iter().take(2) {
        inner = inner.push(
            widget::text(fit_vertical_text(seg.text.as_str(), metrics.max_chars))
                .font(mono_font)
                .size(metrics.font_px)
                .line_height(LineHeight::Relative(1.05))
                .wrapping(Wrapping::None)
                .class(theme::Text::Color(rgba8_to_color(seg.color))),
        );
    }

    let centered = widget::container(inner)
        .width(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let pill_bg = rgba8_to_color(pill.pill_bg);
    let pill_border = rgba8_to_color(pill.pill_border);
    let inner_radius = match container_style {
        PillContainerStyle::Individual => radius,
        PillContainerStyle::Unified => (radius - 2.0).max(2.0),
        PillContainerStyle::Borderless => 6.0,
    };

    widget::button::custom(centered)
        .name(pill.a11y_summary.as_str())
        .description(a11y_description)
        .selected(active_state.a11y_selected)
        .width(Length::Fixed(metrics.inner_pill_w))
        .padding(Padding::from([metrics.pad_y, metrics.pad_x]))
        .on_press(on_press)
        .class(pill_button_class(
            container_style,
            pill_bg,
            pill_border,
            inner_radius,
            active_state.visual,
        ))
        .into()
}

fn render_vertical_separator<'a, Message: 'a>(
    style: SeparatorStyle,
    pill_w: f32,
    sep_color: Rgba8,
) -> Element<'a, Message> {
    let color = Color {
        a: (f32::from(sep_color.a) / 255.0).clamp(0.35, 0.75),
        ..rgba8_to_color(sep_color)
    };

    match style {
        SeparatorStyle::Gap => widget::space::vertical().height(Length::Fixed(6.0)).into(),
        SeparatorStyle::Pipe => {
            let line_w = (pill_w * 0.55).clamp(10.0, 26.0);
            widget::container(
                widget::container(widget::space())
                    .width(Length::Fixed(line_w))
                    .height(Length::Fixed(1.0))
                    .class(theme::Container::custom(move |_| {
                        cosmic::iced::widget::container::Style {
                            background: Some(Background::Color(color)),
                            ..Default::default()
                        }
                    })),
            )
            .width(Length::Fixed(pill_w))
            .height(Length::Fixed(5.0))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
        }
        SeparatorStyle::Dot => widget::container(
            widget::container(widget::space())
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(3.0))
                .class(theme::Container::custom(move |_| {
                    cosmic::iced::widget::container::Style {
                        background: Some(Background::Color(color)),
                        border: Border {
                            radius: 2.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        )
        .width(Length::Fixed(pill_w))
        .height(Length::Fixed(5.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into(),
    }
}

fn tinted_icon<'a, Message: 'a>(
    icon: PulseIcon,
    color: Rgba8,
    size_px: f32,
) -> Element<'a, Message> {
    let tint = rgba8_to_color(color);
    widget::icon(icon.handle())
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .class(theme::Svg::custom(move |_| {
            cosmic::iced::widget::svg::Style { color: Some(tint) }
        }))
        .into()
}

/// Standard Porter-Duff `source-over` alpha composite of `fg` over `bg`.
fn alpha_blend_over(fg: Color, bg: Color) -> Color {
    let fg_a = fg.a.clamp(0.0, 1.0);
    let bg_a = bg.a.clamp(0.0, 1.0);
    let out_a = fg_a + bg_a * (1.0 - fg_a);
    if out_a <= 1e-6 {
        return Color::TRANSPARENT;
    }
    Color {
        r: (fg.r * fg_a + bg.r * bg_a * (1.0 - fg_a)) / out_a,
        g: (fg.g * fg_a + bg.g * bg_a * (1.0 - fg_a)) / out_a,
        b: (fg.b * fg_a + bg.b * bg_a * (1.0 - fg_a)) / out_a,
        a: out_a,
    }
}

/// Container style for [`PillContainerStyle::Unified`], preserving exact border width (`0 px`
/// layout shift) while applying a unified COSMIC accent wash & border tint in `OpenOverview`.
fn unified_bar_container_style(
    theme: &cosmic::Theme,
    base_bg: Color,
    base_border: Color,
    radius: f32,
    whole_bar_active: bool,
) -> cosmic::iced::widget::container::Style {
    let has_border = base_border.a > 0.01;
    let (background, border_color) = if whole_bar_active {
        let cosmic = theme.cosmic();
        let accent = Color::from(cosmic.accent.base);
        let wash_alpha = if cosmic.is_high_contrast { 0.32 } else { 0.22 };
        let border_alpha = if cosmic.is_high_contrast { 0.90 } else { 0.65 };
        (
            alpha_blend_over(accent.scale_alpha(wash_alpha), base_bg),
            if has_border {
                accent.scale_alpha(border_alpha)
            } else {
                base_border
            },
        )
    } else {
        (base_bg, base_border)
    };

    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            radius: radius.into(),
            width: if has_border { 1.0 } else { 0.0 },
            color: border_color,
        },
        snap: true,
        ..Default::default()
    }
}

/// Zero-wobble active backdrop for [`PillContainerStyle::Borderless`] under `OpenOverview`.
fn borderless_active_bar_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let accent = Color::from(cosmic.accent.base);
    let alpha = if cosmic.is_high_contrast { 0.32 } else { 0.22 };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(accent.scale_alpha(alpha))),
        border: Border {
            radius: 6.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        snap: true,
        ..Default::default()
    }
}

fn pill_button_class(
    container_style: PillContainerStyle,
    pill_bg: Color,
    pill_border: Color,
    radius: f32,
    is_active: bool,
) -> theme::Button {
    let make_style = move |theme: &cosmic::Theme, hovered: bool, pressed: bool| {
        let cosmic = theme.cosmic();
        let mut s = widget::button::Style::new();
        s.border_radius = radius.into();

        let base_bg = match container_style {
            PillContainerStyle::Individual => Some(pill_bg),
            PillContainerStyle::Unified | PillContainerStyle::Borderless => None,
        };

        let bg = if pressed {
            Some(Color::from(cosmic.text_button.pressed))
        } else if is_active {
            let wash_alpha = match (cosmic.is_high_contrast, hovered) {
                (true, true) => 0.40,
                (true, false) => 0.32,
                (false, true) => 0.28,
                (false, false) => 0.22,
            };
            let wash = Color::from(cosmic.accent.base).scale_alpha(wash_alpha);
            Some(match base_bg {
                Some(base) => alpha_blend_over(wash, base),
                None => wash,
            })
        } else if hovered {
            Some(Color::from(cosmic.text_button.hover))
        } else {
            base_bg
        };

        s.background = bg.map(Background::Color);

        if is_active {
            s.border_width = 1.0;
            s.border_color = Color::from(cosmic.accent.base)
                .scale_alpha(if cosmic.is_high_contrast { 0.90 } else { 0.65 });
        } else if matches!(container_style, PillContainerStyle::Individual) && pill_border.a > 0.01
        {
            s.border_width = 1.0;
            s.border_color = pill_border;
        }

        s
    };

    theme::Button::Custom {
        active: Box::new(move |_focused, theme| make_style(theme, false, false)),
        disabled: Box::new(move |theme| make_style(theme, false, false)),
        hovered: Box::new(move |_focused, theme| make_style(theme, true, false)),
        pressed: Box::new(move |_focused, theme| make_style(theme, true, true)),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pulse_config::{LayoutPreset, SeparatorStyle, ThemeContext};
    use pulse_telemetry::{RingBuffer, SystemSnapshot};

    use super::*;
    use crate::format::A11yStr;
    use crate::model::{MAX_PILL_SEGMENTS, PillSegment, SPARKLINE_BINS, build_panel_frame};

    fn dummy_pill(idx: usize, visible: bool) -> PanelEntry {
        PanelEntry::Pill(Box::new(PanelPillModel {
            item_index: idx,
            target_tab: TabId::Cpu,
            visible,
            transiently_hidden: false,
            icon: None,
            label: None,
            segment_count: 0,
            segments: [PillSegment::default(); MAX_PILL_SEGMENTS],
            stacked_two_line: false,
            pill_bg: Rgba8::TRANSPARENT,
            pill_border: Rgba8::TRANSPARENT,
            visual: VisualData::None,
            a11y_summary: A11yStr::new(),
        }))
    }

    #[test]
    fn collapses_leading_trailing_and_consecutive_separators() {
        let entries = vec![
            PanelEntry::Separator(SeparatorStyle::Pipe), // leading -> drop
            dummy_pill(1, false),                        // hidden
            PanelEntry::Separator(SeparatorStyle::Pipe), // still leading -> drop
            dummy_pill(3, true),                         // visible
            PanelEntry::Separator(SeparatorStyle::Pipe), // kept between 3 and 7
            dummy_pill(5, false),                        // hidden
            PanelEntry::Separator(SeparatorStyle::Dot),  // duplicate -> drop
            dummy_pill(7, true),                         // visible
            PanelEntry::Separator(SeparatorStyle::Gap),  // trailing -> drop
        ];
        assert_eq!(collect_visible_entries(&entries), vec![3, 4, 7]);
    }

    #[test]
    fn stacked_font_and_vertical_unified_width_never_overflow_xs_panels() {
        // XS panel: 16px icon + 2*8px padding = 32px panel height -> 28px pill -> 26px inner.
        let xs_inner_h = 26.0_f32;
        for &scale in &[0.875_f32, 1.0, 1.15] {
            let font_px = compute_stacked_font_px(scale, xs_inner_h);
            let two_lines_px = font_px * 1.05 * 2.0;
            assert!(
                two_lines_px <= xs_inner_h - 1.0,
                "two stacked lines ({two_lines_px}px) clip inside XS pill ({xs_inner_h}px)"
            );
        }

        // Vertical Unified capsule (2px padding * 2 + 1px border * 2 = 6px chrome) must keep
        // child pills strictly narrower than the outer capsule.
        let pill_w = 28.0_f32;
        let inner_w = compute_vertical_inner_pill_width(pill_w, 2, PillContainerStyle::Unified);
        assert!(inner_w <= pill_w - 6.0);
        assert_eq!(
            compute_vertical_inner_pill_width(pill_w, 2, PillContainerStyle::Individual),
            pill_w
        );
    }

    #[test]
    fn vertical_pill_metrics_and_visuals_stay_strictly_within_narrow_panel_widths() {
        let visuals = [
            VisualData::Bar {
                ratio: 0.5,
                stroke: Rgba8::WHITE,
                track: Rgba8::BLACK,
            },
            VisualData::RadialRing {
                ratio: 0.5,
                stroke: Rgba8::WHITE,
                track: Rgba8::BLACK,
            },
            VisualData::Sparkline {
                area: true,
                len: 4,
                values: [0.25; SPARKLINE_BINS],
                stroke: Rgba8::WHITE,
                fill_alpha: 0.2,
            },
            VisualData::PerCoreMiniBars {
                len: 16,
                values: [0.5; crate::model::MAX_CORE_BARS],
                stroke: Rgba8::WHITE,
                track: Rgba8::BLACK,
            },
        ];

        // Covers Custom(16..=24), narrow 22px slots, XS (32px), S (40px), M (56px).
        for &(icon_px, panel_w) in &[
            (8.0_f32, 16.0_f32),
            (10.0, 20.0),
            (14.0, 22.0),
            (12.0, 24.0),
            (16.0, 28.0),
            (16.0, 32.0),
            (20.0, 40.0),
            (28.0, 56.0),
        ] {
            for &style in &[
                PillContainerStyle::Unified,
                PillContainerStyle::Individual,
                PillContainerStyle::Borderless,
            ] {
                for &scale in &[0.875_f32, 1.0, 1.15] {
                    let m = compute_vertical_pill_metrics(panel_w, icon_px, scale, style);
                    assert!(
                        m.pill_w <= panel_w + 0.01,
                        "pill_w {}px overflowed panel_w {panel_w}px ({style:?}, scale={scale})",
                        m.pill_w
                    );
                    if style == PillContainerStyle::Unified {
                        let chrome = f32::from(m.unified_pad_x) * 2.0 + PILL_BORDER_ALLOWANCE_PX;
                        assert!(
                            m.inner_pill_w + chrome <= m.pill_w + 0.01,
                            "Unified inner_pill_w {}px + chrome {chrome}px exceeded pill_w {}px (panel_w={panel_w})",
                            m.inner_pill_w,
                            m.pill_w
                        );
                    }
                    assert!(m.inner_pill_w <= m.pill_w);
                    assert!(
                        m.content_w + f32::from(m.pad_x) * 2.0 + PILL_BORDER_ALLOWANCE_PX
                            <= m.inner_pill_w + 0.01,
                        "content_w {}px + padding/border exceeded inner_pill_w {}px (panel_w={panel_w}, style={style:?})",
                        m.content_w,
                        m.inner_pill_w
                    );
                    assert!(m.icon_px <= m.content_w + 0.01);

                    #[allow(clippy::cast_precision_loss)]
                    let worst_text_w = m.max_chars as f32 * m.font_px * VERTICAL_CHAR_WIDTH_RATIO;
                    assert!(
                        worst_text_w <= m.content_w + 0.01,
                        "text width {worst_text_w}px exceeded content_w {}px (panel_w={panel_w}, style={style:?}, scale={scale})",
                        m.content_w
                    );

                    for vis in visuals {
                        let (vw, _) = visual_dimensions(&vis, scale, false, m.content_w.floor());
                        assert!(
                            vw <= m.content_w + 0.01,
                            "visual {vis:?} width {vw}px exceeded content_w {}px (panel_w={panel_w}, style={style:?})",
                            m.content_w
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn vertical_segment_compaction_fits_all_telemetry_formats_without_overflow() {
        // Semantic readability checks at realistic vertical widths, including SizeStandard::Si ("kB").
        assert_eq!(trim_decimal_digits("52.4°C", true).as_str(), "52.4°C");
        assert_eq!(trim_decimal_digits("1.25V", true).as_str(), "1.2V");
        assert_eq!(
            compact_vertical_segment("↓12.4 MiB/s", 6).as_str(),
            "↓12.4M"
        );
        assert_eq!(compact_vertical_segment("↓12.4 kB/s", 4).as_str(), "↓12K");
        assert_eq!(compact_vertical_segment("↓12.4 kB/s", 3).as_str(), "12K");
        assert_eq!(compact_vertical_segment("512kB", 3).as_str(), ".5M");
        assert_eq!(compact_vertical_segment("17/32kB", 6).as_str(), "17/32K");
        assert_eq!(compact_vertical_segment("17/32kB", 3).as_str(), "17K");
        assert_eq!(compact_vertical_segment("500 bps", 3).as_str(), ".5K");
        assert_eq!(compact_vertical_segment("↓12.4 MiB/s", 4).as_str(), "↓12M");
        assert_eq!(compact_vertical_segment("↓12.4 MiB/s", 3).as_str(), "12M");
        assert_eq!(compact_vertical_segment("↑124.5 MiB/s", 4).as_str(), "124M");
        assert_eq!(compact_vertical_segment("↑124.5 MiB/s", 3).as_str(), ".1G");
        assert_eq!(compact_vertical_segment("590M", 3).as_str(), ".6G");
        assert_eq!(compact_vertical_segment("980M", 3).as_str(), "1G");
        assert_eq!(compact_vertical_segment("17.3/32GiB", 5).as_str(), "17.3G");
        assert_eq!(compact_vertical_segment("17.3/32GiB", 3).as_str(), "17G");
        assert_eq!(compact_vertical_segment("17/32GiB", 6).as_str(), "17/32G");
        assert_eq!(compact_vertical_segment("2400/2200RPM", 4).as_str(), "2.4k");
        assert_eq!(compact_vertical_segment("2400/2200RPM", 3).as_str(), "2k");
        assert_eq!(compact_vertical_segment("52.4°C", 4).as_str(), "52°C");
        assert_eq!(compact_vertical_segment("52.4°C", 3).as_str(), "52°");
        assert_eq!(compact_vertical_segment("100°C", 4).as_str(), "100°");
        assert_eq!(compact_vertical_segment("100°C", 3).as_str(), "100");
        assert_eq!(compact_vertical_segment("100%", 3).as_str(), "100");
        assert_eq!(compact_vertical_segment("S:512M", 3).as_str(), ".5G");
        assert_eq!(compact_vertical_segment("3h45m", 4).as_str(), "3h");
        // Custom labels containing 'h' and ending in 'm' must NOT be mangled as battery durations.
        assert_eq!(compact_vertical_segment("ChipRam", 4).as_str(), "Chip");
    }

    #[test]
    fn vertical_segment_compaction_respects_all_narrow_panel_widths() {
        let samples = [
            "↓12.4 MiB/s",
            "↓12.4 kB/s",
            "↑124.5 MiB/s",
            "↓0 B/s",
            "↑8.0 Mbps",
            "↓100.0 Kbps",
            "500 bps",
            "17.3/32GiB",
            "17/32GiB",
            "17/32kB",
            "17.3GiB",
            "512kB",
            "2400/2200RPM",
            "2400RPM",
            "950RPM",
            "10200RPM",
            "--RPM",
            "2.4/2.2k",
            "4.2GHz",
            "850MHz",
            "52.4°C",
            "100°C",
            "126°F",
            "42.5%",
            "100%",
            "S:1.2G",
            "S:512M",
            "z3.4x",
            "14.2W",
            "120W",
            "3h45m",
            "1.25V",
            "0.42",
            "--/--",
            "--GiB",
            "--GB",
            "--°C",
            "Zzz",
            "ChipRam",
            "NVMeTemperature",
        ];

        // Universal hard invariant: every sample fits strictly inside every narrow panel width.
        for &(icon_px, panel_w) in &[
            (10.0_f32, 20.0_f32),
            (14.0, 22.0),
            (16.0, 32.0),
            (20.0, 40.0),
            (28.0, 56.0),
        ] {
            for &style in &[PillContainerStyle::Unified, PillContainerStyle::Individual] {
                let m = compute_vertical_pill_metrics(panel_w, icon_px, 1.0, style);
                for sample in samples {
                    let fitted = fit_vertical_text(sample, m.max_chars);
                    let chars = fitted.chars().count();
                    assert!(chars > 0, "compaction produced empty output for {sample:?}");
                    assert!(
                        chars <= m.max_chars,
                        "{sample:?} -> {fitted:?} ({chars} chars) exceeded max_chars {} on panel_w={panel_w} {style:?}",
                        m.max_chars
                    );
                    #[allow(clippy::cast_precision_loss)]
                    let est_w = chars as f32 * m.font_px * VERTICAL_CHAR_WIDTH_RATIO;
                    assert!(
                        est_w <= m.content_w + 0.01,
                        "{sample:?} -> {fitted:?} est width {est_w}px exceeded content_w {}px",
                        m.content_w
                    );
                }
            }
        }
    }

    #[test]
    fn pill_a11y_descriptions_reflect_active_and_click_behavior_states() {
        assert_eq!(
            pill_a11y_description(false, false, ClickBehavior::OpenOverview),
            "Open Pulse popover"
        );
        assert_eq!(
            pill_a11y_description(false, false, ClickBehavior::JumpToTab(TabId::Overview)),
            "Open Pulse popover"
        );
        // Under OpenOverview, every pill acts as a unified close toggle while open.
        assert_eq!(
            pill_a11y_description(true, true, ClickBehavior::OpenOverview),
            "Pulse popover open; press to close"
        );
        assert_eq!(
            pill_a11y_description(false, true, ClickBehavior::OpenOverview),
            "Pulse popover open; press to close"
        );
        // Under JumpToTab, the active pill closes while sibling pills switch tabs.
        assert_eq!(
            pill_a11y_description(true, true, ClickBehavior::JumpToTab(TabId::Overview)),
            "Selected; press to close Pulse popover"
        );
        assert_eq!(
            pill_a11y_description(false, true, ClickBehavior::JumpToTab(TabId::Overview)),
            "Switch Pulse popover tab"
        );
    }

    #[test]
    fn top_bar_active_visual_and_pill_state_cover_jump_to_tab_and_open_overview() {
        let jump = ClickBehavior::JumpToTab(TabId::Overview);

        // Closed popover highlights nothing in either mode.
        assert_eq!(
            resolve_top_bar_active_visual(false, Some(1), jump),
            TopBarActiveVisual::Closed
        );
        assert_eq!(
            resolve_top_bar_active_visual(false, None, ClickBehavior::OpenOverview),
            TopBarActiveVisual::Closed
        );
        for style in [
            PillContainerStyle::Unified,
            PillContainerStyle::Individual,
            PillContainerStyle::Borderless,
        ] {
            assert_eq!(
                resolve_pill_active_state(0, TopBarActiveVisual::Closed, style),
                PillActiveState {
                    visual: false,
                    a11y_selected: false,
                }
            );
        }

        // JumpToTab highlights strictly the active pill across all container styles.
        let single = resolve_top_bar_active_visual(true, Some(1), jump);
        assert_eq!(single, TopBarActiveVisual::SinglePill(Some(1)));
        for style in [
            PillContainerStyle::Unified,
            PillContainerStyle::Individual,
            PillContainerStyle::Borderless,
        ] {
            assert_eq!(
                resolve_pill_active_state(1, single, style),
                PillActiveState {
                    visual: true,
                    a11y_selected: true,
                }
            );
            assert_eq!(
                resolve_pill_active_state(0, single, style),
                PillActiveState {
                    visual: false,
                    a11y_selected: false,
                }
            );
        }

        // JumpToTab with no matching pill (e.g. viewing Overview/Settings) highlights no pill.
        let no_pill = resolve_top_bar_active_visual(true, None, jump);
        assert_eq!(no_pill, TopBarActiveVisual::SinglePill(None));
        assert_eq!(
            resolve_pill_active_state(0, no_pill, PillContainerStyle::Unified),
            PillActiveState {
                visual: false,
                a11y_selected: false,
            }
        );

        // OpenOverview uses WholeBar: Unified/Borderless highlight outer surface (per-pill visual
        // false), Individual lights up all capsules together, and a11y_selected is true for all.
        let whole = resolve_top_bar_active_visual(true, Some(2), ClickBehavior::OpenOverview);
        assert_eq!(whole, TopBarActiveVisual::WholeBar);
        assert_eq!(
            resolve_pill_active_state(0, whole, PillContainerStyle::Unified),
            PillActiveState {
                visual: false,
                a11y_selected: true,
            }
        );
        assert_eq!(
            resolve_pill_active_state(0, whole, PillContainerStyle::Borderless),
            PillActiveState {
                visual: false,
                a11y_selected: true,
            }
        );
        assert_eq!(
            resolve_pill_active_state(0, whole, PillContainerStyle::Individual),
            PillActiveState {
                visual: true,
                a11y_selected: true,
            }
        );
    }

    #[test]
    fn alpha_blend_over_and_unified_container_style_preserve_zero_wobble_border_width() {
        let fg = Color::from_rgba(1.0, 0.0, 0.0, 0.5);
        let transparent_blend = alpha_blend_over(fg, Color::TRANSPARENT);
        assert!((transparent_blend.r - 1.0).abs() < 1e-5);
        assert!((transparent_blend.a - 0.5).abs() < 1e-5);

        let opaque_blend = alpha_blend_over(fg, Color::from_rgba(0.0, 0.0, 1.0, 1.0));
        assert!((opaque_blend.r - 0.5).abs() < 1e-5);
        assert!((opaque_blend.b - 0.5).abs() < 1e-5);
        assert!((opaque_blend.a - 1.0).abs() < 1e-5);

        let theme = cosmic::theme::system_dark();
        let base_bg = Color::from_rgba(0.12, 0.14, 0.16, 0.80);
        let bordered = Color::from_rgba(0.30, 0.35, 0.40, 0.90);

        let idle_bordered = unified_bar_container_style(&theme, base_bg, bordered, 8.0, false);
        let active_bordered = unified_bar_container_style(&theme, base_bg, bordered, 8.0, true);
        assert!((idle_bordered.border.width - 1.0).abs() < f32::EPSILON);
        assert!((active_bordered.border.width - 1.0).abs() < f32::EPSILON);
        assert_ne!(idle_bordered.background, active_bordered.background);
        assert_ne!(idle_bordered.border.color, active_bordered.border.color);

        let idle_unbordered =
            unified_bar_container_style(&theme, base_bg, Color::TRANSPARENT, 8.0, false);
        let active_unbordered =
            unified_bar_container_style(&theme, base_bg, Color::TRANSPARENT, 8.0, true);
        assert!(idle_unbordered.border.width.abs() < f32::EPSILON);
        assert!(active_unbordered.border.width.abs() < f32::EPSILON);
        assert_ne!(idle_unbordered.background, active_unbordered.background);

        let borderless_active = borderless_active_bar_style(&theme);
        assert!(borderless_active.border.width.abs() < f32::EPSILON);
        assert!(borderless_active.background.is_some());
    }

    #[test]
    fn visible_vertical_bar_height_tracks_visible_pills_and_empty_state() {
        let empty = PanelFrame::default();
        assert_eq!(
            visible_vertical_bar_height_px(&empty, None, 16.0, 32.0),
            0.0
        );

        let snap = SystemSnapshot::default();
        let ring = RingBuffer::new_60s();

        let mut min_cfg = PulseConfig::default();
        min_cfg.top_bar.apply_preset(LayoutPreset::Minimalist);
        let (min_frame, _, _) = build_panel_frame(
            &snap,
            &ring,
            &Arc::new(min_cfg),
            ThemeContext::cosmic_dark(),
            1,
        );
        let min_h = visible_vertical_bar_height_px(&min_frame, None, 24.0, 40.0);

        let pro_cfg = Arc::new(PulseConfig::default());
        let (pro_frame, _, _) =
            build_panel_frame(&snap, &ring, &pro_cfg, ThemeContext::cosmic_dark(), 1);
        let pro_h = visible_vertical_bar_height_px(&pro_frame, None, 24.0, 40.0);

        assert!(
            min_h > 40.0,
            "minimalist vertical bar height should exceed single icon"
        );
        assert!(
            pro_h > min_h,
            "4-pill PerformancePro vertical bar ({pro_h}px) should be taller than 2-pill Minimalist ({min_h}px)"
        );
    }

    #[test]
    fn disabled_pills_in_frame_collapse_separators_and_preview_renders_fallback() {
        let snap = SystemSnapshot::default();
        let ring = RingBuffer::new_60s();

        let mut cfg = PulseConfig::default();
        cfg.top_bar.apply_preset(LayoutPreset::Minimalist);
        // Disable CPU, leaving only Separator::Dot and Memory -> leading dot collapses.
        cfg.top_bar.items[0].set_enabled(false);
        let cfg_arc = Arc::new(cfg);
        let (partial_frame, _, _) =
            build_panel_frame(&snap, &ring, &cfg_arc, ThemeContext::cosmic_dark(), 1);
        let visible_partial = collect_visible_entries(&partial_frame.entries);
        assert_eq!(visible_partial, vec![2]);

        // Preview renders cleanly with enabled pills.
        let caches: Vec<canvas::Cache> = (0..cfg_arc.top_bar.items.len())
            .map(|_| canvas::Cache::new())
            .collect();
        let _preview_partial = view_top_bar_preview(
            &partial_frame,
            &caches,
            &cfg_arc,
            ThemeContext::cosmic_dark(),
            (),
        );

        // Disable all pills -> visible_entries is empty and preview uses fallback Pulse badge.
        let mut disabled_cfg = (*cfg_arc).clone();
        for item in &mut disabled_cfg.top_bar.items {
            item.set_enabled(false);
        }
        let disabled_arc = Arc::new(disabled_cfg);
        let (empty_frame, _, _) =
            build_panel_frame(&snap, &ring, &disabled_arc, ThemeContext::cosmic_light(), 2);
        assert_eq!(
            collect_visible_entries(&empty_frame.entries),
            Vec::<usize>::new()
        );
        assert_eq!(visible_horizontal_bar_width_px(&empty_frame, None), 0.0);

        let _preview_fallback = view_top_bar_preview(
            &empty_frame,
            &caches,
            &disabled_arc,
            ThemeContext::cosmic_light(),
            (),
        );
    }

    #[test]
    fn preview_renders_wide_power_bar_without_panicking() {
        let snap = SystemSnapshot::default();
        let ring = RingBuffer::new_60s();
        let mut cfg = PulseConfig::default();
        cfg.top_bar.apply_preset(LayoutPreset::PowerBar);
        let cfg_arc = Arc::new(cfg);
        let (frame, _, _) =
            build_panel_frame(&snap, &ring, &cfg_arc, ThemeContext::cosmic_dark(), 1);
        let caches: Vec<canvas::Cache> = (0..cfg_arc.top_bar.items.len())
            .map(|_| canvas::Cache::new())
            .collect();
        assert!(visible_horizontal_bar_width_px(&frame, None) > PREVIEW_MAX_WIDTH_PX);
        let _wide_preview =
            view_top_bar_preview(&frame, &caches, &cfg_arc, ThemeContext::cosmic_dark(), ());
    }

    #[test]
    fn budget_engine_is_conservative_upper_bound_over_rendered_horizontal_and_vertical_bars() {
        let snap = SystemSnapshot::default();
        let ring = RingBuffer::new_60s();

        for preset in LayoutPreset::ALL {
            for style in [
                PillContainerStyle::Unified,
                PillContainerStyle::Individual,
                PillContainerStyle::Borderless,
            ] {
                for font_scale in [
                    pulse_config::FontScale::Compact,
                    pulse_config::FontScale::Default,
                    pulse_config::FontScale::Large,
                ] {
                    let mut cfg = PulseConfig::default();
                    cfg.top_bar.apply_preset(preset);
                    cfg.top_bar.container_style = style;
                    cfg.top_bar.font_scale = font_scale;
                    let cfg_arc = Arc::new(cfg);
                    let (frame, _, _) =
                        build_panel_frame(&snap, &ring, &cfg_arc, ThemeContext::cosmic_dark(), 1);

                    for budget in [0.0_f32, 30.0, 120.0, 260.0, 420.0, 540.0, 900.0] {
                        let fit = cfg_arc.top_bar.fit_to_budget(
                            &cfg_arc.units,
                            budget,
                            PanelOrientation::Horizontal,
                        );
                        let actual_w = visible_horizontal_bar_width_px(&frame, Some(&fit));
                        assert!(
                            actual_w <= fit.used_px + 1e-4 && fit.used_px <= fit.budget_px + 1e-4,
                            "horizontal rendered {actual_w}px exceeded fit.used {}px or budget {}px ({preset:?}, {style:?}, {font_scale:?})",
                            fit.used_px,
                            fit.budget_px
                        );
                    }

                    for &(icon_px, panel_w) in &[
                        (12.0_f32, 24.0_f32),
                        (16.0, 32.0),
                        (20.0, 40.0),
                        (28.0, 56.0),
                    ] {
                        for budget in [0.0_f32, 20.0, 140.0, 260.0, 500.0, 900.0] {
                            let fit = cfg_arc.top_bar.fit_to_budget_with_cross(
                                &cfg_arc.units,
                                budget,
                                PanelOrientation::Vertical,
                                panel_w,
                            );
                            let actual_h = visible_vertical_bar_height_px(
                                &frame,
                                Some(&fit),
                                icon_px,
                                panel_w,
                            );
                            assert!(
                                actual_h <= fit.used_px + 1e-4
                                    && fit.used_px <= fit.budget_px + 1e-4,
                                "vertical rendered {actual_h}px exceeded fit.used {}px or budget {}px ({preset:?}, {style:?}, {font_scale:?}, w={panel_w})",
                                fit.used_px,
                                fit.budget_px
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn compute_panel_budget_respects_suggested_bounds_panel_type_and_popup_lock() {
        // Default ceilings when compositor has not sent suggested_bounds.
        assert_eq!(
            compute_panel_budget_from_metrics(true, &PanelType::Panel, None, false, None),
            DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
        );
        assert_eq!(
            compute_panel_budget_from_metrics(false, &PanelType::Panel, None, false, None),
            DEFAULT_VERTICAL_PANEL_BUDGET_PX
        );
        assert_eq!(
            compute_panel_budget_from_metrics(true, &PanelType::Dock, None, false, None),
            DEFAULT_HORIZONTAL_DOCK_BUDGET_PX
        );
        assert_eq!(
            compute_panel_budget_from_metrics(false, &PanelType::Dock, None, false, None),
            DEFAULT_VERTICAL_DOCK_BUDGET_PX
        );

        // Positive finite suggested_bounds subtracts safety margin; 0/NaN falls back cleanly.
        assert_eq!(
            compute_panel_budget_from_metrics(
                true,
                &PanelType::Panel,
                Some(Size::new(320.0, 32.0)),
                false,
                None
            ),
            318.0
        );
        assert_eq!(
            compute_panel_budget_from_metrics(
                false,
                &PanelType::Panel,
                Some(Size::new(40.0, 260.0)),
                false,
                None
            ),
            258.0
        );
        assert_eq!(
            compute_panel_budget_from_metrics(
                true,
                &PanelType::Panel,
                Some(Size::new(0.0, 32.0)),
                false,
                None
            ),
            DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
        );
        assert_eq!(
            compute_panel_budget_from_metrics(
                true,
                &PanelType::Panel,
                Some(Size::new(f32::NAN, 32.0)),
                false,
                None
            ),
            DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
        );
        assert_eq!(
            compute_panel_budget_from_metrics(
                true,
                &PanelType::Panel,
                Some(Size::new(1.5, 32.0)),
                false,
                None
            ),
            0.0
        );

        // Popup-safe width guard never allows growth past locked open ceiling, yet still shrinks
        // immediately if live suggested_bounds tightens while open.
        assert_eq!(
            compute_panel_budget_from_metrics(true, &PanelType::Panel, None, true, Some(360.0)),
            360.0
        );
        assert_eq!(
            compute_panel_budget_from_metrics(
                true,
                &PanelType::Panel,
                Some(Size::new(280.0, 32.0)),
                true,
                Some(360.0)
            ),
            278.0
        );
        // Closed popup ignores stale lock.
        assert_eq!(
            compute_panel_budget_from_metrics(true, &PanelType::Panel, None, false, Some(360.0)),
            DEFAULT_HORIZONTAL_PANEL_BUDGET_PX
        );
    }

    #[test]
    fn collect_visible_entries_for_fit_handles_icon_fallback_and_runtime_hidden_pills() {
        let entries = vec![
            dummy_pill(0, true),
            PanelEntry::Separator(SeparatorStyle::Pipe),
            dummy_pill(2, false), // runtime-hidden (e.g. D3cold HidePill)
            PanelEntry::Separator(SeparatorStyle::Pipe),
            dummy_pill(4, true),
        ];

        // Fit includes [0, 1, 2, 3, 4], runtime hiding of pill 2 collapses duplicate separator 3.
        let fit = TopBarFitPlan {
            visible_indices: vec![0, 1, 2, 3, 4],
            shed_for_space_indices: Vec::new(),
            used_px: 200.0,
            requested_px: 200.0,
            budget_px: 540.0,
            uses_icon_fallback: false,
            orientation: PanelOrientation::Horizontal,
        };
        assert_eq!(
            collect_visible_entries_for_fit(&entries, &fit),
            vec![0, 1, 4]
        );

        // Icon fallback suppresses all pill entries so view_top_bar renders the compact icon floor.
        let fallback_fit = TopBarFitPlan {
            visible_indices: vec![0],
            shed_for_space_indices: vec![0, 2, 4],
            used_px: 0.0,
            requested_px: 200.0,
            budget_px: 20.0,
            uses_icon_fallback: true,
            orientation: PanelOrientation::Horizontal,
        };
        assert_eq!(
            collect_visible_entries_for_fit(&entries, &fallback_fit),
            [] as [usize; 0]
        );

        let core = Core::default();
        let frame = PanelFrame::default();
        let _fallback_el = view_top_bar(
            &core,
            &frame,
            &fallback_fit,
            &[],
            None,
            false,
            |_, _| (),
            (),
        );
    }
}

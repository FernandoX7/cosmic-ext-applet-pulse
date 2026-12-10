// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Deterministic top-bar space-budget fitting engine for Pulse.
//!
//! Computes an exact conservative upper-bound layout plan ([`TopBarFitPlan`]) for a
//! [`TopBarConfig`] against an available major-axis budget in logical pixels (horizontal
//! panel width or vertical side-panel height). When configured pills exceed the available
//! budget, trailing/lowest-priority pills are shed cleanly in priority order, orphaned
//! separators are pruned automatically, and if even the highest-priority enabled pill
//! cannot fit, the plan activates [`TopBarFitPlan::uses_icon_fallback`] so Pulse always
//! remains a compact clickable panel button and never triggers `cosmic-panel` overflow
//! eviction while a popover is open.

use serde::{Deserialize, Serialize};

use crate::config::UnitsConfig;
use crate::top_bar::{
    CpuTempDisplay, GpuSelector, MemoryDisplayMode, PillContainerStyle, PillVisual, SeparatorStyle,
    TopBarConfig, TopBarItem, estimate_slot_width_px,
};

/// Horizontal/vertical border allowance (`1 px` per side) reserved per rendered pill slot
/// so active/individual borders never squeeze inner visuals or text.
pub const PILL_BORDER_ALLOWANCE_PX: f32 = 2.0;

/// Outer container padding (`2 px` per major-axis end) wrapping the top-bar strip.
pub const OUTER_CONTAINER_CHROME_PX: f32 = 4.0;

/// Conservative default vertical panel cross-axis width in logical pixels (COSMIC Panel `S`)
/// used by [`fit_top_bar_to_budget`] when an explicit cross-axis width is not provided.
pub const DEFAULT_VERTICAL_CROSS_AXIS_PX: f32 = 40.0;

/// Orientation of the COSMIC panel or dock hosting the Pulse applet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PanelOrientation {
    /// Top or bottom horizontal panel (major axis = width).
    #[default]
    Horizontal,
    /// Left or right vertical side panel (major axis = height).
    Vertical,
}

/// Deterministic space-budget fit plan for a [`TopBarConfig`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TopBarFitPlan {
    /// Ordered indices into `TopBarConfig::items` for enabled pills and non-orphaned
    /// separators that fit inside [`Self::budget_px`].
    pub visible_indices: Vec<usize>,
    /// Ordered indices into `TopBarConfig::items` for enabled pills shed for lack of space
    /// (never contains disabled pills or separators).
    pub shed_for_space_indices: Vec<usize>,
    /// Conservative upper-bound major-axis size (logical px) used by [`Self::visible_indices`].
    pub used_px: f32,
    /// Conservative upper-bound major-axis size (logical px) requested by all enabled pills
    /// and their non-orphaned separators before shedding.
    pub requested_px: f32,
    /// Sanitized finite non-negative major-axis budget in logical pixels.
    pub budget_px: f32,
    /// `true` when at least one pill is enabled, yet even the first enabled pill exceeds
    /// [`Self::budget_px`], falling back to the compact clickable Pulse icon button.
    pub uses_icon_fallback: bool,
    /// Panel orientation evaluated for this plan.
    pub orientation: PanelOrientation,
}

impl TopBarFitPlan {
    /// Constructs an empty fit plan with a sanitized budget and no visible or shed items.
    pub fn empty(budget_px: f32, orientation: PanelOrientation) -> Self {
        Self {
            visible_indices: Vec::new(),
            shed_for_space_indices: Vec::new(),
            used_px: 0.0,
            requested_px: 0.0,
            budget_px: sanitize_budget_px(budget_px),
            uses_icon_fallback: false,
            orientation,
        }
    }

    /// Returns `true` if item `index` is an enabled pill shed for space.
    pub fn is_shed(&self, index: usize) -> bool {
        self.shed_for_space_indices.contains(&index)
    }

    /// Returns the number of enabled pills shed for lack of panel space.
    pub fn shed_count(&self) -> usize {
        self.shed_for_space_indices.len()
    }

    /// Returns `true` if all enabled pills fit within [`Self::budget_px`] without shedding
    /// or falling back to the compact icon button.
    pub fn fits_completely(&self) -> bool {
        self.shed_for_space_indices.is_empty() && !self.uses_icon_fallback
    }

    /// Returns `true` if item `index` (enabled pill or bridging separator) is visible in this plan.
    pub fn is_visible(&self, index: usize) -> bool {
        self.visible_indices.contains(&index)
    }
}

/// Fits `top_bar` into `budget_px` logical pixels along `orientation` using
/// [`DEFAULT_VERTICAL_CROSS_AXIS_PX`] for vertical slot height estimation.
pub fn fit_top_bar_to_budget(
    top_bar: &TopBarConfig,
    units: &UnitsConfig,
    budget_px: f32,
    orientation: PanelOrientation,
) -> TopBarFitPlan {
    fit_top_bar_to_budget_with_cross(
        top_bar,
        units,
        budget_px,
        orientation,
        DEFAULT_VERTICAL_CROSS_AXIS_PX,
    )
}

/// Fits `top_bar` into `budget_px` logical pixels along `orientation`, using `cross_axis_px`
/// (e.g., actual vertical side-panel width) for exact conservative vertical slot height modeling.
///
/// Guarantees:
/// - `plan.budget_px` is finite and `>= 0.0` (non-finite or `<= 0.0` inputs normalize to `0.0`).
/// - `plan.used_px <= plan.budget_px` whenever `plan.visible_indices` is non-empty.
/// - Disabled pills never appear in `visible_indices` or `shed_for_space_indices`.
/// - Separators never appear in `shed_for_space_indices`, and leading, trailing, or consecutive
///   duplicate separators are automatically pruned from `visible_indices`.
/// - If at least one pill is enabled and even the first enabled pill exceeds `budget_px`,
///   `visible_indices` is empty, `shed_for_space_indices` contains all enabled pills,
///   `used_px == 0.0`, and `uses_icon_fallback == true`.
pub fn fit_top_bar_to_budget_with_cross(
    top_bar: &TopBarConfig,
    units: &UnitsConfig,
    budget_px: f32,
    orientation: PanelOrientation,
    cross_axis_px: f32,
) -> TopBarFitPlan {
    fit_top_bar_to_budget_with_visibility(
        top_bar,
        units,
        budget_px,
        orientation,
        cross_axis_px,
        &[],
    )
}

/// Fits `top_bar` into `budget_px` logical pixels along `orientation`, excluding items marked
/// `true` in `runtime_hidden` (e.g., auto-hidden Battery on desktops, `D3SleepMode::HidePill`,
/// idle auto-hidden Network, or unsupported VM GPU pills) so invisible pills take `0 px` and
/// never shed real visible pills placed after them.
pub fn fit_top_bar_to_budget_with_visibility(
    top_bar: &TopBarConfig,
    units: &UnitsConfig,
    budget_px: f32,
    orientation: PanelOrientation,
    cross_axis_px: f32,
    runtime_hidden: &[bool],
) -> TopBarFitPlan {
    let safe_budget = sanitize_budget_px(budget_px);
    let safe_cross = if cross_axis_px.is_finite() && cross_axis_px > 0.0 {
        cross_axis_px
    } else {
        DEFAULT_VERTICAL_CROSS_AXIS_PX
    };

    let layout = MajorAxisLayout::new(top_bar, orientation, safe_cross);

    let mut visible_indices = Vec::with_capacity(top_bar.items.len());
    let mut shed_for_space_indices = Vec::new();

    let mut full_raw_sum = 0.0_f32;
    let mut full_has_pill = false;
    let mut full_pending_sep: Option<(usize, f32)> = None;

    let mut vis_raw_sum = 0.0_f32;
    let mut vis_has_pill = false;
    let mut vis_pending_sep: Option<(usize, f32)> = None;
    let mut shedding = false;
    let mut used_px = 0.0_f32;

    for (idx, item) in top_bar.items.iter().enumerate() {
        let is_runtime_hidden = runtime_hidden.get(idx).copied().unwrap_or(false);
        match item {
            TopBarItem::Separator(sep_style) => {
                let sep_extent = layout.separator_extent_px(item, *sep_style, *units);
                if full_has_pill && full_pending_sep.is_none() {
                    full_pending_sep = Some((idx, sep_extent));
                }
                if !shedding && vis_has_pill && vis_pending_sep.is_none() {
                    vis_pending_sep = Some((idx, sep_extent));
                }
            }
            pill if pill.is_enabled() && !is_runtime_hidden => {
                let pill_extent = layout.pill_extent_px(pill, *units);

                // Accumulate exact unshed requested extent (with collapsed bridging separators).
                if full_has_pill {
                    if let Some((_, sep_ext)) = full_pending_sep.take() {
                        full_raw_sum += layout.inter_item_gap_px
                            + sep_ext
                            + layout.inter_item_gap_px
                            + pill_extent;
                    } else {
                        full_raw_sum += layout.inter_item_gap_px + pill_extent;
                    }
                } else {
                    full_raw_sum = pill_extent;
                    full_has_pill = true;
                }

                if shedding {
                    shed_for_space_indices.push(idx);
                    continue;
                }

                // Evaluate whether appending this pill (plus any pending bridging separator)
                // stays strictly within `safe_budget`.
                let pending = vis_pending_sep.take();
                let candidate_raw = if vis_has_pill {
                    if let Some((_, sep_ext)) = pending {
                        vis_raw_sum
                            + layout.inter_item_gap_px
                            + sep_ext
                            + layout.inter_item_gap_px
                            + pill_extent
                    } else {
                        vis_raw_sum + layout.inter_item_gap_px + pill_extent
                    }
                } else {
                    pill_extent
                };

                let candidate_total = (candidate_raw + layout.outer_chrome_px).ceil();
                if candidate_total <= safe_budget {
                    if let Some((sep_idx, _)) = pending {
                        visible_indices.push(sep_idx);
                    }
                    visible_indices.push(idx);
                    vis_raw_sum = candidate_raw;
                    vis_has_pill = true;
                    used_px = candidate_total;
                } else {
                    shedding = true;
                    shed_for_space_indices.push(idx);
                }
            }
            _ => {
                // Disabled pills never consume space and are never marked as shed for space.
            }
        }
    }

    if !full_has_pill {
        return TopBarFitPlan::empty(safe_budget, orientation);
    }

    let requested_px = (full_raw_sum + layout.outer_chrome_px).ceil();
    let uses_icon_fallback = !vis_has_pill;

    TopBarFitPlan {
        visible_indices,
        shed_for_space_indices,
        used_px: if vis_has_pill { used_px } else { 0.0 },
        requested_px,
        budget_px: safe_budget,
        uses_icon_fallback,
        orientation,
    }
}

fn sanitize_budget_px(budget_px: f32) -> f32 {
    if budget_px.is_finite() && budget_px > 0.0 {
        budget_px
    } else {
        0.0
    }
}

#[derive(Clone, Copy)]
struct MajorAxisLayout {
    orientation: PanelOrientation,
    font_scale: crate::top_bar::FontScale,
    item_padding: u16,
    min_horiz_pill_w: f32,
    inter_item_gap_px: f32,
    outer_chrome_px: f32,
    vertical: VerticalUpperMetrics,
}

#[derive(Clone, Copy)]
struct VerticalUpperMetrics {
    scale: f32,
    pad_y: f32,
    icon_px: f32,
    line_h: f32,
    visual_cross: f32,
}

impl MajorAxisLayout {
    fn new(top_bar: &TopBarConfig, orientation: PanelOrientation, cross_axis_px: f32) -> Self {
        let style = top_bar.container_style;
        let pad = top_bar.effective_pill_padding();
        let scale = top_bar.font_scale.scale_factor();
        let item_padding = match style {
            PillContainerStyle::Individual => pad,
            PillContainerStyle::Unified => pad / 2,
            PillContainerStyle::Borderless => 2,
        };

        let min_horiz_pill_w =
            (14.0 * scale).round() + f32::from(item_padding) * 2.0 + PILL_BORDER_ALLOWANCE_PX;

        let safe_cross_w = cross_axis_px.max(16.0).floor();
        let vertical = compute_vertical_upper_metrics(safe_cross_w, scale);

        let (inter_item_gap_px, outer_chrome_px) = match orientation {
            PanelOrientation::Horizontal => {
                let gap = match style {
                    PillContainerStyle::Individual => 4.0,
                    PillContainerStyle::Unified | PillContainerStyle::Borderless => 0.0,
                };
                let container_chrome = match style {
                    // Unified capsule: padding([0, pad]) + 1px left/right border.
                    PillContainerStyle::Unified => f32::from(pad) * 2.0 + PILL_BORDER_ALLOWANCE_PX,
                    PillContainerStyle::Individual | PillContainerStyle::Borderless => 0.0,
                };
                (gap, container_chrome + OUTER_CONTAINER_CHROME_PX)
            }
            PanelOrientation::Vertical => {
                let gap = match style {
                    PillContainerStyle::Individual => 4.0,
                    PillContainerStyle::Unified | PillContainerStyle::Borderless => 2.0,
                };
                let unified_pad_y = if safe_cross_w <= 24.0 { 3.0 } else { 4.0 };
                let container_chrome = match style {
                    // Vertical Unified capsule: padding([unified_pad_y, _]) + 1px top/bottom border.
                    PillContainerStyle::Unified => unified_pad_y * 2.0 + PILL_BORDER_ALLOWANCE_PX,
                    PillContainerStyle::Individual | PillContainerStyle::Borderless => 0.0,
                };
                (gap, container_chrome + OUTER_CONTAINER_CHROME_PX)
            }
        };

        Self {
            orientation,
            font_scale: top_bar.font_scale,
            item_padding,
            min_horiz_pill_w,
            inter_item_gap_px,
            outer_chrome_px,
            vertical,
        }
    }

    fn separator_extent_px(
        &self,
        item: &TopBarItem,
        style: SeparatorStyle,
        units: UnitsConfig,
    ) -> f32 {
        match self.orientation {
            PanelOrientation::Horizontal => {
                estimate_slot_width_px(item, self.font_scale, &units, self.item_padding)
            }
            PanelOrientation::Vertical => match style {
                SeparatorStyle::Gap => 6.0,
                SeparatorStyle::Pipe | SeparatorStyle::Dot => 5.0,
            },
        }
    }

    fn pill_extent_px(&self, item: &TopBarItem, units: UnitsConfig) -> f32 {
        match self.orientation {
            PanelOrientation::Horizontal => {
                let base = estimate_slot_width_px(item, self.font_scale, &units, self.item_padding);
                (base + PILL_BORDER_ALLOWANCE_PX).max(self.min_horiz_pill_w)
            }
            PanelOrientation::Vertical => estimate_vertical_pill_height_px(item, self.vertical),
        }
    }
}

/// Conservative upper-bound vertical pill metrics mirroring `cosmic-ext-applet-pulse/src/top_bar.rs`
/// so vertical height estimates never underestimate real rendered pill heights.
fn compute_vertical_upper_metrics(safe_panel_w: f32, scale: f32) -> VerticalUpperMetrics {
    const VERTICAL_CHAR_WIDTH_RATIO: f32 = 0.70;

    let pad_x = if safe_panel_w <= 24.0 { 1.0 } else { 2.0 };
    let pad_y = if safe_panel_w <= 24.0 { 3.0 } else { 4.0 };
    let content_w = (safe_panel_w - pad_x * 2.0 - PILL_BORDER_ALLOWANCE_PX).max(6.0);
    let icon_px = (14.0 * scale)
        .min(content_w)
        .floor()
        .max(6.0)
        .min(content_w);

    let desired_font = (8.5 * scale).clamp(7.0, 10.5);
    let min_font = (content_w / (2.0 * VERTICAL_CHAR_WIDTH_RATIO)).clamp(4.5, 6.5);
    let max_font_for_three_chars =
        (content_w / (3.0 * VERTICAL_CHAR_WIDTH_RATIO)).clamp(min_font, 10.5);
    let font_px = desired_font.min(max_font_for_three_chars);
    let line_h = (font_px * 1.05).ceil();
    let visual_cross = content_w.floor().max(4.0);

    VerticalUpperMetrics {
        scale,
        pad_y,
        icon_px,
        line_h,
        visual_cross,
    }
}

fn vertical_visual_height_px(visual: PillVisual, scale: f32, max_cross_px: f32) -> f32 {
    let safe_cross = max_cross_px.max(4.0);
    let base_h = match visual {
        PillVisual::None => return 0.0,
        PillVisual::SparklineArea | PillVisual::SparklineLine | PillVisual::PerCoreMiniBars => {
            (14.0 * scale).min(safe_cross)
        }
        PillVisual::RadialRing => (18.0 * scale).min(safe_cross),
        PillVisual::Bar => (6.0 * scale).min(safe_cross),
    };
    base_h.ceil().max(4.0)
}

fn vertical_pill_parts(item: &TopBarItem) -> (bool, bool, PillVisual, usize) {
    let has_label = |label: &Option<String>| label.as_deref().is_some_and(|s| !s.trim().is_empty());

    match item {
        TopBarItem::Cpu(cfg) => {
            let lines = usize::from(cfg.show_usage)
                + usize::from(cfg.temp_mode != CpuTempDisplay::Off)
                + usize::from(cfg.show_freq)
                + usize::from(cfg.show_load);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Gpu(cfg) => {
            let base = usize::from(cfg.show_usage)
                + usize::from(cfg.show_temp)
                + usize::from(cfg.show_vram)
                + usize::from(cfg.show_power)
                + usize::from(cfg.show_freq);
            let lines = if cfg.selector == GpuSelector::Both {
                base.saturating_mul(2)
            } else {
                base
            };
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Memory(cfg) => {
            let lines = usize::from(cfg.display_mode != MemoryDisplayMode::Off)
                + usize::from(cfg.show_swap)
                + usize::from(cfg.show_zram);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::FanSensor(cfg) => {
            let lines = 1 + usize::from(cfg.show_pwm_percent);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Storage(cfg) => {
            let lines = usize::from(cfg.show_read)
                + usize::from(cfg.show_write)
                + usize::from(cfg.show_mount_usage);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Network(cfg) => {
            let lines = usize::from(cfg.show_down)
                + usize::from(cfg.show_up)
                + usize::from(cfg.show_wifi_signal);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Battery(cfg) => {
            let lines = usize::from(cfg.show_percent)
                + usize::from(cfg.show_watts)
                + usize::from(cfg.show_time_remaining);
            (cfg.show_icon, has_label(&cfg.label), cfg.visual, lines)
        }
        TopBarItem::Separator(_) => (false, false, PillVisual::None, 0),
    }
}

fn estimate_vertical_pill_height_px(item: &TopBarItem, m: VerticalUpperMetrics) -> f32 {
    let (has_icon, has_label, visual, raw_lines) = vertical_pill_parts(item);
    let text_lines = raw_lines.min(2);

    let mut child_h = 0.0_f32;
    let mut children = 0_usize;

    if has_icon {
        child_h += m.icon_px;
        children += 1;
    } else if text_lines == 0 && has_label {
        child_h += m.line_h;
        children += 1;
    }

    let vis_h = vertical_visual_height_px(visual, m.scale, m.visual_cross);
    if vis_h > 0.0 {
        child_h += vis_h;
        children += 1;
    }

    if text_lines > 0 {
        #[allow(clippy::cast_precision_loss)]
        {
            child_h += text_lines as f32 * m.line_h;
        }
        children += text_lines;
    }

    #[allow(clippy::cast_precision_loss)]
    let spacing = children.saturating_sub(1) as f32 * 2.0;
    let min_h = m.icon_px + m.pad_y * 2.0 + PILL_BORDER_ALLOWANCE_PX;
    (m.pad_y * 2.0 + child_h + spacing + PILL_BORDER_ALLOWANCE_PX).max(min_h)
}

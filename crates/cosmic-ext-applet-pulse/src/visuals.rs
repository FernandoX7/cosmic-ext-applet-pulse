// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Cached `iced::widget::canvas` micro-visuals for Pulse top-bar pills:
//! - [`VisualData::Sparkline`] (`SparklineArea` & `SparklineLine`)
//! - [`VisualData::RadialRing`]
//! - [`VisualData::Bar`]
//! - [`VisualData::PerCoreMiniBars`]
//!
//! Each visual holds a borrowed `&canvas::Cache` owned by `PulseApplet` and is
//! cleared strictly on dirty [`crate::model::VisualRenderKey`] changes.

use std::f32::consts::{FRAC_PI_2, TAU};

use cosmic::iced::widget::canvas::{self, LineCap, LineJoin, Path, Stroke, path};
use cosmic::iced::{Color, Length, Point, Radians, Rectangle, Size, mouse};
use cosmic::{Element, Renderer, Theme};
use pulse_config::Rgba8;

use crate::model::VisualData;

/// Converts a `pulse-config` [`Rgba8`] color into an `iced` [`Color`].
#[inline]
pub(crate) fn rgba8_to_color(color: Rgba8) -> Color {
    let [red, green, blue, alpha] = color.to_rgba_f32();
    Color::from_rgba(red, green, blue, alpha)
}

/// Builds a fixed-size cached canvas widget for `data`, or returns `None` for [`VisualData::None`].
pub(crate) fn micro_visual<'a, Message: 'a>(
    data: VisualData,
    cache: &'a canvas::Cache,
    scale: f32,
    is_horizontal: bool,
    max_cross_px: f32,
) -> Option<Element<'a, Message>> {
    if matches!(data, VisualData::None) {
        return None;
    }

    let (w, h) = visual_dimensions(&data, scale, is_horizontal, max_cross_px);
    Some(
        canvas::Canvas::new(MicroVisualProgram { data, cache })
            .width(Length::Fixed(w))
            .height(Length::Fixed(h))
            .into(),
    )
}

/// Computes non-overflowing `(width, height)` in logical pixels matching `pulse-config`'s
/// `estimate_slot_width_px` reservations.
pub(crate) fn visual_dimensions(
    data: &VisualData,
    scale: f32,
    is_horizontal: bool,
    max_cross_px: f32,
) -> (f32, f32) {
    if matches!(data, VisualData::None) {
        return (0.0, 0.0);
    }
    let safe_cross = max_cross_px.max(4.0);
    let (base_w, base_h) = match data {
        VisualData::None => (0.0, 0.0),
        VisualData::Sparkline { .. } => (36.0 * scale, (14.0 * scale).min(safe_cross)),
        VisualData::RadialRing { .. } => {
            let side = (18.0 * scale).min(safe_cross);
            (side, side)
        }
        VisualData::Bar { .. } => (28.0 * scale, (6.0 * scale).min(safe_cross)),
        VisualData::PerCoreMiniBars { .. } => (32.0 * scale, (14.0 * scale).min(safe_cross)),
    };

    if is_horizontal {
        (base_w.ceil(), base_h.floor().max(4.0).min(safe_cross))
    } else {
        (
            base_w.min(safe_cross).floor().max(4.0).min(safe_cross),
            base_h.ceil().max(4.0),
        )
    }
}

#[derive(Debug)]
struct MicroVisualProgram<'a> {
    data: VisualData,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for MicroVisualProgram<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            let size = frame.size();
            if size.width < 2.0 || size.height < 2.0 {
                return;
            }
            match self.data {
                VisualData::None => {}
                VisualData::Bar {
                    ratio,
                    stroke,
                    track,
                } => draw_usage_bar(frame, size, ratio, stroke, track),
                VisualData::RadialRing {
                    ratio,
                    stroke,
                    track,
                } => draw_radial_ring(frame, size, ratio, stroke, track),
                VisualData::Sparkline {
                    area,
                    len,
                    values,
                    stroke,
                    fill_alpha,
                } => draw_sparkline(frame, size, area, &values[..len], stroke, fill_alpha),
                VisualData::PerCoreMiniBars {
                    len,
                    values,
                    stroke,
                    track,
                } => draw_per_core_bars(frame, size, &values[..len], stroke, track),
            }
        });

        vec![geometry]
    }
}

fn draw_usage_bar(frame: &mut canvas::Frame, size: Size, ratio: f32, stroke: Rgba8, track: Rgba8) {
    let radius = (size.height * 0.5).min(3.0);
    let track_color = Color {
        a: (f32::from(track.a) / 255.0).clamp(0.18, 0.45),
        ..rgba8_to_color(track)
    };
    let track_path = Path::rounded_rectangle(Point::ORIGIN, size, radius.into());
    frame.fill(&track_path, track_color);

    let clamped = ratio.clamp(0.0, 1.0);
    let fill_w = (size.width * clamped).max(if clamped > 0.0 {
        size.height * 0.6
    } else {
        0.0
    });
    if fill_w > 0.5 {
        let fill_size = Size::new(fill_w.min(size.width), size.height);
        let fill_path = Path::rounded_rectangle(Point::ORIGIN, fill_size, radius.into());
        frame.fill(&fill_path, rgba8_to_color(stroke));
    }
}

fn draw_radial_ring(
    frame: &mut canvas::Frame,
    size: Size,
    ratio: f32,
    stroke: Rgba8,
    track: Rgba8,
) {
    let stroke_w = (size.width.min(size.height) * 0.16).clamp(1.8, 3.0);
    let radius = (size.width.min(size.height) * 0.5) - (stroke_w * 0.5) - 0.5;
    if radius <= 1.0 {
        return;
    }

    let center = Point::new(size.width * 0.5, size.height * 0.5);
    let track_color = Color {
        a: (f32::from(track.a) / 255.0).clamp(0.20, 0.45),
        ..rgba8_to_color(track)
    };
    let track_circle = Path::circle(center, radius);
    frame.stroke(
        &track_circle,
        Stroke::default()
            .with_color(track_color)
            .with_width(stroke_w),
    );

    let clamped = ratio.clamp(0.0, 1.0);
    if clamped > 0.005 {
        let sweep = (clamped * TAU).min(TAU - 0.001);
        let arc_path = Path::new(|builder| {
            builder.arc(path::Arc {
                center,
                radius,
                start_angle: Radians(-FRAC_PI_2),
                end_angle: Radians(-FRAC_PI_2 + sweep),
            });
        });
        frame.stroke(
            &arc_path,
            Stroke::default()
                .with_color(rgba8_to_color(stroke))
                .with_width(stroke_w)
                .with_line_cap(LineCap::Round),
        );
    }
}

fn draw_sparkline(
    frame: &mut canvas::Frame,
    size: Size,
    area: bool,
    samples: &[f32],
    stroke: Rgba8,
    fill_alpha: f32,
) {
    let pad = 1.0_f32;
    let inner_w = (size.width - pad * 2.0).max(1.0);
    let inner_h = (size.height - pad * 2.0).max(1.0);
    let bottom_y = size.height - pad;

    let stroke_color = rgba8_to_color(stroke);

    // Subtle baseline so empty or flat idle sparklines remain anchored and legible.
    let baseline = Path::line(
        Point::new(pad, bottom_y),
        Point::new(size.width - pad, bottom_y),
    );
    frame.stroke(
        &baseline,
        Stroke::default()
            .with_color(Color {
                a: stroke_color.a * 0.25,
                ..stroke_color
            })
            .with_width(1.0),
    );

    if samples.is_empty() {
        return;
    }

    let count = samples.len();
    let point_at = |i: usize, val: f32| -> Point {
        #[allow(clippy::cast_precision_loss)]
        let x = if count <= 1 {
            size.width - pad
        } else {
            pad + (i as f32 / (count - 1) as f32) * inner_w
        };
        let y = bottom_y - val.clamp(0.0, 1.0) * inner_h;
        Point::new(x, y)
    };

    if count == 1 {
        let p = point_at(0, samples[0]);
        let dot = Path::circle(p, 1.4);
        frame.fill(&dot, stroke_color);
        return;
    }

    if area && fill_alpha > 0.01 {
        let fill_path = Path::new(|builder| {
            let first = point_at(0, samples[0]);
            builder.move_to(Point::new(first.x, bottom_y));
            builder.line_to(first);
            for (i, &val) in samples.iter().enumerate().skip(1) {
                builder.line_to(point_at(i, val));
            }
            let last_x = point_at(count - 1, samples[count - 1]).x;
            builder.line_to(Point::new(last_x, bottom_y));
            builder.close();
        });
        let fill_color = Color {
            a: (stroke_color.a * fill_alpha).clamp(0.0, 1.0),
            ..stroke_color
        };
        frame.fill(&fill_path, fill_color);
    }

    let line_path = Path::new(|builder| {
        builder.move_to(point_at(0, samples[0]));
        for (i, &val) in samples.iter().enumerate().skip(1) {
            builder.line_to(point_at(i, val));
        }
    });
    frame.stroke(
        &line_path,
        Stroke::default()
            .with_color(stroke_color)
            .with_width(1.4)
            .with_line_join(LineJoin::Round)
            .with_line_cap(LineCap::Round),
    );
}

fn per_core_bar_geometry(width: f32, count: usize) -> (f32, f32) {
    if count == 0 || width <= 0.0 {
        return (0.0, 0.0);
    }
    #[allow(clippy::cast_precision_loss)]
    let count_f = count as f32;
    let preferred_gap = if count > 10 { 0.75_f32 } else { 1.25_f32 };
    let gap_count = (count_f - 1.0).max(0.0);
    // Shrink gap smoothly if canvas width is narrow (e.g. XS vertical side panel) so
    // every bar stays strictly inside `[0, width]` without overflowing right-edge bounds.
    let gap = if gap_count > 0.0 && count_f + gap_count * preferred_gap > width {
        ((width - count_f) / gap_count).clamp(0.0, preferred_gap)
    } else {
        preferred_gap
    };
    let bar_w = ((width - gap_count * gap) / count_f).max(0.5);
    (bar_w, gap)
}

fn draw_per_core_bars(
    frame: &mut canvas::Frame,
    size: Size,
    values: &[f32],
    stroke: Rgba8,
    track: Rgba8,
) {
    if values.is_empty() {
        return;
    }

    let (bar_w, gap) = per_core_bar_geometry(size.width, values.len());
    let pad_y = 0.5_f32;
    let max_h = (size.height - pad_y * 2.0).max(2.0);

    let track_color = Color {
        a: (f32::from(track.a) / 255.0).clamp(0.16, 0.35),
        ..rgba8_to_color(track)
    };
    let fill_color = rgba8_to_color(stroke);

    for (i, &val) in values.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let x = i as f32 * (bar_w + gap);
        let bg_rect = Path::rectangle(Point::new(x, pad_y), Size::new(bar_w, max_h));
        frame.fill(&bg_rect, track_color);

        let bar_h = (val.clamp(0.0, 1.0) * max_h).max(1.2);
        let y = pad_y + (max_h - bar_h);
        let fg_rect = Path::rectangle(Point::new(x, y), Size::new(bar_w, bar_h));
        frame.fill(&fg_rect, fill_color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_dimensions_clamp_to_panel_cross_axis_in_both_orientations() {
        let spark = VisualData::Sparkline {
            area: true,
            len: 0,
            values: [0.0; crate::model::SPARKLINE_BINS],
            stroke: Rgba8::WHITE,
            fill_alpha: 0.22,
        };
        let (hw, hh) = visual_dimensions(&spark, 1.0, true, 24.0);
        assert_eq!((hw, hh), (36.0, 14.0));

        // Vertical narrow panel clamps width to panel cross-axis.
        let (vw, vh) = visual_dimensions(&spark, 1.0, false, 20.0);
        assert_eq!((vw, vh), (20.0, 14.0));

        let ring = VisualData::RadialRing {
            ratio: 0.5,
            stroke: Rgba8::WHITE,
            track: Rgba8::BLACK,
        };
        let (rw, rh) = visual_dimensions(&ring, 1.0, true, 16.0);
        assert_eq!((rw, rh), (16.0, 16.0));

        // Ultra-narrow custom vertical panel (< 12px inner content) must never exceed `max_cross_px`.
        let (narrow_w, narrow_h) = visual_dimensions(&ring, 1.15, false, 8.0);
        assert!(narrow_w <= 8.0);
        assert!(narrow_h <= 8.0);
        let (frac_w, _) = visual_dimensions(&spark, 1.0, false, 17.6);
        assert!(frac_w <= 17.6);
    }

    #[test]
    fn per_core_bars_fit_strictly_inside_narrow_vertical_canvas() {
        for &w in &[16.0_f32, 20.0, 22.0, 28.0, 32.0] {
            let (bar_w, gap) = per_core_bar_geometry(w, 16);
            let total = 16.0 * bar_w + 15.0 * gap;
            assert!(bar_w > 0.0);
            assert!(
                total <= w + 0.01,
                "16 bars ({total}px) overflowed narrow width {w}px"
            );
        }
    }
}

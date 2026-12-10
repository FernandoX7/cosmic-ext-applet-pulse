// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Stack-allocated chart data series and unified `tiny-skia` (`iced::widget::canvas`)
//! chart primitives with batched geometry construction and single-program monomorphization.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::canvas::{self, Fill, Gradient, LineCap, LineJoin, Path, Stroke, path};
use cosmic::iced::widget::text::Alignment as TextAlign;
use cosmic::iced::{Color, Length, Pixels, Point, Radians, Rectangle, Size, mouse};
use cosmic::{Element, Renderer, Theme, font};
use pulse_config::{ResolvedModuleColors, Rgba8};

use crate::visuals::rgba8_to_color;

use super::{DONUT_MAX_SEGMENTS, PER_CORE_MAX_BARS, SPARKLINE_MAX_SAMPLES};

// ============================================================================
// Unified Canvas Program (1 `Canvas<ChartProgram>` Monomorphization Instead of 5)
// ============================================================================

#[derive(Debug)]
enum ChartKind {
    AreaSparkline(Box<(SparklineSeries, AreaSparklineConfig)>),
    SemicircleGauge(SemicircleGaugeConfig),
    SegmentedDonut(DonutRingConfig),
    PerCoreBarGrid(Box<(PerCoreValues, PerCoreBarGridConfig)>),
    ThinProgressBar(ThinProgressBarConfig),
}

#[derive(Debug)]
struct ChartProgram<'a> {
    kind: ChartKind,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for ChartProgram<'_> {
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
            match &self.kind {
                ChartKind::AreaSparkline(boxed) => {
                    let (series, config) = boxed.as_ref();
                    draw_area_sparkline(frame, size, series, config);
                }
                ChartKind::SemicircleGauge(config) => {
                    draw_semicircle_gauge(frame, size, config);
                }
                ChartKind::SegmentedDonut(config) => {
                    draw_segmented_donut(frame, size, config);
                }
                ChartKind::PerCoreBarGrid(boxed) => {
                    let (values, config) = boxed.as_ref();
                    draw_per_core_bar_grid(frame, size, values.as_slice(), *config);
                }
                ChartKind::ThinProgressBar(config) => {
                    draw_thin_progress_bar(frame, size, *config);
                }
            }
        });
        vec![geometry]
    }
}

// ============================================================================
// 1. Area Sparkline
// ============================================================================

/// Stack-allocated normalized `[0.0, 1.0]` time-series slice (up to 60 samples).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SparklineSeries {
    samples: [f32; SPARKLINE_MAX_SAMPLES],
    len: usize,
}

impl Default for SparklineSeries {
    fn default() -> Self {
        Self::empty()
    }
}

impl SparklineSeries {
    /// Creates an empty series.
    pub(crate) const fn empty() -> Self {
        Self {
            samples: [0.0; SPARKLINE_MAX_SAMPLES],
            len: 0,
        }
    }

    /// Builds a normalized `[0.0, 1.0]` series from pre-normalized values, keeping the most
    /// recent `SPARKLINE_MAX_SAMPLES` entries. Non-finite values clamp cleanly to `0.0`.
    #[allow(dead_code)]
    pub(crate) fn from_slice(values: &[f32]) -> Self {
        let mut out = Self::empty();
        let skip = values.len().saturating_sub(SPARKLINE_MAX_SAMPLES);
        for &val in &values[skip..] {
            let safe = if val.is_finite() {
                val.clamp(0.0, 1.0)
            } else {
                0.0
            };
            out.samples[out.len] = safe;
            out.len += 1;
        }
        out
    }

    /// Normalizes an iterator of raw values by `max_value` into `[0.0, 1.0]`, retaining the
    /// newest `SPARKLINE_MAX_SAMPLES` items.
    pub(crate) fn from_iter_normalized(
        iter: impl IntoIterator<Item = f32>,
        max_value: f32,
    ) -> Self {
        let denom = if max_value.is_finite() && max_value > 0.0 {
            max_value
        } else {
            100.0
        };
        let mut ring = [0.0_f32; SPARKLINE_MAX_SAMPLES];
        let mut total = 0_usize;
        for raw in iter {
            let norm = if raw.is_finite() && raw > 0.0 {
                (raw / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ring[total % SPARKLINE_MAX_SAMPLES] = norm;
            total = total.saturating_add(1);
        }
        Self::from_ring_raw(ring, total)
    }

    /// Auto-scales an unbounded throughput series (e.g. disk or network bytes/sec) against
    /// `max(peak, min_ceiling)` and returns `(normalized_series, effective_ceiling)`.
    #[allow(dead_code)]
    pub(crate) fn from_iter_auto_scale(
        iter: impl IntoIterator<Item = f64>,
        min_ceiling: f64,
    ) -> (Self, f64) {
        let mut raw_ring = [0.0_f64; SPARKLINE_MAX_SAMPLES];
        let mut total = 0_usize;
        for raw in iter {
            let safe = if raw.is_finite() && raw > 0.0 {
                raw
            } else {
                0.0
            };
            raw_ring[total % SPARKLINE_MAX_SAMPLES] = safe;
            total = total.saturating_add(1);
        }

        let count = total.min(SPARKLINE_MAX_SAMPLES);
        let start = if total > SPARKLINE_MAX_SAMPLES {
            total % SPARKLINE_MAX_SAMPLES
        } else {
            0
        };
        let mut peak = if min_ceiling.is_finite() && min_ceiling > 0.0 {
            min_ceiling
        } else {
            1.0
        };
        for i in 0..count {
            let v = raw_ring[(start + i) % SPARKLINE_MAX_SAMPLES];
            if v > peak {
                peak = v;
            }
        }

        let mut out = Self::empty();
        for i in 0..count {
            let v = raw_ring[(start + i) % SPARKLINE_MAX_SAMPLES];
            #[allow(clippy::cast_possible_truncation)]
            let norm = (v / peak).clamp(0.0, 1.0) as f32;
            out.samples[i] = norm;
        }
        out.len = count;
        (out, peak)
    }

    /// Normalizes `values` by `max_value` into `[0.0, 1.0]`, cleanly downsampling slices
    /// longer than [`SPARKLINE_MAX_SAMPLES`] (e.g. 300s 5-minute history) into 60 evenly
    /// averaged points with zero heap allocation.
    #[allow(dead_code)]
    pub(crate) fn from_iter_downsampled(values: &[f32], max_value: f32) -> Self {
        Self::from_slice_mapped_downsampled(values, max_value, |&v| v)
    }

    /// Extracts, normalizes, and downsamples an arbitrary slice (e.g. `&[HistoryPoint]`)
    /// into at most [`SPARKLINE_MAX_SAMPLES`] points with zero heap allocation.
    #[allow(dead_code)]
    pub(crate) fn from_slice_mapped_downsampled<T>(
        items: &[T],
        max_value: f32,
        mut extract: impl FnMut(&T) -> f32,
    ) -> Self {
        if items.is_empty() {
            return Self::empty();
        }
        let denom = if max_value.is_finite() && max_value > 0.0 {
            max_value
        } else {
            100.0
        };
        let mut out = Self::empty();
        let n = items.len();
        if n <= SPARKLINE_MAX_SAMPLES {
            for item in items {
                let raw = extract(item);
                let norm = if raw.is_finite() && raw > 0.0 {
                    (raw / denom).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                out.samples[out.len] = norm;
                out.len += 1;
            }
            return out;
        }

        for (bin, slot) in out.samples.iter_mut().enumerate() {
            let start = bin * n / SPARKLINE_MAX_SAMPLES;
            let end = ((bin + 1) * n / SPARKLINE_MAX_SAMPLES)
                .max(start + 1)
                .min(n);
            let mut sum = 0.0_f64;
            let bucket_len = end - start;
            for item in &items[start..end] {
                let raw = extract(item);
                if raw.is_finite() && raw > 0.0 {
                    sum += f64::from((raw / denom).clamp(0.0, 1.0));
                }
            }
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let avg = (sum / bucket_len as f64).clamp(0.0, 1.0) as f32;
            *slot = avg;
        }
        out.len = SPARKLINE_MAX_SAMPLES;
        out
    }

    /// Auto-scales an unbounded `f64` throughput slice against `max(peak, min_ceiling)` and
    /// downsamples slices longer than [`SPARKLINE_MAX_SAMPLES`] into 60 averaged points with
    /// zero heap allocation, returning `(normalized_series, effective_ceiling)`.
    #[allow(dead_code)]
    pub(crate) fn from_slice_auto_scale_downsampled(
        values: &[f64],
        min_ceiling: f64,
    ) -> (Self, f64) {
        let mut peak = if min_ceiling.is_finite() && min_ceiling > 0.0 {
            min_ceiling
        } else {
            1.0
        };
        if values.is_empty() {
            return (Self::empty(), peak);
        }

        let n = values.len();
        if n <= SPARKLINE_MAX_SAMPLES {
            for &raw in values {
                if raw.is_finite() && raw > peak {
                    peak = raw;
                }
            }
            let mut out = Self::empty();
            for &raw in values {
                let safe = if raw.is_finite() && raw > 0.0 {
                    raw
                } else {
                    0.0
                };
                #[allow(clippy::cast_possible_truncation)]
                let norm = (safe / peak).clamp(0.0, 1.0) as f32;
                out.samples[out.len] = norm;
                out.len += 1;
            }
            return (out, peak);
        }

        let mut bucket_avgs = [0.0_f64; SPARKLINE_MAX_SAMPLES];
        for (bin, slot) in bucket_avgs.iter_mut().enumerate() {
            let start = bin * n / SPARKLINE_MAX_SAMPLES;
            let end = ((bin + 1) * n / SPARKLINE_MAX_SAMPLES)
                .max(start + 1)
                .min(n);
            let mut sum = 0.0_f64;
            for &raw in &values[start..end] {
                if raw.is_finite() && raw > 0.0 {
                    sum += raw;
                }
            }
            #[allow(clippy::cast_precision_loss)]
            let avg = sum / (end - start) as f64;
            *slot = avg;
            if avg > peak {
                peak = avg;
            }
        }

        let mut out = Self::empty();
        for (bin, &avg) in bucket_avgs.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            let norm = (avg / peak).clamp(0.0, 1.0) as f32;
            out.samples[bin] = norm;
        }
        out.len = SPARKLINE_MAX_SAMPLES;
        (out, peak)
    }

    /// Auto-scales a pair of series sharing a common peak ceiling (e.g. Disk Read/Write or
    /// Network RX/TX from a 60-sample `VecDeque<(f64, f64)>`) with zero heap allocation.
    #[allow(dead_code)]
    pub(crate) fn from_iter_pair_auto_scale(
        iter: impl IntoIterator<Item = (f64, f64)>,
        min_ceiling: f64,
    ) -> (Self, Self, f64) {
        let mut ring_a = [0.0_f64; SPARKLINE_MAX_SAMPLES];
        let mut ring_b = [0.0_f64; SPARKLINE_MAX_SAMPLES];
        let mut total = 0_usize;
        for (a, b) in iter {
            let sa = if a.is_finite() && a > 0.0 { a } else { 0.0 };
            let sb = if b.is_finite() && b > 0.0 { b } else { 0.0 };
            let idx = total % SPARKLINE_MAX_SAMPLES;
            ring_a[idx] = sa;
            ring_b[idx] = sb;
            total = total.saturating_add(1);
        }

        let count = total.min(SPARKLINE_MAX_SAMPLES);
        let start = if total > SPARKLINE_MAX_SAMPLES {
            total % SPARKLINE_MAX_SAMPLES
        } else {
            0
        };
        let mut peak = if min_ceiling.is_finite() && min_ceiling > 0.0 {
            min_ceiling
        } else {
            1.0
        };
        for i in 0..count {
            let idx = (start + i) % SPARKLINE_MAX_SAMPLES;
            if ring_a[idx] > peak {
                peak = ring_a[idx];
            }
            if ring_b[idx] > peak {
                peak = ring_b[idx];
            }
        }

        let mut out_a = Self::empty();
        let mut out_b = Self::empty();
        for i in 0..count {
            let idx = (start + i) % SPARKLINE_MAX_SAMPLES;
            #[allow(clippy::cast_possible_truncation)]
            {
                out_a.samples[i] = (ring_a[idx] / peak).clamp(0.0, 1.0) as f32;
                out_b.samples[i] = (ring_b[idx] / peak).clamp(0.0, 1.0) as f32;
            }
        }
        out_a.len = count;
        out_b.len = count;
        (out_a, out_b, peak)
    }

    fn from_ring_raw(ring: [f32; SPARKLINE_MAX_SAMPLES], total: usize) -> Self {
        let count = total.min(SPARKLINE_MAX_SAMPLES);
        let start = if total > SPARKLINE_MAX_SAMPLES {
            total % SPARKLINE_MAX_SAMPLES
        } else {
            0
        };
        let mut out = Self::empty();
        for i in 0..count {
            out.samples[i] = ring[(start + i) % SPARKLINE_MAX_SAMPLES];
        }
        out.len = count;
        out
    }

    /// Returns the number of stored samples (`<= SPARKLINE_MAX_SAMPLES`).
    #[allow(dead_code)]
    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if no samples are stored.
    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns stored normalized samples in chronological order (oldest to newest).
    pub(crate) fn as_slice(&self) -> &[f32] {
        &self.samples[..self.len]
    }
}

/// Visual configuration for [`area_sparkline`], driven by `pulse-config`'s [`pulse_config::ColorResolver`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AreaSparklineConfig {
    /// Primary curve stroke color.
    pub(crate) stroke: Rgba8,
    /// Peak translucent area fill opacity in `[0.0, 1.0]` (fades vertically toward baseline).
    pub(crate) fill_alpha: f32,
    /// Subtle baseline and optional 50% horizontal reference line color.
    pub(crate) grid_color: Rgba8,
    /// Stroke thickness in logical pixels.
    pub(crate) stroke_width: f32,
    /// Draws a subtle 50% horizontal reference hairline.
    pub(crate) show_midline: bool,
    /// Highlights the newest sample point with a crisp terminal dot.
    pub(crate) highlight_latest_dot: bool,
    /// Optional overlaid secondary series (e.g. Disk Write or Net TX) with its own stroke color.
    pub(crate) secondary: Option<(SparklineSeries, Rgba8)>,
}

impl AreaSparklineConfig {
    /// Builds a sensible default sparkline style from resolved module palette colors.
    pub(crate) fn from_module_colors(colors: ResolvedModuleColors) -> Self {
        Self {
            stroke: colors.graph_stroke,
            fill_alpha: colors.graph_fill_alpha,
            grid_color: colors.secondary_text,
            stroke_width: 1.6,
            show_midline: true,
            highlight_latest_dot: true,
            secondary: None,
        }
    }
}

/// Renders a cached `tiny-skia` area sparkline widget.
pub(crate) fn area_sparkline<'a, Message: 'a>(
    series: &SparklineSeries,
    config: &AreaSparklineConfig,
    cache: &'a canvas::Cache,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    canvas::Canvas::new(ChartProgram {
        kind: ChartKind::AreaSparkline(Box::new((*series, *config))),
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(12.0)))
    .into()
}

fn draw_area_sparkline(
    frame: &mut canvas::Frame,
    size: Size,
    series: &SparklineSeries,
    config: &AreaSparklineConfig,
) {
    if size.width < 4.0 || size.height < 4.0 {
        return;
    }

    let pad_x = 2.0_f32;
    let pad_y = 2.5_f32;
    let inner_w = (size.width - pad_x * 2.0).max(1.0);
    let inner_h = (size.height - pad_y * 2.0).max(1.0);
    let bottom_y = size.height - pad_y;
    let mid_y = pad_y + inner_h * 0.5;

    let grid_base = rgba8_to_color(config.grid_color);
    let baseline = Path::line(
        Point::new(pad_x, bottom_y),
        Point::new(size.width - pad_x, bottom_y),
    );
    frame.stroke(
        &baseline,
        Stroke::default()
            .with_color(Color {
                a: (grid_base.a * 0.22).clamp(0.05, 0.30),
                ..grid_base
            })
            .with_width(1.0),
    );

    if config.show_midline {
        let midline = Path::line(
            Point::new(pad_x, mid_y),
            Point::new(size.width - pad_x, mid_y),
        );
        frame.stroke(
            &midline,
            Stroke::default()
                .with_color(Color {
                    a: (grid_base.a * 0.12).clamp(0.03, 0.18),
                    ..grid_base
                })
                .with_width(0.8),
        );
    }

    // Draw optional secondary series first so the primary curve stays crisp on top.
    if let Some((sec_series, sec_rgba)) = config.secondary {
        draw_single_sparkline_curve(
            frame,
            sec_series.as_slice(),
            pad_x,
            bottom_y,
            inner_w,
            inner_h,
            sec_rgba,
            (config.fill_alpha * 0.55).clamp(0.0, 1.0),
            (config.stroke_width * 0.85).max(1.1),
            false,
        );
    }

    draw_single_sparkline_curve(
        frame,
        series.as_slice(),
        pad_x,
        bottom_y,
        inner_w,
        inner_h,
        config.stroke,
        config.fill_alpha,
        config.stroke_width.clamp(1.0, 3.0),
        config.highlight_latest_dot,
    );
}

/// Projects `samples` onto canvas coordinates once on the stack and coalesces strictly
/// horizontal collinear runs (`< 0.01 px` vertical deviation) so flat idle segments avoid
/// dozens of redundant `tiny-skia` `LineJoin::Round` tessellations with zero visual drift.
pub(super) fn simplify_sparkline_points(
    samples: &[f32],
    pad_x: f32,
    bottom_y: f32,
    inner_w: f32,
    inner_h: f32,
) -> ([Point; SPARKLINE_MAX_SAMPLES], usize, bool) {
    let count = samples.len().min(SPARKLINE_MAX_SAMPLES);
    let mut raw = [Point::ORIGIN; SPARKLINE_MAX_SAMPLES];
    let mut any_above_baseline = false;

    #[allow(clippy::cast_precision_loss)]
    let denom = if count > 1 { (count - 1) as f32 } else { 1.0 };

    for (i, &val) in samples.iter().take(count).enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let x = if count <= 1 {
            pad_x + inner_w
        } else {
            pad_x + (i as f32 / denom) * inner_w
        };
        let clamped = val.clamp(0.0, 1.0);
        let y = bottom_y - clamped * inner_h;
        if bottom_y - y > 0.05 {
            any_above_baseline = true;
        }
        raw[i] = Point::new(x, y);
    }

    if count <= 2 {
        return (raw, count, any_above_baseline);
    }

    let mut out = [Point::ORIGIN; SPARKLINE_MAX_SAMPLES];
    out[0] = raw[0];
    let mut out_len = 1_usize;
    let mut last_kept_y = raw[0].y;

    for i in 1..(count - 1) {
        let cur = raw[i];
        let next = raw[i + 1];
        if (cur.y - last_kept_y).abs() < 0.01 && (next.y - last_kept_y).abs() < 0.01 {
            continue;
        }
        out[out_len] = cur;
        out_len += 1;
        last_kept_y = cur.y;
    }

    out[out_len] = raw[count - 1];
    out_len += 1;
    (out, out_len, any_above_baseline)
}

#[allow(clippy::too_many_arguments)]
fn draw_single_sparkline_curve(
    frame: &mut canvas::Frame,
    samples: &[f32],
    pad_x: f32,
    bottom_y: f32,
    inner_w: f32,
    inner_h: f32,
    stroke_rgba: Rgba8,
    fill_alpha: f32,
    stroke_width: f32,
    highlight_latest_dot: bool,
) {
    if samples.is_empty() {
        return;
    }

    let stroke_color = rgba8_to_color(stroke_rgba);
    let (points, count, any_above_baseline) =
        simplify_sparkline_points(samples, pad_x, bottom_y, inner_w, inner_h);

    if count < 2 {
        return;
    }

    let active = &points[..count];
    let safe_alpha = if fill_alpha.is_finite() {
        fill_alpha.clamp(0.0, 1.0)
    } else {
        0.0
    };

    if safe_alpha > 0.01 && any_above_baseline {
        let fill_path = Path::new(|builder| {
            let first = active[0];
            builder.move_to(Point::new(first.x, bottom_y));
            builder.line_to(first);
            for &pt in &active[1..] {
                builder.line_to(pt);
            }
            let last_x = active[count - 1].x;
            builder.line_to(Point::new(last_x, bottom_y));
            builder.close();
        });

        let top_color = Color {
            a: (stroke_color.a * safe_alpha).clamp(0.0, 1.0),
            ..stroke_color
        };
        let bottom_color = Color {
            a: (stroke_color.a * safe_alpha * 0.12).clamp(0.0, 1.0),
            ..stroke_color
        };
        let grad = canvas::gradient::Linear::new(
            Point::new(pad_x, bottom_y - inner_h),
            Point::new(pad_x, bottom_y),
        )
        .add_stop(0.0, top_color)
        .add_stop(1.0, bottom_color);

        frame.fill(&fill_path, Fill::from(Gradient::Linear(grad)));
    }

    let line_path = Path::new(|builder| {
        builder.move_to(active[0]);
        for &pt in &active[1..] {
            builder.line_to(pt);
        }
    });
    frame.stroke(
        &line_path,
        Stroke::default()
            .with_color(stroke_color)
            .with_width(stroke_width)
            .with_line_join(LineJoin::Round)
            .with_line_cap(LineCap::Round),
    );

    if highlight_latest_dot {
        frame.fill(
            &Path::circle(active[count - 1], stroke_width * 1.35),
            stroke_color,
        );
    }
}

// ============================================================================
// 2. Semicircle RPM Gauge
// ============================================================================

/// Visual configuration for [`semicircle_gauge`] (180° arc track + sweep + centered readout).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SemicircleGaugeConfig {
    /// Normalized fill ratio in `[0.0, 1.0]` (e.g. `rpm / max_rpm`).
    pub(crate) ratio: f32,
    /// Active filled arc sweep color.
    pub(crate) stroke: Rgba8,
    /// Background arc track color.
    pub(crate) track: Rgba8,
    /// Primary centered readout (e.g. `"2400"` or `"--"`).
    pub(crate) value_text: String,
    /// Color of `value_text`.
    pub(crate) value_color: Rgba8,
    /// Optional compact secondary label below `value_text` (e.g. `"RPM"` or `"Fan 1"`).
    pub(crate) unit_text: Option<String>,
    /// Color of `unit_text`.
    pub(crate) unit_color: Rgba8,
    /// Arc stroke thickness in logical pixels.
    pub(crate) stroke_width: f32,
}

/// Formats a fan tachometer speed compactly so 5-digit server/workstation fans
/// (`>= 10_000 RPM`, e.g. `"10.4k"`) never overflow a 42 px semicircle gauge cavity.
pub(crate) fn format_gauge_rpm(rpm: u32) -> String {
    if rpm >= 10_000 {
        format!("{:.1}k", f64::from(rpm) / 1_000.0)
    } else {
        rpm.to_string()
    }
}

/// Renders a cached `tiny-skia` 180° semicircle RPM/load gauge widget.
pub(crate) fn semicircle_gauge<'a, Message: 'a>(
    config: SemicircleGaugeConfig,
    cache: &'a canvas::Cache,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    canvas::Canvas::new(ChartProgram {
        kind: ChartKind::SemicircleGauge(config),
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(32.0)))
    .into()
}

fn draw_semicircle_gauge(frame: &mut canvas::Frame, size: Size, config: &SemicircleGaugeConfig) {
    if size.width < 16.0 || size.height < 16.0 {
        return;
    }

    let stroke_w = config.stroke_width.clamp(2.5, 10.0);
    let pad_x = stroke_w * 0.5 + 2.0;
    let pad_top = stroke_w * 0.5 + 2.0;
    let bottom_margin = if config.unit_text.is_some() {
        11.0
    } else {
        4.0
    };

    let half_w_room = (size.width * 0.5) - pad_x;
    let vert_room = size.height - pad_top - bottom_margin;
    let radius = half_w_room.min(vert_room).max(6.0);
    let center = Point::new(size.width * 0.5, pad_top + radius);

    let track_rgba = rgba8_to_color(config.track);
    let track_color = Color {
        a: (track_rgba.a * 0.28).clamp(0.14, 0.42),
        ..track_rgba
    };

    // Full 180° top semicircle from PI (9 o'clock) clockwise to TAU (3 o'clock).
    let track_arc = Path::new(|builder| {
        builder.arc(path::Arc {
            center,
            radius,
            start_angle: Radians(PI),
            end_angle: Radians(TAU),
        });
    });
    frame.stroke(
        &track_arc,
        Stroke::default()
            .with_color(track_color)
            .with_width(stroke_w)
            .with_line_cap(LineCap::Round),
    );

    let clamped = if config.ratio.is_finite() {
        config.ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if clamped > 0.005 {
        let sweep = (clamped * PI).min(PI);
        let fill_arc = Path::new(|builder| {
            builder.arc(path::Arc {
                center,
                radius,
                start_angle: Radians(PI),
                end_angle: Radians(PI + sweep),
            });
        });
        frame.stroke(
            &fill_arc,
            Stroke::default()
                .with_color(rgba8_to_color(config.stroke))
                .with_width(stroke_w)
                .with_line_cap(LineCap::Round),
        );
    }

    // Centered primary numeric value inside the semicircle cavity, positioned cleanly
    // above the arc baseline so optional unit text ("RPM") keeps clear breathing room
    // above the canvas bottom edge and any label rendered beneath the gauge.
    let val_size = (radius * 0.40).clamp(10.0, 14.5);
    let val_y = if config.unit_text.is_some() {
        center.y - val_size * 0.56
    } else {
        center.y - val_size * 0.14
    };
    frame.fill_text(canvas::Text {
        content: config.value_text.clone(),
        position: Point::new(center.x, val_y),
        color: rgba8_to_color(config.value_color),
        size: Pixels(val_size),
        font: font::mono(),
        align_x: TextAlign::from(Horizontal::Center),
        align_y: Vertical::Center,
        ..canvas::Text::default()
    });

    if let Some(ref unit) = config.unit_text {
        let unit_size = (radius * 0.25).clamp(8.0, 9.5);
        frame.fill_text(canvas::Text {
            content: unit.clone(),
            position: Point::new(center.x, center.y + unit_size * 0.30),
            color: rgba8_to_color(config.unit_color),
            size: Pixels(unit_size),
            font: font::default(),
            align_x: TextAlign::from(Horizontal::Center),
            align_y: Vertical::Center,
            ..canvas::Text::default()
        });
    }
}

// ============================================================================
// 3. Segmented Donut Ring (Active / Cache / Free)
// ============================================================================

/// A single colored arc segment in [`DonutRingConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct DonutSegment {
    /// Non-negative fraction in `[0.0, 1.0]` of the full donut circumference.
    pub(crate) fraction: f32,
    /// Segment stroke color resolved from `ColorResolver`.
    pub(crate) color: Rgba8,
}

impl DonutSegment {
    /// Constructs a new [`DonutSegment`].
    pub(crate) const fn new(fraction: f32, color: Rgba8) -> Self {
        Self { fraction, color }
    }
}

/// Visual configuration for [`segmented_donut`] (e.g. Memory `Active` / `Cache` / `Free`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DonutRingConfig {
    /// Up to [`DONUT_MAX_SEGMENTS`] colored segments rendered clockwise from 12 o'clock.
    pub(crate) segments: [DonutSegment; DONUT_MAX_SEGMENTS],
    /// Number of active entries in `segments` (`<= DONUT_MAX_SEGMENTS`).
    pub(crate) segment_count: usize,
    /// Background ring color representing the free/remaining portion.
    pub(crate) track: Rgba8,
    /// Ring stroke thickness in logical pixels.
    pub(crate) stroke_width: f32,
    /// Optional primary centered text (e.g. `"54%"`).
    pub(crate) center_primary: Option<String>,
    /// Optional secondary centered caption below primary text (e.g. `"17.3G"`).
    pub(crate) center_secondary: Option<String>,
    /// Text color for `center_primary`.
    pub(crate) primary_color: Rgba8,
    /// Text color for `center_secondary`.
    pub(crate) secondary_color: Rgba8,
}

impl DonutRingConfig {
    /// Convenience constructor for the standard Memory (`Active` / `Cache` / `Free`) donut.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn memory_active_cache_free(
        active_fraction: f32,
        cache_fraction: f32,
        active_color: Rgba8,
        cache_color: Rgba8,
        free_track: Rgba8,
        primary_color: Rgba8,
        secondary_color: Rgba8,
        center_primary: Option<String>,
        center_secondary: Option<String>,
    ) -> Self {
        let mut segments = [DonutSegment::default(); DONUT_MAX_SEGMENTS];
        segments[0] = DonutSegment::new(active_fraction, active_color);
        segments[1] = DonutSegment::new(cache_fraction, cache_color);
        Self {
            segments,
            segment_count: 2,
            track: free_track,
            stroke_width: 7.5,
            center_primary,
            center_secondary,
            primary_color,
            secondary_color,
        }
    }
}

/// Normalizes up to `DONUT_MAX_SEGMENTS` segment fractions so their sum never exceeds `1.0`.
pub(crate) fn normalize_donut_fractions(segments: &[DonutSegment]) -> [f32; DONUT_MAX_SEGMENTS] {
    let mut out = [0.0_f32; DONUT_MAX_SEGMENTS];
    let count = segments.len().min(DONUT_MAX_SEGMENTS);
    let mut sum = 0.0_f32;
    for (i, seg) in segments.iter().take(count).enumerate() {
        let f = if seg.fraction.is_finite() && seg.fraction > 0.0 {
            seg.fraction
        } else {
            0.0
        };
        out[i] = f;
        sum += f;
    }
    if sum > 1.0 {
        for slot in &mut out[..count] {
            *slot /= sum;
        }
    }
    out
}

/// Renders a cached `tiny-skia` segmented donut ring widget with square `diameter_px × diameter_px` bounds.
pub(crate) fn segmented_donut<'a, Message: 'a>(
    config: DonutRingConfig,
    cache: &'a canvas::Cache,
    diameter_px: f32,
) -> Element<'a, Message> {
    let side = diameter_px.max(24.0);
    canvas::Canvas::new(ChartProgram {
        kind: ChartKind::SegmentedDonut(config),
        cache,
    })
    .width(Length::Fixed(side))
    .height(Length::Fixed(side))
    .into()
}

fn draw_segmented_donut(frame: &mut canvas::Frame, size: Size, config: &DonutRingConfig) {
    let diameter = size.width.min(size.height);
    if diameter < 16.0 {
        return;
    }

    let stroke_w = config.stroke_width.clamp(2.5, diameter * 0.22);
    let radius = (diameter * 0.5) - (stroke_w * 0.5) - 1.0;
    if radius <= 2.0 {
        return;
    }
    let center = Point::new(size.width * 0.5, size.height * 0.5);

    // Full free/background ring track.
    let track_rgba = rgba8_to_color(config.track);
    let track_color = Color {
        a: (track_rgba.a * 0.25).clamp(0.14, 0.38),
        ..track_rgba
    };
    frame.stroke(
        &Path::circle(center, radius),
        Stroke::default()
            .with_color(track_color)
            .with_width(stroke_w),
    );

    let count = config.segment_count.min(DONUT_MAX_SEGMENTS);
    let active_segments = &config.segments[..count];
    let norm = normalize_donut_fractions(active_segments);
    let visible_count = norm[..count].iter().filter(|&&f| f > 0.004).count();
    let gap_rad = if visible_count > 1 { 0.04_f32 } else { 0.0 };
    let line_cap = if visible_count <= 1 {
        LineCap::Round
    } else {
        LineCap::Butt
    };

    let mut angle = -FRAC_PI_2;
    for (seg, &frac) in active_segments.iter().zip(norm.iter()) {
        if frac <= 0.004 {
            continue;
        }
        let raw_sweep = (frac * TAU).min(TAU - 0.002);
        let sweep = (raw_sweep - gap_rad).max(0.015);
        let start = angle + gap_rad * 0.5;
        let end = start + sweep;

        let arc = Path::new(|builder| {
            builder.arc(path::Arc {
                center,
                radius,
                start_angle: Radians(start),
                end_angle: Radians(end),
            });
        });
        frame.stroke(
            &arc,
            Stroke::default()
                .with_color(rgba8_to_color(seg.color))
                .with_width(stroke_w)
                .with_line_cap(line_cap),
        );
        angle += raw_sweep;
    }

    // Centered primary + secondary labels inside the donut cavity.
    match (&config.center_primary, &config.center_secondary) {
        (Some(primary), Some(secondary)) => {
            let p_size = (radius * 0.44).clamp(10.0, 14.5);
            let s_size = (radius * 0.30).clamp(8.5, 10.5);
            frame.fill_text(canvas::Text {
                content: primary.clone(),
                position: Point::new(center.x, center.y - s_size * 0.52),
                color: rgba8_to_color(config.primary_color),
                size: Pixels(p_size),
                font: font::mono(),
                align_x: TextAlign::from(Horizontal::Center),
                align_y: Vertical::Center,
                ..canvas::Text::default()
            });
            frame.fill_text(canvas::Text {
                content: secondary.clone(),
                position: Point::new(center.x, center.y + p_size * 0.52),
                color: rgba8_to_color(config.secondary_color),
                size: Pixels(s_size),
                font: font::mono(),
                align_x: TextAlign::from(Horizontal::Center),
                align_y: Vertical::Center,
                ..canvas::Text::default()
            });
        }
        (Some(primary), None) => {
            let p_size = (radius * 0.48).clamp(10.5, 15.0);
            frame.fill_text(canvas::Text {
                content: primary.clone(),
                position: center,
                color: rgba8_to_color(config.primary_color),
                size: Pixels(p_size),
                font: font::mono(),
                align_x: TextAlign::from(Horizontal::Center),
                align_y: Vertical::Center,
                ..canvas::Text::default()
            });
        }
        _ => {}
    }
}

// ============================================================================
// 4. Compact Per-Core Bar Grid (24-Core P/E Friendly, Batched Geometry)
// ============================================================================

/// Stack-allocated normalized `[0.0, 1.0]` per-core load ratios (up to 64 logical cores).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PerCoreValues {
    ratios: [f32; PER_CORE_MAX_BARS],
    len: usize,
}

impl Default for PerCoreValues {
    fn default() -> Self {
        Self::empty()
    }
}

impl PerCoreValues {
    /// Creates an empty per-core bar set.
    pub(crate) const fn empty() -> Self {
        Self {
            ratios: [0.0; PER_CORE_MAX_BARS],
            len: 0,
        }
    }

    /// Builds normalized `[0.0, 1.0]` ratios from core utilization percentages (`0.0..=100.0`).
    ///
    /// Zero heap allocation for `<= 64` logical cores; high-core-count workstations (`> 64`
    /// cores such as 96–192c Threadripper/EPYC/Thelio Astra) are evenly bucket-averaged into
    /// [`PER_CORE_MAX_BARS`] bars so higher cores are never silently dropped.
    pub(crate) fn from_percentages(iter: impl IntoIterator<Item = f32>) -> Self {
        let mut out = Self::empty();
        let mut iter = iter.into_iter();
        for pct in iter.by_ref().take(PER_CORE_MAX_BARS) {
            let r = if pct.is_finite() {
                (pct / 100.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            out.ratios[out.len] = r;
            out.len += 1;
        }
        let Some(overflow_first) = iter.next() else {
            return out;
        };

        let mut all = Vec::with_capacity(PER_CORE_MAX_BARS * 2);
        all.extend_from_slice(&out.ratios[..out.len]);
        let push_norm = |buf: &mut Vec<f32>, pct: f32| {
            let r = if pct.is_finite() {
                (pct / 100.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            buf.push(r);
        };
        push_norm(&mut all, overflow_first);
        for pct in iter {
            push_norm(&mut all, pct);
        }

        let n = all.len();
        for (bin, slot) in out.ratios.iter_mut().enumerate() {
            let start = bin * n / PER_CORE_MAX_BARS;
            let end = ((bin + 1) * n / PER_CORE_MAX_BARS).max(start + 1).min(n);
            let mut sum = 0.0_f64;
            for &v in &all[start..end] {
                sum += f64::from(v);
            }
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            {
                *slot = (sum / (end - start) as f64).clamp(0.0, 1.0) as f32;
            }
        }
        out.len = PER_CORE_MAX_BARS;
        out
    }

    /// Builds from already-normalized `[0.0, 1.0]` ratios.
    #[allow(dead_code)]
    pub(crate) fn from_ratios(values: &[f32]) -> Self {
        let mut out = Self::empty();
        for &val in values.iter().take(PER_CORE_MAX_BARS) {
            let r = if val.is_finite() {
                val.clamp(0.0, 1.0)
            } else {
                0.0
            };
            out.ratios[out.len] = r;
            out.len += 1;
        }
        out
    }

    /// Returns the number of core bars (`<= PER_CORE_MAX_BARS`).
    #[allow(dead_code)]
    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if no core values are present.
    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns stored normalized ratios.
    pub(crate) fn as_slice(&self) -> &[f32] {
        &self.ratios[..self.len]
    }
}

/// Visual configuration for [`per_core_bar_grid`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PerCoreBarGridConfig {
    /// Bar fill color below `warn_ratio`.
    pub(crate) normal_color: Rgba8,
    /// Bar fill color at or above `warn_ratio` and below `critical_ratio`.
    pub(crate) warn_color: Rgba8,
    /// Bar fill color at or above `critical_ratio`.
    pub(crate) critical_color: Rgba8,
    /// Translucent background track color for each core slot.
    pub(crate) track_color: Rgba8,
    /// Warning load ratio threshold in `[0.0, 1.0]` (default `0.75`).
    pub(crate) warn_ratio: f32,
    /// Critical load ratio threshold in `[0.0, 1.0]` (default `0.90`).
    pub(crate) critical_ratio: f32,
}

impl PerCoreBarGridConfig {
    /// Builds a default per-core grid palette from resolved CPU module colors.
    pub(crate) const fn from_module_colors(colors: ResolvedModuleColors) -> Self {
        Self {
            normal_color: colors.graph_stroke,
            warn_color: colors.warn,
            critical_color: colors.critical,
            track_color: colors.secondary_text,
            warn_ratio: 0.75,
            critical_ratio: 0.90,
        }
    }
}

/// Computes balanced `(rows, cols)` dimensions for `core_count` logical CPUs.
///
/// Specifically keeps 24-core hybrid P/E CPUs in a crisp `2 × 12` grid so every core bar
/// stays wide and legible inside a half-width Bento card (~184 px inner width).
pub(crate) const fn compute_core_grid_layout(core_count: usize) -> (usize, usize) {
    let clamped = if core_count > PER_CORE_MAX_BARS {
        PER_CORE_MAX_BARS
    } else {
        core_count
    };
    match clamped {
        0 => (0, 0),
        1..=8 => (1, clamped),
        9..=28 => (2, clamped.div_ceil(2)),
        29..=48 => (3, clamped.div_ceil(3)),
        _ => (4, clamped.div_ceil(4)),
    }
}

/// Renders a cached `tiny-skia` compact per-core vertical bar grid.
pub(crate) fn per_core_bar_grid<'a, Message: 'a>(
    values: &PerCoreValues,
    config: PerCoreBarGridConfig,
    cache: &'a canvas::Cache,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    canvas::Canvas::new(ChartProgram {
        kind: ChartKind::PerCoreBarGrid(Box::new((*values, config))),
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(16.0)))
    .into()
}

/// Batches all background tracks into ONE `Path` and foreground bars into at most 3 color-bucketed
/// `Path`s (typically 2 `frame.fill` calls total for 24 cores instead of 48 individual path fills).
fn draw_per_core_bar_grid(
    frame: &mut canvas::Frame,
    size: Size,
    ratios: &[f32],
    config: PerCoreBarGridConfig,
) {
    if ratios.is_empty() || size.width < 4.0 || size.height < 4.0 {
        return;
    }

    let (rows, cols) = compute_core_grid_layout(ratios.len());
    if rows == 0 || cols == 0 {
        return;
    }

    #[allow(clippy::cast_precision_loss)]
    let (rows_f, cols_f) = (rows as f32, cols as f32);
    let gap_x = if cols > 12 { 2.0_f32 } else { 2.5_f32 };
    let gap_y = if rows > 2 { 2.5_f32 } else { 3.5_f32 };

    let cell_w = ((size.width - (cols_f - 1.0) * gap_x) / cols_f).max(1.5);
    let cell_h = ((size.height - (rows_f - 1.0) * gap_y) / rows_f).max(4.0);
    let radius = (cell_w * 0.25).clamp(1.0, 2.5);
    let border_radius = radius.into();

    let track_rgba = rgba8_to_color(config.track_color);
    let track_color = Color {
        a: (track_rgba.a * 0.20).clamp(0.10, 0.30),
        ..track_rgba
    };

    let mut track_builder = path::Builder::new();
    let mut normal_builder: Option<path::Builder> = None;
    let mut warn_builder: Option<path::Builder> = None;
    let mut crit_builder: Option<path::Builder> = None;

    for (idx, &ratio) in ratios.iter().enumerate() {
        let row = idx / cols;
        let col = idx % cols;
        #[allow(clippy::cast_precision_loss)]
        let x = col as f32 * (cell_w + gap_x);
        #[allow(clippy::cast_precision_loss)]
        let y_top = row as f32 * (cell_h + gap_y);

        track_builder.rounded_rectangle(
            Point::new(x, y_top),
            Size::new(cell_w, cell_h),
            border_radius,
        );

        let clamped = ratio.clamp(0.0, 1.0);
        let fill_h = (clamped * cell_h).max(if clamped > 0.005 { 1.6 } else { 0.0 });
        if fill_h > 0.5 {
            let fill_y = y_top + (cell_h - fill_h);
            let target = if clamped >= config.critical_ratio {
                crit_builder.get_or_insert_with(path::Builder::new)
            } else if clamped >= config.warn_ratio {
                warn_builder.get_or_insert_with(path::Builder::new)
            } else {
                normal_builder.get_or_insert_with(path::Builder::new)
            };
            target.rounded_rectangle(
                Point::new(x, fill_y),
                Size::new(cell_w, fill_h),
                border_radius,
            );
        }
    }

    frame.fill(&track_builder.build(), track_color);
    if let Some(b) = normal_builder {
        frame.fill(&b.build(), rgba8_to_color(config.normal_color));
    }
    if let Some(b) = warn_builder {
        frame.fill(&b.build(), rgba8_to_color(config.warn_color));
    }
    if let Some(b) = crit_builder {
        frame.fill(&b.build(), rgba8_to_color(config.critical_color));
    }
}

// ============================================================================
// 5. Thin Progress Bar
// ============================================================================

/// Visual configuration for [`thin_progress_bar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ThinProgressBarConfig {
    /// Primary filled ratio in `[0.0, 1.0]`.
    pub(crate) ratio: f32,
    /// Primary filled bar color.
    pub(crate) fill: Rgba8,
    /// Track background color.
    pub(crate) track: Rgba8,
    /// Optional stacked secondary ratio appended after `ratio` (clamped so sum `<= 1.0`).
    pub(crate) secondary_ratio: Option<f32>,
    /// Fill color for `secondary_ratio`.
    pub(crate) secondary_fill: Option<Rgba8>,
}

impl ThinProgressBarConfig {
    /// Convenience constructor for a single-segment progress bar.
    pub(crate) const fn simple(ratio: f32, fill: Rgba8, track: Rgba8) -> Self {
        Self {
            ratio,
            fill,
            track,
            secondary_ratio: None,
            secondary_fill: None,
        }
    }
}

/// Renders a cached `tiny-skia` thin rounded progress bar.
pub(crate) fn thin_progress_bar<'a, Message: 'a>(
    config: ThinProgressBarConfig,
    cache: &'a canvas::Cache,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    canvas::Canvas::new(ChartProgram {
        kind: ChartKind::ThinProgressBar(config),
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(3.0)))
    .into()
}

fn draw_thin_progress_bar(frame: &mut canvas::Frame, size: Size, config: ThinProgressBarConfig) {
    if size.width < 2.0 || size.height < 2.0 {
        return;
    }

    let radius = (size.height * 0.5).min(4.0);
    let track_rgba = rgba8_to_color(config.track);
    let track_color = Color {
        a: (track_rgba.a * 0.24).clamp(0.12, 0.36),
        ..track_rgba
    };

    let track_path = Path::rounded_rectangle(Point::ORIGIN, size, radius.into());
    frame.fill(&track_path, track_color);

    let r1 = if config.ratio.is_finite() {
        config.ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let w1 = if r1 > 0.002 {
        (size.width * r1)
            .max(size.height.min(size.width))
            .min(size.width)
    } else {
        0.0
    };

    // Draw optional stacked secondary segment first (behind primary rounded cap for clean seam).
    if let (Some(sec_raw), Some(sec_color)) = (config.secondary_ratio, config.secondary_fill) {
        let r2 = if sec_raw.is_finite() {
            sec_raw.clamp(0.0, (1.0 - r1).max(0.0))
        } else {
            0.0
        };
        if r2 > 0.002 {
            let combined_w = (size.width * (r1 + r2).clamp(0.0, 1.0)).min(size.width);
            if combined_w > w1 + 0.5 {
                let sec_path = Path::rounded_rectangle(
                    Point::ORIGIN,
                    Size::new(combined_w, size.height),
                    radius.into(),
                );
                frame.fill(&sec_path, rgba8_to_color(sec_color));
            }
        }
    }

    if w1 > 0.5 {
        let fg_path =
            Path::rounded_rectangle(Point::ORIGIN, Size::new(w1, size.height), radius.into());
        frame.fill(&fg_path, rgba8_to_color(config.fill));
    }
}

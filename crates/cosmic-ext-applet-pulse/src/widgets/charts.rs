// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Reusable `tiny-skia` (`iced::widget::canvas`) chart primitives and selective cache
//! invalidation for Pulse's Overview Bento dashboard and detail tabs.
//!
//! Primitives provided:
//! - [`area_sparkline`] — stroke + vertical-fade translucent area fill (optional dual series)
//! - [`semicircle_gauge`] — 180° arc track + filled sweep + centered value & unit label
//! - [`segmented_donut`] — multi-segment donut ring (`Active` / `Cache` / `Free`) with center text
//! - [`per_core_bar_grid`] — responsive multi-row per-core utilization bars (handles 24-core P/E)
//! - [`thin_progress_bar`] — rounded pill progress bar (optional stacked secondary segment)
//!
//! Every primitive borrows an `&canvas::Cache` owned by [`OverviewChartCaches`], which clears
//! ONLY the individual caches whose quantized telemetry series mutated on a tick.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::canvas::{self, Fill, Gradient, LineCap, LineJoin, Path, Stroke, path};
use cosmic::iced::widget::text::Alignment as TextAlign;
use cosmic::iced::{Color, Length, Pixels, Point, Radians, Rectangle, Size, mouse};
use cosmic::{Element, Renderer, Theme, font};
use pulse_config::{ResolvedModuleColors, Rgba8};
use pulse_telemetry::{GpuPowerState, HistoryPoint, SystemSnapshot};

use crate::visuals::rgba8_to_color;

/// Maximum samples retained in a stack-allocated [`SparklineSeries`] (matches 60s history ring).
pub(crate) const SPARKLINE_MAX_SAMPLES: usize = 60;

/// Maximum logical cores rendered in a stack-allocated [`PerCoreValues`] grid.
pub(crate) const PER_CORE_MAX_BARS: usize = 64;

/// Maximum distinct colored arcs in a [`DonutRingConfig`].
pub(crate) const DONUT_MAX_SEGMENTS: usize = 4;

/// Maximum fan gauges with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_FAN_GAUGES: usize = 6;

/// Maximum thermal progress bars with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_THERMAL_BARS: usize = 3;

/// Maximum mount capacity bars with dedicated caches in [`OverviewChartCaches`].
pub(crate) const MAX_OVERVIEW_MOUNT_BARS: usize = 6;

/// Maximum per-disk sparklines with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_STORAGE_SPARKLINES: usize = 8;

/// Maximum mount capacity bars with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_STORAGE_MOUNT_BARS: usize = 12;

/// Maximum per-NIC sparklines with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_NET_SPARKLINES: usize = 8;

/// Maximum fan gauges with dedicated caches in [`TabChartCaches`].
pub(crate) const MAX_TAB_SENSOR_FAN_GAUGES: usize = 8;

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

/// Visual configuration for [`area_sparkline`], driven by `pulse-config`'s [`ColorResolver`].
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
    canvas::Canvas::new(AreaSparklineProgram {
        series: *series,
        config: *config,
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(12.0)))
    .into()
}

#[derive(Debug)]
struct AreaSparklineProgram<'a> {
    series: SparklineSeries,
    config: AreaSparklineConfig,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for AreaSparklineProgram<'_> {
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
            draw_area_sparkline(frame, frame.size(), &self.series, &self.config);
        });
        vec![geometry]
    }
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

    let count = samples.len();
    let stroke_color = rgba8_to_color(stroke_rgba);
    let point_at = |i: usize, val: f32| -> Point {
        #[allow(clippy::cast_precision_loss)]
        let x = if count <= 1 {
            pad_x + inner_w
        } else {
            pad_x + (i as f32 / (count - 1) as f32) * inner_w
        };
        let y = bottom_y - val.clamp(0.0, 1.0) * inner_h;
        Point::new(x, y)
    };

    if count == 1 {
        let p = point_at(0, samples[0]);
        frame.fill(&Path::circle(p, 2.0), stroke_color);
        return;
    }

    let safe_alpha = if fill_alpha.is_finite() {
        fill_alpha.clamp(0.0, 1.0)
    } else {
        0.0
    };

    if safe_alpha > 0.01 {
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
        builder.move_to(point_at(0, samples[0]));
        for (i, &val) in samples.iter().enumerate().skip(1) {
            builder.line_to(point_at(i, val));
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
        let last_pt = point_at(count - 1, samples[count - 1]);
        frame.fill(&Path::circle(last_pt, stroke_width * 1.35), stroke_color);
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

/// Renders a cached `tiny-skia` 180° semicircle RPM/load gauge widget.
pub(crate) fn semicircle_gauge<'a, Message: 'a>(
    config: SemicircleGaugeConfig,
    cache: &'a canvas::Cache,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    canvas::Canvas::new(SemicircleGaugeProgram { config, cache })
        .width(width)
        .height(Length::Fixed(height.max(32.0)))
        .into()
}

#[derive(Debug)]
struct SemicircleGaugeProgram<'a> {
    config: SemicircleGaugeConfig,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for SemicircleGaugeProgram<'_> {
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
            draw_semicircle_gauge(frame, frame.size(), &self.config);
        });
        vec![geometry]
    }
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
    canvas::Canvas::new(SegmentedDonutProgram { config, cache })
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .into()
}

#[derive(Debug)]
struct SegmentedDonutProgram<'a> {
    config: DonutRingConfig,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for SegmentedDonutProgram<'_> {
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
            draw_segmented_donut(frame, frame.size(), &self.config);
        });
        vec![geometry]
    }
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
                .with_line_cap(if visible_count <= 1 {
                    LineCap::Round
                } else {
                    LineCap::Butt
                }),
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
// 4. Compact Per-Core Bar Grid (24-Core P/E Friendly)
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
    pub(crate) fn from_percentages(iter: impl IntoIterator<Item = f32>) -> Self {
        let mut out = Self::empty();
        for pct in iter.into_iter().take(PER_CORE_MAX_BARS) {
            let r = if pct.is_finite() {
                (pct / 100.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
            out.ratios[out.len] = r;
            out.len += 1;
        }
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
    canvas::Canvas::new(PerCoreBarGridProgram {
        values: *values,
        config,
        cache,
    })
    .width(width)
    .height(Length::Fixed(height.max(16.0)))
    .into()
}

#[derive(Debug)]
struct PerCoreBarGridProgram<'a> {
    values: PerCoreValues,
    config: PerCoreBarGridConfig,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for PerCoreBarGridProgram<'_> {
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
            draw_per_core_bar_grid(frame, frame.size(), self.values.as_slice(), self.config);
        });
        vec![geometry]
    }
}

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

    let track_rgba = rgba8_to_color(config.track_color);
    let track_color = Color {
        a: (track_rgba.a * 0.20).clamp(0.10, 0.30),
        ..track_rgba
    };
    let normal_color = rgba8_to_color(config.normal_color);
    let warn_color = rgba8_to_color(config.warn_color);
    let crit_color = rgba8_to_color(config.critical_color);

    for (idx, &ratio) in ratios.iter().enumerate() {
        let row = idx / cols;
        let col = idx % cols;
        #[allow(clippy::cast_precision_loss)]
        let x = col as f32 * (cell_w + gap_x);
        #[allow(clippy::cast_precision_loss)]
        let y_top = row as f32 * (cell_h + gap_y);

        let bg = Path::rounded_rectangle(
            Point::new(x, y_top),
            Size::new(cell_w, cell_h),
            radius.into(),
        );
        frame.fill(&bg, track_color);

        let clamped = ratio.clamp(0.0, 1.0);
        let fill_h = (clamped * cell_h).max(if clamped > 0.005 { 1.6 } else { 0.0 });
        if fill_h > 0.5 {
            let fill_color = if clamped >= config.critical_ratio {
                crit_color
            } else if clamped >= config.warn_ratio {
                warn_color
            } else {
                normal_color
            };
            let fill_y = y_top + (cell_h - fill_h);
            let fg = Path::rounded_rectangle(
                Point::new(x, fill_y),
                Size::new(cell_w, fill_h),
                radius.into(),
            );
            frame.fill(&fg, fill_color);
        }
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
    canvas::Canvas::new(ThinProgressBarProgram { config, cache })
        .width(width)
        .height(Length::Fixed(height.max(3.0)))
        .into()
}

#[derive(Debug)]
struct ThinProgressBarProgram<'a> {
    config: ThinProgressBarConfig,
    cache: &'a canvas::Cache,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for ThinProgressBarProgram<'_> {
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
            draw_thin_progress_bar(frame, frame.size(), self.config);
        });
        vec![geometry]
    }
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

// ============================================================================
// 6. OverviewChartCaches & Selective Invalidation
// ============================================================================

/// Summary of which Overview Bento card caches were invalidated on a telemetry tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct OverviewInvalidation {
    pub(crate) cpu_sparkline: bool,
    pub(crate) cpu_core_grid: bool,
    pub(crate) gpu_sparkline: bool,
    pub(crate) gpu_vram_bar: bool,
    pub(crate) fan_gauges: [bool; MAX_OVERVIEW_FAN_GAUGES],
    pub(crate) thermal_bars: [bool; MAX_OVERVIEW_THERMAL_BARS],
    pub(crate) memory_donut: bool,
    pub(crate) memory_swap_bar: bool,
    pub(crate) storage_io_sparkline: bool,
    pub(crate) storage_mount_bars: [bool; MAX_OVERVIEW_MOUNT_BARS],
}

impl OverviewInvalidation {
    /// Returns `true` if any chart cache was cleared.
    #[allow(dead_code)]
    pub(crate) fn any(self) -> bool {
        self.cpu_sparkline
            || self.cpu_core_grid
            || self.gpu_sparkline
            || self.gpu_vram_bar
            || self.fan_gauges.iter().any(|&b| b)
            || self.thermal_bars.iter().any(|&b| b)
            || self.memory_donut
            || self.memory_swap_bar
            || self.storage_io_sparkline
            || self.storage_mount_bars.iter().any(|&b| b)
    }

    const fn all() -> Self {
        Self {
            cpu_sparkline: true,
            cpu_core_grid: true,
            gpu_sparkline: true,
            gpu_vram_bar: true,
            fan_gauges: [true; MAX_OVERVIEW_FAN_GAUGES],
            thermal_bars: [true; MAX_OVERVIEW_THERMAL_BARS],
            memory_donut: true,
            memory_swap_bar: true,
            storage_io_sparkline: true,
            storage_mount_bars: [true; MAX_OVERVIEW_MOUNT_BARS],
        }
    }
}

/// Quantized fan tachometer fingerprint `(id_hash, rpm, max_rpm, pwm_tenths)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FanFingerprint {
    id_hash: u64,
    rpm: u32,
    max_rpm: Option<u32>,
    pwm_tenths: Option<u16>,
}

/// Quantized per-card telemetry fingerprint used to skip `Cache::clear()` on unchanged series.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OverviewSeriesFingerprint {
    generation: u64,
    cpu_spark_hash: u64,
    cpu_cores_hash: u64,
    gpu_spark_hash: u64,
    gpu_vram_hash: u64,
    fan_keys: [Option<FanFingerprint>; MAX_OVERVIEW_FAN_GAUGES],
    /// FNV-1a hash of overflow fans at raw index >= `MAX_OVERVIEW_FAN_GAUGES` so
    /// 7+ fan hosts with hidden earlier fans never serve stale gauge caches.
    fan_overflow_hash: u64,
    thermal_keys: [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS],
    memory_donut_hash: u64,
    memory_swap_hash: u64,
    storage_io_hash: u64,
    storage_mount_keys: [Option<(u64, u16, bool)>; MAX_OVERVIEW_MOUNT_BARS],
    /// FNV-1a hash of overflow mounts at raw index >= `MAX_OVERVIEW_MOUNT_BARS` so
    /// prioritized mounts sorted from higher indices never serve stale capacity bars.
    storage_mount_overflow_hash: u64,
}

impl OverviewSeriesFingerprint {
    fn from_telemetry(
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        generation: u64,
    ) -> Self {
        let (gpu_spark_hash, gpu_vram_hash) = fingerprint_gpu(snap, history_60s);

        let mut fan_keys = [None; MAX_OVERVIEW_FAN_GAUGES];
        for (slot, fan) in fan_keys.iter_mut().zip(snap.hwmon.fans.iter()) {
            *slot = Some(fingerprint_fan(fan));
        }
        let fan_overflow_hash = fingerprint_fan_overflow(&snap.hwmon.fans);

        let mut storage_mount_keys = [None; MAX_OVERVIEW_MOUNT_BARS];
        for (slot, mount) in storage_mount_keys
            .iter_mut()
            .zip(snap.storage.mounts.iter())
        {
            *slot = Some(fingerprint_mount(mount));
        }
        let storage_mount_overflow_hash = fingerprint_mount_overflow(&snap.storage.mounts);

        Self {
            generation,
            cpu_spark_hash: fingerprint_cpu_spark(snap, history_60s),
            cpu_cores_hash: fingerprint_cpu_cores(snap),
            gpu_spark_hash,
            gpu_vram_hash,
            fan_keys,
            fan_overflow_hash,
            thermal_keys: fingerprint_thermals(snap),
            memory_donut_hash: fingerprint_memory_donut(snap),
            memory_swap_hash: fingerprint_memory_swap(snap),
            storage_io_hash: fingerprint_storage_io(snap, history_60s),
            storage_mount_keys,
            storage_mount_overflow_hash,
        }
    }
}

fn fingerprint_fan(fan: &pulse_telemetry::FanReading) -> FanFingerprint {
    let mut id_hash = FNV_OFFSET;
    fnv_str(&mut id_hash, &fan.id.chip_name);
    fnv_str(&mut id_hash, &fan.id.device_id);
    fnv_u64(&mut id_hash, u64::from(fan.id.channel));
    FanFingerprint {
        id_hash,
        rpm: fan.rpm,
        max_rpm: fan.max_rpm,
        pwm_tenths: fan.pwm_percent.map(quantize_tenths_u16),
    }
}

fn fingerprint_fan_overflow(fans: &[pulse_telemetry::FanReading]) -> u64 {
    let mut hash = FNV_OFFSET;
    let overflow = fans.get(MAX_OVERVIEW_FAN_GAUGES..).unwrap_or(&[]);
    fnv_u64(&mut hash, overflow.len() as u64);
    for fan in overflow {
        let fp = fingerprint_fan(fan);
        fnv_u64(&mut hash, fp.id_hash);
        fnv_u64(&mut hash, u64::from(fp.rpm));
        fnv_u64(&mut hash, u64::from(fp.max_rpm.unwrap_or(u32::MAX)));
        fnv_u64(&mut hash, u64::from(fp.pwm_tenths.unwrap_or(u16::MAX)));
    }
    hash
}

fn fingerprint_mount(mount: &pulse_telemetry::MountSnapshot) -> (u64, u16, bool) {
    let mut mp_hash = FNV_OFFSET;
    fnv_str(&mut mp_hash, &mount.mount_point);
    (
        mp_hash,
        quantize_tenths_u16(mount.usage_percent),
        mount.read_only,
    )
}

fn fingerprint_mount_overflow(mounts: &[pulse_telemetry::MountSnapshot]) -> u64 {
    let mut hash = FNV_OFFSET;
    let overflow = mounts.get(MAX_OVERVIEW_MOUNT_BARS..).unwrap_or(&[]);
    fnv_u64(&mut hash, overflow.len() as u64);
    for mount in overflow {
        let (mp_hash, usage_tenths, ro) = fingerprint_mount(mount);
        fnv_u64(&mut hash, mp_hash);
        fnv_u64(&mut hash, u64::from(usage_tenths));
        fnv_u64(&mut hash, u64::from(ro));
    }
    hash
}

fn fingerprint_cpu_spark(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(&mut hash, u64::from(quantize_tenths_opt(pt.cpu_percent)));
    }
    fnv_u64(
        &mut hash,
        u64::from(quantize_tenths_opt(snap.cpu.usage_percent)),
    );
    let effective_temp = snap.cpu.coretemp.package_celsius.or_else(|| {
        snap.cpu
            .coretemp
            .core_temps
            .iter()
            .filter(|t| t.celsius.is_finite())
            .map(|t| t.celsius)
            .reduce(f32::max)
    });
    fnv_u64(&mut hash, u64::from(quantize_tenths_opt(effective_temp)));
    hash
}

fn fingerprint_cpu_cores(snap: &SystemSnapshot) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, snap.cpu.cores.len() as u64);
    for core in &snap.cpu.cores {
        fnv_u64(&mut hash, u64::from(core.core_id));
        fnv_u64(&mut hash, u64::from(core.online));
        fnv_u64(&mut hash, u64::from(quantize_half_opt(core.usage_percent)));
    }
    hash
}

fn fingerprint_gpu(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> (u64, u64) {
    let mut spark_hash = FNV_OFFSET;
    let mut vram_hash = FNV_OFFSET;

    fnv_u64(&mut spark_hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_tenths_opt(pt.gpu_percent)),
        );
    }

    // Hash all NVIDIA dGPUs (supports multi-GPU & D3cold promotion transitions cleanly).
    fnv_u64(&mut spark_hash, snap.nvidia_gpus.len() as u64);
    fnv_u64(&mut vram_hash, snap.nvidia_gpus.len() as u64);
    for nv in &snap.nvidia_gpus {
        let state_code = gpu_power_state_code(nv.power_state);
        fnv_u64(&mut spark_hash, u64::from(state_code));
        fnv_u64(
            &mut spark_hash,
            u64::from(nv.gpu_util_percent.unwrap_or(u32::MAX)),
        );
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_tenths_opt(nv.temperature_celsius)),
        );

        fnv_u64(&mut vram_hash, u64::from(state_code));
        fnv_u64(
            &mut vram_hash,
            nv.vram_used_bytes.unwrap_or(0) / (1024 * 1024),
        );
        fnv_u64(
            &mut vram_hash,
            nv.vram_total_bytes.unwrap_or(0) / (1024 * 1024),
        );
    }

    // Hash all Intel/AMD DRM GPUs (including hybrid companion iGPU busy/temp & AMD GTT).
    fnv_u64(&mut spark_hash, snap.drm_gpus.len() as u64);
    fnv_u64(&mut vram_hash, snap.drm_gpus.len() as u64);
    for drm in &snap.drm_gpus {
        let state_code = gpu_power_state_code(drm.power_state);
        fnv_u64(&mut spark_hash, u64::from(state_code));
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_tenths_opt(drm.gpu_busy_percent)),
        );
        fnv_u64(
            &mut spark_hash,
            u64::from(quantize_tenths_opt(drm.temperature_celsius)),
        );

        fnv_u64(&mut vram_hash, u64::from(state_code));
        fnv_u64(
            &mut vram_hash,
            drm.vram_used_bytes.unwrap_or(0) / (1024 * 1024),
        );
        fnv_u64(
            &mut vram_hash,
            drm.vram_total_bytes.unwrap_or(0) / (1024 * 1024),
        );
        fnv_u64(
            &mut vram_hash,
            drm.gtt_used_bytes.unwrap_or(0) / (1024 * 1024),
        );
        fnv_u64(
            &mut vram_hash,
            drm.gtt_total_bytes.unwrap_or(0) / (1024 * 1024),
        );
    }

    (spark_hash, vram_hash)
}

fn fingerprint_memory_donut(snap: &SystemSnapshot) -> u64 {
    let mem = &snap.memory;
    let mut hash = FNV_OFFSET;
    // Quantize KiB fields to 4 MiB buckets alongside 0.1% usage so Active/Cache/Free arcs
    // (including shmem & slab_reclaimable) and the centered `%` text never lag behind.
    fnv_u64(&mut hash, mem.total_kib / 4_096);
    fnv_u64(&mut hash, mem.used_kib / 4_096);
    fnv_u64(&mut hash, mem.free_kib / 4_096);
    fnv_u64(&mut hash, mem.cached_kib / 4_096);
    fnv_u64(&mut hash, mem.buffers_kib / 4_096);
    fnv_u64(&mut hash, mem.shmem_kib / 4_096);
    fnv_u64(&mut hash, mem.slab_reclaimable_kib / 4_096);
    fnv_u64(&mut hash, u64::from(quantize_tenths_u16(mem.usage_percent)));
    hash
}

fn fingerprint_memory_swap(snap: &SystemSnapshot) -> u64 {
    let mem = &snap.memory;
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, mem.swap_used_kib / 4_096);
    fnv_u64(&mut hash, mem.swap_total_kib / 4_096);
    fnv_u64(&mut hash, mem.swap_devices.len() as u64);
    for dev in &mem.swap_devices {
        let kind_code: u64 = match dev.kind {
            pulse_telemetry::SwapDeviceKind::Partition => 1,
            pulse_telemetry::SwapDeviceKind::File => 2,
            pulse_telemetry::SwapDeviceKind::Zram => 3,
            pulse_telemetry::SwapDeviceKind::Other => 4,
        };
        fnv_u64(&mut hash, kind_code);
        fnv_u64(&mut hash, dev.used_kib / 4_096);
        fnv_u64(&mut hash, dev.size_kib / 4_096);
    }
    fnv_u64(&mut hash, mem.zram_devices.len() as u64);
    for zram in &mem.zram_devices {
        fnv_u64(&mut hash, zram.disksize_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.orig_data_size_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.compr_data_size_bytes / (1024 * 1024));
        fnv_u64(&mut hash, zram.mem_used_total_bytes / (1024 * 1024));
    }
    hash
}

fn fingerprint_thermals(snap: &SystemSnapshot) -> [Option<(u64, i32)>; MAX_OVERVIEW_THERMAL_BARS] {
    let mut temps: Vec<(u64, i32)> = snap
        .hwmon
        .all_temperatures()
        .filter(|(_, s)| s.value.is_finite())
        .map(|(chip, s)| {
            let mut id_hash = FNV_OFFSET;
            fnv_str(&mut id_hash, &chip.chip_name);
            fnv_str(&mut id_hash, &s.id.device_id);
            fnv_u64(&mut id_hash, u64::from(s.id.channel));
            (id_hash, quantize_tenths_i32(s.value))
        })
        .collect();
    temps.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut thermal_keys = [None; MAX_OVERVIEW_THERMAL_BARS];
    for (slot, entry) in thermal_keys.iter_mut().zip(temps) {
        *slot = Some(entry);
    }
    thermal_keys
}

fn fingerprint_storage_io(snap: &SystemSnapshot, history_60s: &[HistoryPoint]) -> u64 {
    let mut hash = FNV_OFFSET;
    fnv_u64(&mut hash, history_60s.len() as u64);
    for pt in history_60s {
        fnv_u64(&mut hash, quantize_rate_kib(pt.disk_read_bytes_per_sec));
        fnv_u64(&mut hash, quantize_rate_kib(pt.disk_write_bytes_per_sec));
    }
    // Include SMART health/warning & drive temperature state because storage_card may tint the
    // sparkline stroke when SMART alerts or drive thermal thresholds trip.
    fnv_u64(&mut hash, snap.storage.smart.len() as u64);
    for s in &snap.storage.smart {
        let healthy_code: u64 = match s.healthy {
            Some(true) => 1,
            Some(false) => 2,
            None => 0,
        };
        fnv_u64(&mut hash, healthy_code);
        fnv_u64(&mut hash, u64::from(s.percentage_used.unwrap_or(0)));
        fnv_u64(&mut hash, s.critical_warnings.len() as u64);
        fnv_u64(
            &mut hash,
            u64::from(quantize_tenths_opt(s.temperature_celsius)),
        );
    }
    hash
}

/// Per-card `iced::widget::canvas::Cache` bundle owned by [`crate::applet::PulseApplet`].
///
/// Selective invalidation via [`Self::invalidate_for_update`] clears ONLY the individual
/// caches whose underlying telemetry series mutated on a tick; [`Self::clear_all`] drops all
/// cached geometry on popup close or config/theme changes.
#[derive(Debug)]
pub(crate) struct OverviewChartCaches {
    /// CPU card 60s utilization area sparkline cache.
    pub(crate) cpu_sparkline: canvas::Cache,
    /// CPU card compact per-core bar grid cache.
    pub(crate) cpu_core_grid: canvas::Cache,
    /// GPU card 60s utilization area sparkline cache.
    pub(crate) gpu_sparkline: canvas::Cache,
    /// GPU card VRAM usage progress bar cache.
    pub(crate) gpu_vram_bar: canvas::Cache,
    /// Fans & Thermals card semicircle RPM gauge caches (slots 0..6).
    pub(crate) fan_gauges: [canvas::Cache; MAX_OVERVIEW_FAN_GAUGES],
    /// Fans & Thermals card thermal progress bar caches (slots 0..3).
    pub(crate) thermal_bars: [canvas::Cache; MAX_OVERVIEW_THERMAL_BARS],
    /// Memory card Active/Cache/Free segmented donut cache.
    pub(crate) memory_donut: canvas::Cache,
    /// Memory card swap/ZRAM thin progress bar cache.
    pub(crate) memory_swap_bar: canvas::Cache,
    /// Storage card 60s read/write I/O area sparkline cache.
    pub(crate) storage_io_sparkline: canvas::Cache,
    /// Storage card mounted filesystem capacity thin progress bar caches (slots 0..6).
    pub(crate) storage_mount_bars: [canvas::Cache; MAX_OVERVIEW_MOUNT_BARS],
    last_fingerprint: Option<OverviewSeriesFingerprint>,
}

impl Default for OverviewChartCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl OverviewChartCaches {
    /// Creates a fresh empty set of Overview chart caches.
    pub(crate) fn new() -> Self {
        Self {
            cpu_sparkline: canvas::Cache::new(),
            cpu_core_grid: canvas::Cache::new(),
            gpu_sparkline: canvas::Cache::new(),
            gpu_vram_bar: canvas::Cache::new(),
            fan_gauges: std::array::from_fn(|_| canvas::Cache::new()),
            thermal_bars: std::array::from_fn(|_| canvas::Cache::new()),
            memory_donut: canvas::Cache::new(),
            memory_swap_bar: canvas::Cache::new(),
            storage_io_sparkline: canvas::Cache::new(),
            storage_mount_bars: std::array::from_fn(|_| canvas::Cache::new()),
            last_fingerprint: None,
        }
    }

    /// Clears every chart cache and resets fingerprint state (call on popup close or theme/config reload).
    pub(crate) fn clear_all(&mut self) {
        self.cpu_sparkline.clear();
        self.cpu_core_grid.clear();
        self.gpu_sparkline.clear();
        self.gpu_vram_bar.clear();
        for c in &self.fan_gauges {
            c.clear();
        }
        for c in &self.thermal_bars {
            c.clear();
        }
        self.memory_donut.clear();
        self.memory_swap_bar.clear();
        self.storage_io_sparkline.clear();
        for c in &self.storage_mount_bars {
            c.clear();
        }
        self.last_fingerprint = None;
    }

    /// Compares `(snap, history_60s, generation)` against the last rendered fingerprint and
    /// clears ONLY the individual caches whose series actually changed.
    pub(crate) fn invalidate_for_update(
        &mut self,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        generation: u64,
    ) -> OverviewInvalidation {
        let next = OverviewSeriesFingerprint::from_telemetry(snap, history_60s, generation);
        let Some(prev) = self.last_fingerprint.as_ref() else {
            self.clear_all();
            self.last_fingerprint = Some(next);
            return OverviewInvalidation::all();
        };

        if prev.generation != next.generation {
            self.clear_all();
            self.last_fingerprint = Some(next);
            return OverviewInvalidation::all();
        }

        let mut inv = OverviewInvalidation::default();

        if prev.cpu_spark_hash != next.cpu_spark_hash {
            self.cpu_sparkline.clear();
            inv.cpu_sparkline = true;
        }
        if prev.cpu_cores_hash != next.cpu_cores_hash {
            self.cpu_core_grid.clear();
            inv.cpu_core_grid = true;
        }
        if prev.gpu_spark_hash != next.gpu_spark_hash {
            self.gpu_sparkline.clear();
            inv.gpu_sparkline = true;
        }
        if prev.gpu_vram_hash != next.gpu_vram_hash {
            self.gpu_vram_bar.clear();
            inv.gpu_vram_bar = true;
        }
        let fan_overflow_dirty = prev.fan_overflow_hash != next.fan_overflow_hash;
        for i in 0..MAX_OVERVIEW_FAN_GAUGES {
            if fan_overflow_dirty || prev.fan_keys[i] != next.fan_keys[i] {
                self.fan_gauges[i].clear();
                inv.fan_gauges[i] = true;
            }
        }
        for i in 0..MAX_OVERVIEW_THERMAL_BARS {
            if prev.thermal_keys[i] != next.thermal_keys[i] {
                self.thermal_bars[i].clear();
                inv.thermal_bars[i] = true;
            }
        }
        if prev.memory_donut_hash != next.memory_donut_hash {
            self.memory_donut.clear();
            inv.memory_donut = true;
        }
        if prev.memory_swap_hash != next.memory_swap_hash {
            self.memory_swap_bar.clear();
            inv.memory_swap_bar = true;
        }
        if prev.storage_io_hash != next.storage_io_hash {
            self.storage_io_sparkline.clear();
            inv.storage_io_sparkline = true;
        }
        let mount_overflow_dirty =
            prev.storage_mount_overflow_hash != next.storage_mount_overflow_hash;
        for i in 0..MAX_OVERVIEW_MOUNT_BARS {
            if mount_overflow_dirty || prev.storage_mount_keys[i] != next.storage_mount_keys[i] {
                self.storage_mount_bars[i].clear();
                inv.storage_mount_bars[i] = true;
            }
        }

        self.last_fingerprint = Some(next);
        inv
    }
}

// ============================================================================
// 7. TabChartCaches (Dedicated Canvas Caches for the 7 Detail Tabs)
// ============================================================================

/// Dedicated `iced::widget::canvas::Cache` bundle for the 7 detail tabs (`CPU`, `GPU`,
/// `Sensors`, `Storage`, `Memory`, `Network`, `Power`).
///
/// Owned by [`crate::views::tabs::TabUiState`] and cleared on live updates, interactive
/// toggle changes, theme/config reloads, and popup close (zero-leak RSS).
#[derive(Debug)]
pub(crate) struct TabChartCaches {
    /// CPU tab aggregate utilization sparkline cache (60s or downsampled 5m).
    pub(crate) cpu_sparkline: canvas::Cache,
    /// CPU tab per-core utilization bar grid cache.
    pub(crate) cpu_core_bars: canvas::Cache,
    /// GPU tab utilization sparkline cache.
    pub(crate) gpu_sparkline: canvas::Cache,
    /// GPU tab board power draw vs power limit progress bar cache.
    pub(crate) gpu_power_bar: canvas::Cache,
    /// GPU tab VRAM / GTT utilization progress bar cache.
    pub(crate) gpu_vram_bar: canvas::Cache,
    /// Sensors tab fan RPM semicircle gauge caches (slots 0..8).
    pub(crate) sensor_fan_gauges: [canvas::Cache; MAX_TAB_SENSOR_FAN_GAUGES],
    /// Memory tab RAM utilization sparkline cache (60s or downsampled 5m).
    pub(crate) memory_sparkline: canvas::Cache,
    /// Memory tab Active/Cache/Free segmented donut cache.
    pub(crate) memory_donut: canvas::Cache,
    /// Memory tab swap/ZRAM utilization progress bar cache.
    pub(crate) memory_swap_bar: canvas::Cache,
    /// Storage tab per-disk dual-series R/W sparkline caches (slots 0..8).
    pub(crate) storage_device_sparklines: [canvas::Cache; MAX_TAB_STORAGE_SPARKLINES],
    /// Storage tab mounted filesystem capacity progress bar caches (slots 0..12).
    pub(crate) storage_mount_bars: [canvas::Cache; MAX_TAB_STORAGE_MOUNT_BARS],
    /// Network tab per-NIC dual-series RX/TX sparkline caches (slots 0..8).
    pub(crate) net_nic_sparklines: [canvas::Cache; MAX_TAB_NET_SPARKLINES],
    /// Power tab primary battery state-of-charge progress bar cache.
    pub(crate) power_battery_bar: canvas::Cache,
    /// Power tab battery health progress bar cache.
    pub(crate) power_health_bar: canvas::Cache,
}

impl Default for TabChartCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl TabChartCaches {
    /// Creates a fresh empty set of detail-tab chart caches.
    pub(crate) fn new() -> Self {
        Self {
            cpu_sparkline: canvas::Cache::new(),
            cpu_core_bars: canvas::Cache::new(),
            gpu_sparkline: canvas::Cache::new(),
            gpu_power_bar: canvas::Cache::new(),
            gpu_vram_bar: canvas::Cache::new(),
            sensor_fan_gauges: std::array::from_fn(|_| canvas::Cache::new()),
            memory_sparkline: canvas::Cache::new(),
            memory_donut: canvas::Cache::new(),
            memory_swap_bar: canvas::Cache::new(),
            storage_device_sparklines: std::array::from_fn(|_| canvas::Cache::new()),
            storage_mount_bars: std::array::from_fn(|_| canvas::Cache::new()),
            net_nic_sparklines: std::array::from_fn(|_| canvas::Cache::new()),
            power_battery_bar: canvas::Cache::new(),
            power_health_bar: canvas::Cache::new(),
        }
    }

    /// Clears every detail-tab chart cache (call on live update, tab switch, theme reload, or popup close).
    pub(crate) fn clear_all(&self) {
        self.cpu_sparkline.clear();
        self.cpu_core_bars.clear();
        self.gpu_sparkline.clear();
        self.gpu_power_bar.clear();
        self.gpu_vram_bar.clear();
        for c in &self.sensor_fan_gauges {
            c.clear();
        }
        self.memory_sparkline.clear();
        self.memory_donut.clear();
        self.memory_swap_bar.clear();
        for c in &self.storage_device_sparklines {
            c.clear();
        }
        for c in &self.storage_mount_bars {
            c.clear();
        }
        for c in &self.net_nic_sparklines {
            c.clear();
        }
        self.power_battery_bar.clear();
        self.power_health_bar.clear();
    }
}

// ============================================================================
// Internal Quantization & FNV-1a Helpers
// ============================================================================

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

#[inline]
fn fnv_u64(hash: &mut u64, val: u64) {
    for b in val.to_le_bytes() {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

#[inline]
fn fnv_str(hash: &mut u64, s: &str) {
    for &b in s.as_bytes() {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
    *hash ^= 0xFF;
    *hash = hash.wrapping_mul(FNV_PRIME);
}

#[inline]
fn quantize_tenths_u16(val: f32) -> u16 {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (val.min(6000.0) * 10.0).round() as u16
    }
}

#[inline]
fn quantize_tenths_opt(val: Option<f32>) -> u16 {
    val.map_or(u16::MAX, quantize_tenths_u16)
}

#[inline]
fn quantize_half_opt(val: Option<f32>) -> u16 {
    match val {
        Some(v) if v.is_finite() => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                (v.clamp(0.0, 100.0) * 2.0).round() as u16
            }
        }
        _ => u16::MAX,
    }
}

#[inline]
fn quantize_tenths_i32(val: f32) -> i32 {
    if !val.is_finite() {
        return i32::MIN;
    }
    #[allow(clippy::cast_possible_truncation)]
    {
        (val.clamp(-200.0, 500.0) * 10.0).round() as i32
    }
}

#[inline]
fn quantize_rate_kib(bytes_per_sec: f64) -> u64 {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (bytes_per_sec / 1024.0).round() as u64
    }
}

#[inline]
const fn gpu_power_state_code(state: GpuPowerState) -> u8 {
    match state {
        GpuPowerState::Active => 1,
        GpuPowerState::SuspendedD3 => 2,
        GpuPowerState::Transitioning => 3,
        GpuPowerState::Unknown => 4,
    }
}

#[cfg(test)]
mod tests {
    use pulse_telemetry::{
        CoreSnapshot, DrmGpuSnapshot, FanReading, MountSnapshot, NvidiaGpuSnapshot, SensorId,
        SensorKind, SmartHealthSnapshot, ZramSnapshot,
    };

    use super::*;

    #[test]
    fn sparkline_series_normalizes_auto_scales_and_caps_at_60() {
        let vals: Vec<f32> = (0_u16..80).map(f32::from).collect();
        let series = SparklineSeries::from_iter_normalized(vals, 100.0);
        assert_eq!(series.len(), SPARKLINE_MAX_SAMPLES);
        // Kept newest 60 samples: 20..80 -> 0.20..0.79
        assert!((series.as_slice()[0] - 0.20).abs() < 1e-4);
        assert!((series.as_slice()[59] - 0.79).abs() < 1e-4);

        let (scaled, peak) =
            SparklineSeries::from_iter_auto_scale([0.0, 500.0, f64::NAN, 2000.0], 1024.0);
        assert!((peak - 2000.0).abs() < 1e-6);
        assert_eq!(scaled.len(), 4);
        assert!((scaled.as_slice()[1] - 0.25).abs() < 1e-4);
        assert!((scaled.as_slice()[2] - 0.0).abs() < 1e-4);
        assert!((scaled.as_slice()[3] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn sparkline_downsampling_compresses_300s_history_into_60_points_zero_heap() {
        assert!(SparklineSeries::from_iter_downsampled(&[], 100.0).is_empty());

        // <= 60 samples preserve exact length without bucketing.
        let short = [0.0_f32, 25.0, f32::NAN, 100.0];
        let short_series = SparklineSeries::from_iter_downsampled(&short, 100.0);
        assert_eq!(short_series.len(), 4);
        assert!((short_series.as_slice()[1] - 0.25).abs() < 1e-5);
        assert!((short_series.as_slice()[2] - 0.0).abs() < 1e-5);
        assert!((short_series.as_slice()[3] - 1.0).abs() < 1e-5);

        // 300 samples (5m @ 1 Hz) downsample cleanly into 60 averaged 5-sample buckets.
        let mut five_min = [0.0_f32; 300];
        for (i, slot) in five_min.iter_mut().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            {
                *slot = if i < 5 {
                    20.0
                } else if i >= 295 {
                    80.0
                } else {
                    50.0
                };
            }
        }
        let ds = SparklineSeries::from_iter_downsampled(&five_min, 100.0);
        assert_eq!(ds.len(), SPARKLINE_MAX_SAMPLES);
        assert!((ds.as_slice()[0] - 0.20).abs() < 1e-5);
        assert!((ds.as_slice()[30] - 0.50).abs() < 1e-5);
        assert!((ds.as_slice()[59] - 0.80).abs() < 1e-5);

        // f64 auto-scale downsampling over 300 points.
        let mut rates = [0.0_f64; 300];
        for slot in &mut rates[295..300] {
            *slot = 4096.0;
        }
        let (rate_series, peak) = SparklineSeries::from_slice_auto_scale_downsampled(&rates, 512.0);
        assert_eq!(rate_series.len(), SPARKLINE_MAX_SAMPLES);
        assert!((peak - 4096.0).abs() < 1e-6);
        assert!((rate_series.as_slice()[0] - 0.0).abs() < 1e-5);
        assert!((rate_series.as_slice()[59] - 1.0).abs() < 1e-5);

        // Dual-series shared ceiling auto-scaling.
        let (rx, tx, pair_peak) =
            SparklineSeries::from_iter_pair_auto_scale([(1000.0, 500.0), (2000.0, 4000.0)], 1024.0);
        assert!((pair_peak - 4000.0).abs() < 1e-6);
        assert_eq!(rx.len(), 2);
        assert_eq!(tx.len(), 2);
        assert!((rx.as_slice()[1] - 0.5).abs() < 1e-5);
        assert!((tx.as_slice()[1] - 1.0).abs() < 1e-5);

        // TabChartCaches constructs and clears cleanly.
        let tab_caches = TabChartCaches::new();
        tab_caches.clear_all();
    }

    #[test]
    fn core_grid_layout_handles_24_core_pe_and_edge_counts() {
        assert_eq!(compute_core_grid_layout(0), (0, 0));
        assert_eq!(compute_core_grid_layout(4), (1, 4));
        assert_eq!(compute_core_grid_layout(8), (1, 8));
        assert_eq!(compute_core_grid_layout(16), (2, 8));
        assert_eq!(compute_core_grid_layout(24), (2, 12));
        assert_eq!(compute_core_grid_layout(32), (3, 11));
        assert_eq!(compute_core_grid_layout(64), (4, 16));
        assert_eq!(compute_core_grid_layout(128), (4, 16));
    }

    #[test]
    fn donut_fraction_normalization_clamps_overflow_and_non_finite() {
        let segs = [
            DonutSegment::new(0.8, Rgba8::WHITE),
            DonutSegment::new(0.6, Rgba8::BLACK),
            DonutSegment::new(f32::NAN, Rgba8::BLACK),
        ];
        let norm = normalize_donut_fractions(&segs);
        let sum: f32 = norm[..3].iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
        assert!((norm[0] - (0.8 / 1.4)).abs() < 1e-4);
        assert!((norm[1] - (0.6 / 1.4)).abs() < 1e-4);
        assert!((norm[2] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn overview_chart_caches_invalidate_selectively_per_mutated_card() {
        let mut caches = OverviewChartCaches::new();
        let mut snap = SystemSnapshot::default();
        snap.cpu.usage_percent = Some(25.0);
        snap.cpu.cores = vec![
            CoreSnapshot {
                core_id: 0,
                usage_percent: Some(20.0),
                online: true,
                ..Default::default()
            },
            CoreSnapshot {
                core_id: 1,
                usage_percent: Some(30.0),
                online: true,
                ..Default::default()
            },
        ];
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::Active,
            gpu_util_percent: Some(10),
            vram_used_bytes: Some(2 * 1024 * 1024 * 1024),
            vram_total_bytes: Some(24 * 1024 * 1024 * 1024),
            ..Default::default()
        });
        for idx in 0..MAX_OVERVIEW_FAN_GAUGES {
            #[allow(clippy::cast_possible_truncation)]
            let chan = (idx + 1) as u32;
            snap.hwmon.fans.push(FanReading {
                id: SensorId {
                    chip_name: String::from("acpi_fan"),
                    device_id: format!("INTC1063:0{idx}"),
                    kind: SensorKind::Fan,
                    channel: chan,
                },
                chip_name: String::from("acpi_fan"),
                device_id: format!("INTC1063:0{idx}"),
                label: format!("Fan {chan}"),
                rpm: 2000 + chan * 200,
                min_rpm: Some(0),
                max_rpm: Some(5000),
                pwm_percent: Some(40.0),
            });
        }
        snap.memory.total_kib = 32 * 1024 * 1024;
        snap.memory.used_kib = 12 * 1024 * 1024;
        snap.memory.cached_kib = 4 * 1024 * 1024;
        for idx in 0..MAX_OVERVIEW_MOUNT_BARS {
            #[allow(clippy::cast_precision_loss)]
            let pct = 20.0 + (idx as f32) * 10.0;
            snap.storage.mounts.push(MountSnapshot {
                device: format!("/dev/nvme0n1p{}", idx + 1),
                mount_point: if idx == 0 {
                    String::from("/")
                } else {
                    format!("/mnt/vol{idx}")
                },
                fs_type: String::from("ext4"),
                total_bytes: 1_000_000_000,
                used_bytes: 400_000_000,
                available_bytes: 600_000_000,
                usage_percent: pct,
                read_only: false,
            });
        }

        let hist = vec![HistoryPoint::from_snapshot(&snap)];

        // Tick 1: cold start invalidates all caches (including all 6 fan & 6 mount slots).
        let first = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(first.cpu_sparkline && first.memory_donut && first.gpu_vram_bar);
        assert!(first.fan_gauges.iter().all(|&b| b));
        assert!(first.storage_mount_bars.iter().all(|&b| b));

        // Tick 2: identical snapshot & history -> ZERO caches cleared!
        let steady = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(!steady.any());

        // Tick 3: mutate ONLY core 0 load -> ONLY cpu_core_grid clears!
        snap.cpu.cores[0].usage_percent = Some(82.0);
        let core_only = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(core_only.cpu_core_grid);
        assert!(!core_only.cpu_sparkline);
        assert!(!core_only.gpu_sparkline);
        assert!(!core_only.gpu_vram_bar);
        assert!(!core_only.memory_donut);
        assert!(core_only.fan_gauges.iter().all(|&b| !b));
        assert!(core_only.storage_mount_bars.iter().all(|&b| !b));

        // Tick 4: mutate ONLY fan slot 5 (6th fan) -> ONLY fan_gauges[5] clears (zero aliasing)!
        snap.hwmon.fans[5].rpm = 3800;
        let fan_only = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(fan_only.fan_gauges[5]);
        assert!(fan_only.fan_gauges[..5].iter().all(|&b| !b));
        assert!(!fan_only.cpu_core_grid);
        assert!(!fan_only.memory_donut);

        // Tick 5: mutate ONLY mount slot 5 (6th mount) -> ONLY storage_mount_bars[5] clears!
        snap.storage.mounts[5].usage_percent = 87.5;
        let mount_only = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(mount_only.storage_mount_bars[5]);
        assert!(mount_only.storage_mount_bars[..5].iter().all(|&b| !b));
        assert!(!mount_only.storage_io_sparkline);

        // Tick 6: generation bump (theme/config reload) -> clears ALL caches!
        let gen_bump = caches.invalidate_for_update(&snap, &hist, 1);
        assert!(gen_bump.cpu_sparkline && gen_bump.gpu_vram_bar && gen_bump.memory_donut);
        assert!(gen_bump.fan_gauges.iter().all(|&b| b));
        assert!(gen_bump.storage_mount_bars.iter().all(|&b| b));

        // Popup close: clear_all resets fingerprint so next open starts fresh.
        caches.clear_all();
        let after_reopen = caches.invalidate_for_update(&snap, &hist, 1);
        assert!(after_reopen.cpu_sparkline && after_reopen.storage_mount_bars[5]);
    }

    #[test]
    fn overview_chart_caches_track_hybrid_gpu_zram_shmem_and_smart_mutations() {
        let mut caches = OverviewChartCaches::new();
        let mut snap = SystemSnapshot::default();
        snap.nvidia_gpus.push(NvidiaGpuSnapshot {
            power_state: GpuPowerState::SuspendedD3,
            ..Default::default()
        });
        snap.drm_gpus.push(DrmGpuSnapshot {
            card_name: String::from("card1"),
            power_state: GpuPowerState::Active,
            gpu_busy_percent: Some(15.0),
            gtt_used_bytes: Some(512 * 1024 * 1024),
            gtt_total_bytes: Some(8 * 1024 * 1024 * 1024),
            ..Default::default()
        });
        snap.memory.total_kib = 32 * 1024 * 1024;
        snap.memory.used_kib = 12 * 1024 * 1024;
        snap.memory.cached_kib = 4 * 1024 * 1024;
        snap.memory.shmem_kib = 512 * 1024;
        snap.memory.slab_reclaimable_kib = 256 * 1024;
        snap.memory.zram_devices.push(ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 16 * 1024 * 1024 * 1024,
            orig_data_size_bytes: 2 * 1024 * 1024 * 1024,
            compr_data_size_bytes: 700 * 1024 * 1024,
            mem_used_total_bytes: 750 * 1024 * 1024,
            ..Default::default()
        });
        snap.storage.smart.push(SmartHealthSnapshot {
            device_name: String::from("nvme0n1"),
            healthy: Some(true),
            temperature_celsius: Some(38.0),
            ..Default::default()
        });
        let hist = vec![HistoryPoint::from_snapshot(&snap)];

        let _ = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

        // 1. Companion DRM GPU busy % changes while NVIDIA stays SuspendedD3 -> gpu_sparkline clears.
        snap.drm_gpus[0].gpu_busy_percent = Some(48.0);
        let drm_busy = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(drm_busy.gpu_sparkline);
        assert!(!drm_busy.gpu_vram_bar);
        assert!(!drm_busy.memory_donut);

        // 2. DRM GTT usage changes -> gpu_vram_bar clears cleanly.
        snap.drm_gpus[0].gtt_used_bytes = Some(2 * 1024 * 1024 * 1024);
        let drm_gtt = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(drm_gtt.gpu_vram_bar);
        assert!(!drm_gtt.gpu_sparkline);

        // 3. Memory shmem_kib / slab_reclaimable_kib changes -> ONLY memory_donut clears.
        snap.memory.shmem_kib = 1024 * 1024;
        let mem_shmem = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(mem_shmem.memory_donut);
        assert!(!mem_shmem.memory_swap_bar);
        assert!(!mem_shmem.cpu_sparkline);

        // 4. ZRAM mem_used_total_bytes changes -> ONLY memory_swap_bar clears.
        snap.memory.zram_devices[0].mem_used_total_bytes = 1_500 * 1024 * 1024;
        let zram_change = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(zram_change.memory_swap_bar);
        assert!(!zram_change.memory_donut);

        // 5. SMART health transitions to warning -> ONLY storage_io_sparkline clears.
        snap.storage.smart[0].healthy = Some(false);
        let smart_warn = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(smart_warn.storage_io_sparkline);
        assert!(!smart_warn.memory_swap_bar);
        assert!(!smart_warn.gpu_vram_bar);
    }

    #[test]
    fn overview_chart_caches_invalidate_when_overflow_fan_or_mount_mutates() {
        let mut caches = OverviewChartCaches::new();
        let mut snap = SystemSnapshot::default();

        // Populate 8 fans (> MAX_OVERVIEW_FAN_GAUGES = 6) and 8 mounts (> MAX_OVERVIEW_MOUNT_BARS = 6).
        for idx in 0..8_usize {
            #[allow(clippy::cast_possible_truncation)]
            let chan = (idx + 1) as u32;
            snap.hwmon.fans.push(FanReading {
                id: SensorId {
                    chip_name: String::from("nct6775"),
                    device_id: String::from("platform/nct6775.656"),
                    kind: SensorKind::Fan,
                    channel: chan,
                },
                chip_name: String::from("nct6775"),
                device_id: String::from("platform/nct6775.656"),
                label: format!("Fan {chan}"),
                rpm: 1200 + chan * 100,
                min_rpm: Some(0),
                max_rpm: Some(4000),
                pwm_percent: Some(30.0),
            });
            #[allow(clippy::cast_precision_loss)]
            let pct = 15.0 + (idx as f32) * 8.0;
            snap.storage.mounts.push(MountSnapshot {
                device: format!("/dev/nvme0n1p{chan}"),
                mount_point: format!("/mnt/vol{chan}"),
                fs_type: String::from("ext4"),
                total_bytes: 1_000_000_000,
                used_bytes: 200_000_000,
                available_bytes: 800_000_000,
                usage_percent: pct,
                read_only: false,
            });
        }
        let hist = vec![HistoryPoint::from_snapshot(&snap)];

        let _ = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

        // Mutating fan index 7 (raw index >= 6, which can occupy an unused slot when an
        // earlier fan is hidden) must invalidate fan gauge caches without touching other cards.
        snap.hwmon.fans[7].rpm = 2950;
        let overflow_fan = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(overflow_fan.fan_gauges.iter().all(|&b| b));
        assert!(!overflow_fan.cpu_sparkline);
        assert!(!overflow_fan.memory_donut);
        assert!(overflow_fan.storage_mount_bars.iter().all(|&b| !b));

        // Steady tick after overflow mutation clears nothing.
        assert!(!caches.invalidate_for_update(&snap, &hist, 0).any());

        // Mutating mount index 7 (raw index >= 6) must invalidate mount bar caches cleanly.
        snap.storage.mounts[7].usage_percent = 91.5;
        let overflow_mount = caches.invalidate_for_update(&snap, &hist, 0);
        assert!(overflow_mount.storage_mount_bars.iter().all(|&b| b));
        assert!(overflow_mount.fan_gauges.iter().all(|&b| !b));
        assert!(!overflow_mount.storage_io_sparkline);
    }
}

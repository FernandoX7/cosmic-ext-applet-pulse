// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Quantized top-bar micro-visual builders (`Bar`, `RadialRing`, `Sparkline`, `PerCoreMiniBars`).

use pulse_config::{PillVisual, Rgba8};
use pulse_telemetry::{CoreSnapshot, HistoryPoint, RingBuffer};

use super::{MAX_CORE_BARS, SPARKLINE_BINS, VisualData, VisualRenderKey};

/// Maximum quantization level for sparkline and per-core mini-bar heights (`0..=16`).
const SPARKLINE_LEVELS: f32 = 16.0;

/// Maximum quantization level for bars and radial rings (`0..=64`).
const LEVEL_STEPS: f32 = 64.0;

pub(super) fn quantize_unit(ratio: f32, steps: f32) -> u8 {
    if !ratio.is_finite() {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (ratio.clamp(0.0, 1.0) * steps).round() as u8
    }
}

pub(super) fn build_level_visual(
    kind: PillVisual,
    ratio: f32,
    stroke: Rgba8,
    track: Rgba8,
) -> (VisualData, VisualRenderKey) {
    let clamped = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = quantize_unit(clamped, LEVEL_STEPS);
    let q_ratio = f32::from(q) / LEVEL_STEPS;

    match kind {
        PillVisual::None => (VisualData::None, VisualRenderKey::None),
        PillVisual::RadialRing => (
            VisualData::RadialRing {
                ratio: q_ratio,
                stroke,
                track,
            },
            VisualRenderKey::Level {
                kind: PillVisual::RadialRing,
                level: q,
                stroke,
                track,
            },
        ),
        PillVisual::Bar
        | PillVisual::PerCoreMiniBars
        | PillVisual::SparklineArea
        | PillVisual::SparklineLine => (
            VisualData::Bar {
                ratio: q_ratio,
                stroke,
                track,
            },
            VisualRenderKey::Level {
                kind: PillVisual::Bar,
                level: q,
                stroke,
                track,
            },
        ),
    }
}

pub(super) fn build_percent_sparkline<F>(
    history_60s: &RingBuffer<HistoryPoint>,
    area: bool,
    stroke: Rgba8,
    fill_alpha: f32,
    extract: F,
) -> (VisualData, VisualRenderKey)
where
    F: Fn(&HistoryPoint) -> Option<f32>,
{
    let total = history_60s.len();
    let skip = total.saturating_sub(SPARKLINE_BINS);
    let mut values = [0.0_f32; SPARKLINE_BINS];
    let mut bins = [0_u8; SPARKLINE_BINS];
    let mut len = 0_usize;

    for pt in history_60s.iter().skip(skip).take(SPARKLINE_BINS) {
        let norm = extract(pt)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let q = quantize_unit(norm, SPARKLINE_LEVELS);
        bins[len] = q;
        values[len] = f32::from(q) / SPARKLINE_LEVELS;
        len += 1;
    }

    finalize_sparkline(area, len, values, bins, stroke, fill_alpha)
}

pub(super) fn build_autoscale_sparkline<F>(
    history_60s: &RingBuffer<HistoryPoint>,
    area: bool,
    stroke: Rgba8,
    fill_alpha: f32,
    extract: F,
) -> (VisualData, VisualRenderKey)
where
    F: Fn(&HistoryPoint) -> f64,
{
    let total = history_60s.len();
    let skip = total.saturating_sub(SPARKLINE_BINS);
    let mut raw = [0.0_f64; SPARKLINE_BINS];
    let mut len = 0_usize;
    let mut peak = 1_024.0_f64; // Floor at 1 KiB/s so tiny background noise stays flat.

    for pt in history_60s.iter().skip(skip).take(SPARKLINE_BINS) {
        let v = extract(pt);
        let safe = if v.is_finite() && v > 0.0 { v } else { 0.0 };
        raw[len] = safe;
        if safe > peak {
            peak = safe;
        }
        len += 1;
    }

    let mut values = [0.0_f32; SPARKLINE_BINS];
    let mut bins = [0_u8; SPARKLINE_BINS];
    for i in 0..len {
        #[allow(clippy::cast_possible_truncation)]
        let norm = (raw[i] / peak).clamp(0.0, 1.0) as f32;
        let q = quantize_unit(norm, SPARKLINE_LEVELS);
        bins[i] = q;
        values[i] = f32::from(q) / SPARKLINE_LEVELS;
    }

    finalize_sparkline(area, len, values, bins, stroke, fill_alpha)
}

fn finalize_sparkline(
    area: bool,
    len: usize,
    values: [f32; SPARKLINE_BINS],
    bins: [u8; SPARKLINE_BINS],
    stroke: Rgba8,
    fill_alpha: f32,
) -> (VisualData, VisualRenderKey) {
    let fill_alpha_clamped = if fill_alpha.is_finite() {
        fill_alpha.clamp(0.0, 1.0)
    } else {
        0.22
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fill_alpha_u8 = (fill_alpha_clamped * 255.0).round() as u8;

    #[allow(clippy::cast_possible_truncation)]
    let key = VisualRenderKey::Sparkline {
        area,
        len: len as u8,
        bins,
        stroke,
        fill_alpha_u8,
    };

    let data = VisualData::Sparkline {
        area,
        len,
        values,
        stroke,
        fill_alpha: fill_alpha_clamped,
    };

    (data, key)
}

pub(super) fn build_per_core_visual(
    cores: &[CoreSnapshot],
    stroke: Rgba8,
    track: Rgba8,
) -> (VisualData, VisualRenderKey) {
    let mut values = [0.0_f32; MAX_CORE_BARS];
    let mut bins = [0_u8; MAX_CORE_BARS];

    let core_count = cores.len();
    let bucket_count = core_count.min(MAX_CORE_BARS);

    if bucket_count > 0 {
        for b in 0..bucket_count {
            let start = (b * core_count) / bucket_count;
            let end = (((b + 1) * core_count) / bucket_count).max(start + 1);
            let mut sum = 0.0_f32;
            let mut n = 0_u32;
            for core in &cores[start..end.min(core_count)] {
                if let Some(u) = core.usage_percent.filter(|v| v.is_finite()) {
                    sum += u.clamp(0.0, 100.0);
                    n += 1;
                }
            }
            #[allow(clippy::cast_precision_loss)]
            let avg_ratio = if n > 0 { (sum / n as f32) / 100.0 } else { 0.0 };
            let q = quantize_unit(avg_ratio, SPARKLINE_LEVELS);
            bins[b] = q;
            values[b] = f32::from(q) / SPARKLINE_LEVELS;
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    let key = VisualRenderKey::PerCoreBars {
        len: bucket_count as u8,
        bins,
        stroke,
        track,
    };
    let data = VisualData::PerCoreMiniBars {
        len: bucket_count,
        values,
        stroke,
        track,
    };
    (data, key)
}

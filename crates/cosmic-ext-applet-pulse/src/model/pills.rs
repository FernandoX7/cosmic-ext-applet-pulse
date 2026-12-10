// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Per-module top-bar pill builders (`CPU`, `GPU`, `Memory`, `FanSensor`, `Storage`,
//! `Network`, `Battery`) with zero per-tick `String` allocations.

use pulse_config::{
    AlertSeverity, BatteryPillConfig, ColorResolver, CpuPillConfig, CpuTempDisplay, D3SleepMode,
    FanSensorPillConfig, FanSensorTarget, GpuPillConfig, GpuSelector, MemoryDisplayMode,
    MemoryPillConfig, MetricThresholdInput, ModuleId, NetworkPillConfig, PillVisual, PresetSwatch,
    PulseConfig, ResolvedModuleColors, SizeStandard, StoragePillConfig, TabId,
    auto_adjust_contrast,
};
use pulse_telemetry::{
    BatterySnapshot, BatteryStatus, DiskKind, DrmGpuSnapshot, GpuPowerState, HistoryPoint,
    NvidiaGpuSnapshot, RingBuffer, SensorId, SensorKind, SystemSnapshot,
};

use crate::format::{
    PanelStr, fmt_all_fans, fmt_bytes_compact, fmt_cpu_freq_mhz, fmt_duration_short, fmt_fan_rpm,
    fmt_gpu_freq_mhz, fmt_hwmon_sensor, fmt_load_avg, fmt_net_rate, fmt_percent, fmt_storage_rate,
    fmt_swap_compact, fmt_temp, fmt_used_of_total, fmt_watts, fmt_zram_ratio,
};
use crate::icons::PulseIcon;

use super::visuals::{
    build_autoscale_sparkline, build_level_visual, build_per_core_visual, build_percent_sparkline,
};
use super::{
    FrameColorCache, ItemRenderKey, MAX_PILL_SEGMENTS, PanelPillModel, PillLabelKind, PillSegment,
    disabled_pill, finalize_pill, hidden_pill, is_threshold_spec, merged_override, panel_strings,
    parse_label, push_segment, severity_accent_color, severity_text_color, transient_hidden_pill,
};

/// Returns `true` when `snapshot` is a completely unsampled bootstrap placeholder
/// (`SystemSnapshot::default()` prior to Sweep #1).
///
/// While unsampled, hardware-optional pills must NOT permanently auto-hide themselves into
/// `runtime_hidden` (which would shed `GPU_NVML`/`GPU_DRM`/`POWER_FAST`/`HWMON` from Sweep #1
/// before hardware discovery even runs!).
fn is_unsampled_snapshot(s: &SystemSnapshot) -> bool {
    s.timestamp_us == 0
        && s.cpu.usage_percent.is_none()
        && s.cpu.cores.is_empty()
        && s.memory.total_kib == 0
        && s.hwmon.chips.is_empty()
        && s.hwmon.fans.is_empty()
        && s.nvidia_gpus.is_empty()
        && s.drm_gpus.is_empty()
        && s.storage.disks.is_empty()
        && s.storage.mounts.is_empty()
        && s.network.interfaces.is_empty()
        && s.power.batteries.is_empty()
        && s.power.ac_online.is_none()
}

/// Zero-allocation matcher equivalent to `id.canonical_key() == key` without allocating
/// a formatted `String` for every `hwmon` sensor channel on every polling tick.
pub(super) fn sensor_id_matches_canonical_key(id: &SensorId, key: &str) -> bool {
    let Some(rest) = key.strip_prefix(id.chip_name.as_str()) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix('/') else {
        return false;
    };
    let Some(rest) = rest.strip_prefix(id.device_id.as_str()) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix('/') else {
        return false;
    };
    let Some(rest) = rest.strip_prefix(id.kind.sysfs_prefix()) else {
        return false;
    };
    !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
        && (rest.len() == 1 || !rest.starts_with('0'))
        && rest.parse::<u32>().ok() == Some(id.channel)
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_cpu_pill(
    idx: usize,
    cfg: &CpuPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(idx, TabId::Cpu, cfg.stacked_two_line, PillLabelKind::Cpu);
    }
    let usage = snapshot.cpu.usage_percent;
    let temp_c = match cfg.temp_mode {
        CpuTempDisplay::Off => None,
        CpuTempDisplay::Package => snapshot.cpu.coretemp.package_celsius,
        CpuTempDisplay::MaxCore => snapshot
            .cpu
            .coretemp
            .core_temps
            .iter()
            .map(|r| r.celsius)
            .filter(|v| v.is_finite())
            .reduce(f32::max)
            .or(snapshot.cpu.coretemp.package_celsius),
    };

    let usage_sev = usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.cpu_usage.evaluate_high(v)
    });
    let temp_sev = temp_c.map_or(AlertSeverity::Normal, |v| {
        config.alerts.cpu_temp_c.evaluate_high(v)
    });
    let overall_sev = usage_sev.max(temp_sev);

    let usage_metric = usage.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.cpu_usage.warn,
            config.alerts.cpu_usage.critical,
        )
    });
    let temp_metric = temp_c.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.cpu_temp_c.warn,
            config.alerts.cpu_temp_c.critical,
        )
    });
    let metric_input = if cfg.show_usage || cfg.temp_mode == CpuTempDisplay::Off {
        usage_metric
    } else {
        temp_metric
    };

    let ov = merged_override(&config.theme, ModuleId::Cpu);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(ModuleId::Cpu, &ov, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, overall_sev, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, overall_sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_usage {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(usage, cfg.decimal_places),
            severity_text_color(&colors, usage_sev, text_threshold),
        );
    }
    let has_other_cpu_text = cfg.show_usage || cfg.show_freq || cfg.show_load;
    if cfg.temp_mode != CpuTempDisplay::Off && (temp_c.is_some() || !has_other_cpu_text) {
        let temp_color = if text_threshold && cfg.show_usage {
            colors_cache
                .resolver()
                .resolve_module(ModuleId::Cpu, &config.theme, temp_metric)
                .primary_text
        } else {
            severity_text_color(&colors, temp_sev, text_threshold)
        };
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_temp(temp_c, config.units.temp, cfg.decimal_places),
            temp_color,
        );
    }
    if cfg.show_freq {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_cpu_freq_mhz(snapshot.cpu.avg_freq_mhz),
            colors.secondary_text,
        );
    }
    if cfg.show_load {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_load_avg(snapshot.cpu.load_avg.map(|l| l.one)),
            colors.secondary_text,
        );
    }

    let ratio = if cfg.show_usage || cfg.temp_mode == CpuTempDisplay::Off {
        usage.unwrap_or(0.0) / 100.0
    } else {
        temp_c.unwrap_or(0.0) / 100.0
    };

    let (visual, visual_key) = match cfg.visual {
        PillVisual::PerCoreMiniBars => {
            build_per_core_visual(&snapshot.cpu.cores, stroke_color, colors.pill_border)
        }
        PillVisual::SparklineArea | PillVisual::SparklineLine => {
            let use_temp = !cfg.show_usage && cfg.temp_mode != CpuTempDisplay::Off;
            build_percent_sparkline(
                history_60s,
                cfg.visual == PillVisual::SparklineArea,
                stroke_color,
                colors.graph_fill_alpha,
                |pt| {
                    if use_temp {
                        pt.cpu_temp_celsius.map(|t| t / 100.0)
                    } else {
                        pt.cpu_percent.map(|p| p / 100.0)
                    }
                },
            )
        }
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Cpu,
        true,
        cfg.show_icon.then_some((PulseIcon::Cpu, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Cpu,
    )
}

/// Normalized single-GPU reading extracted from either NVIDIA NVML or DRM sysfs.
struct SelectedGpu<'a> {
    /// Stable device discriminator (`pci_bus_id` or DRM `card_name`) used to prevent
    /// `GpuSelector::Both` from rendering the exact same single GPU twice.
    device_key: &'a str,
    suspended_d3: bool,
    usage_pct: Option<f32>,
    temp_c: Option<f32>,
    vram_used: Option<u64>,
    power_w: Option<f32>,
    freq_mhz: Option<u32>,
}

impl<'a> SelectedGpu<'a> {
    fn from_nvidia(gpu: &'a NvidiaGpuSnapshot) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let usage_pct = gpu.gpu_util_percent.map(|v| v as f32);
        Self {
            device_key: gpu.pci_bus_id.as_str(),
            suspended_d3: gpu.power_state == GpuPowerState::SuspendedD3,
            usage_pct,
            temp_c: gpu.temperature_celsius,
            vram_used: gpu.vram_used_bytes,
            power_w: gpu.power_draw_watts,
            freq_mhz: gpu.graphics_clock_mhz,
        }
    }

    fn from_drm(gpu: &'a DrmGpuSnapshot) -> Self {
        let gt_freq = gpu
            .gt_freqs
            .iter()
            .filter_map(|gt| gt.act_freq_mhz.or(gt.cur_freq_mhz))
            .max();
        Self {
            device_key: if gpu.pci_bus_id.is_empty() {
                gpu.card_name.as_str()
            } else {
                gpu.pci_bus_id.as_str()
            },
            suspended_d3: gpu.power_state == GpuPowerState::SuspendedD3,
            usage_pct: gpu.gpu_busy_percent,
            temp_c: gpu.temperature_celsius,
            vram_used: gpu.vram_used_bytes,
            power_w: gpu.power_watts,
            freq_mhz: gpu.act_freq_mhz.or(gpu.cur_freq_mhz).or(gt_freq),
        }
    }

    const fn has_any_metric(&self) -> bool {
        self.suspended_d3
            || self.usage_pct.is_some()
            || self.temp_c.is_some()
            || self.vram_used.is_some()
            || self.power_w.is_some()
            || self.freq_mhz.is_some()
    }

    fn same_device(&self, other: &Self) -> bool {
        !self.device_key.is_empty() && self.device_key == other.device_key
    }
}

fn find_dgpu(snapshot: &SystemSnapshot) -> Option<SelectedGpu<'_>> {
    if let Some(nv) = snapshot.nvidia_gpus.first() {
        return Some(SelectedGpu::from_nvidia(nv));
    }
    // Fall back to a discrete hardware DRM GPU (dedicated AMD Radeon, Intel Arc dGPU, Nouveau),
    // skipping integrated GPUs/APUs and virtual/software display adapters (`simpledrm`, `virtio_gpu`).
    snapshot
        .drm_gpus
        .iter()
        .find(|g| !g.is_virtual_display() && !g.is_integrated_gpu())
        .map(SelectedGpu::from_drm)
}

fn find_igpu(snapshot: &SystemSnapshot) -> Option<SelectedGpu<'_>> {
    snapshot
        .drm_gpus
        .iter()
        .find(|g| !g.is_virtual_display() && g.is_integrated_gpu())
        .or_else(|| snapshot.drm_gpus.iter().find(|g| !g.is_virtual_display()))
        .map(SelectedGpu::from_drm)
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn append_gpu_segments(
    segments: &mut [PillSegment; MAX_PILL_SEGMENTS],
    seg_count: &mut usize,
    cfg: &GpuPillConfig,
    gpu: &SelectedGpu<'_>,
    config: &PulseConfig,
    colors: &ResolvedModuleColors,
    resolver: &ColorResolver,
    text_threshold: bool,
) {
    let has_text_fields =
        cfg.show_usage || cfg.show_temp || cfg.show_vram || cfg.show_power || cfg.show_freq;
    if gpu.suspended_d3 {
        if has_text_fields {
            push_segment(
                segments,
                seg_count,
                panel_strings().gpu_sleeping,
                colors.secondary_text,
            );
        }
        return;
    }

    // Graceful degradation for Intel iGPUs (`i915`/`xe`) and DRM cards that expose live GT
    // frequency without `gpu_busy_percent` or `hwmon` temperature: display live GT clock
    // instead of permanent `--% --°C` placeholders.
    let use_clock_fallback = (cfg.show_usage || cfg.show_temp)
        && gpu.usage_pct.is_none()
        && gpu.temp_c.is_none()
        && !cfg.show_freq
        && gpu.freq_mhz.is_some();

    if use_clock_fallback {
        push_segment(
            segments,
            seg_count,
            fmt_gpu_freq_mhz(gpu.freq_mhz),
            colors.primary_text,
        );
    } else {
        let has_any_present = (cfg.show_usage && gpu.usage_pct.is_some())
            || (cfg.show_temp && gpu.temp_c.is_some())
            || (cfg.show_vram && gpu.vram_used.is_some())
            || (cfg.show_power && gpu.power_w.is_some())
            || (cfg.show_freq && gpu.freq_mhz.is_some());

        if cfg.show_usage && (gpu.usage_pct.is_some() || !has_any_present) {
            let sev = gpu.usage_pct.map_or(AlertSeverity::Normal, |v| {
                config.alerts.gpu_usage.evaluate_high(v)
            });
            let color = if text_threshold {
                let metric = gpu.usage_pct.map(|v| {
                    MetricThresholdInput::new(
                        v,
                        config.alerts.gpu_usage.warn,
                        config.alerts.gpu_usage.critical,
                    )
                });
                resolver
                    .resolve_module(ModuleId::Gpu, &config.theme, metric)
                    .primary_text
            } else {
                severity_text_color(colors, sev, false)
            };
            push_segment(
                segments,
                seg_count,
                fmt_percent(gpu.usage_pct, cfg.decimal_places),
                color,
            );
        }
        if cfg.show_temp && (gpu.temp_c.is_some() || !has_any_present) {
            let sev = gpu.temp_c.map_or(AlertSeverity::Normal, |v| {
                config.alerts.gpu_temp_c.evaluate_high(v)
            });
            let color = if text_threshold {
                let metric = gpu.temp_c.map(|v| {
                    MetricThresholdInput::new(
                        v,
                        config.alerts.gpu_temp_c.warn,
                        config.alerts.gpu_temp_c.critical,
                    )
                });
                resolver
                    .resolve_module(ModuleId::Gpu, &config.theme, metric)
                    .primary_text
            } else {
                severity_text_color(colors, sev, false)
            };
            push_segment(
                segments,
                seg_count,
                fmt_temp(gpu.temp_c, config.units.temp, cfg.decimal_places),
                color,
            );
        }
    }
    if cfg.show_vram {
        let missing = match config.units.size_standard {
            SizeStandard::Iec => "--GiB",
            SizeStandard::Si => "--GB",
        };
        let txt = gpu.vram_used.map_or_else(
            || PanelStr::from_str_trunc(missing),
            |b| fmt_bytes_compact(b, config.units.size_standard, cfg.decimal_places),
        );
        push_segment(segments, seg_count, txt, colors.secondary_text);
    }
    if cfg.show_power {
        push_segment(
            segments,
            seg_count,
            fmt_watts(gpu.power_w, cfg.decimal_places),
            colors.secondary_text,
        );
    }
    if cfg.show_freq {
        push_segment(
            segments,
            seg_count,
            fmt_gpu_freq_mhz(gpu.freq_mhz),
            colors.secondary_text,
        );
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_gpu_pill(
    idx: usize,
    cfg: &GpuPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(idx, TabId::Gpu, cfg.stacked_two_line, PillLabelKind::Gpu);
    }
    let dgpu = find_dgpu(snapshot);
    let igpu = find_igpu(snapshot);

    let mut is_dimmed_sleep = false;
    let primary_gpu: Option<SelectedGpu<'_>>;
    let secondary_gpu: Option<SelectedGpu<'_>>;

    match cfg.selector {
        GpuSelector::Igpu => {
            primary_gpu = igpu;
            secondary_gpu = None;
        }
        GpuSelector::Dgpu | GpuSelector::Auto => {
            match dgpu {
                Some(d) if d.suspended_d3 => match cfg.d3_sleep_mode {
                    D3SleepMode::HidePill => {
                        return transient_hidden_pill(
                            idx,
                            TabId::Gpu,
                            cfg.stacked_two_line,
                            PillLabelKind::Gpu,
                        );
                    }
                    D3SleepMode::DimZzz => {
                        is_dimmed_sleep = true;
                        primary_gpu = Some(d);
                    }
                    D3SleepMode::ShowIgpu => {
                        if let Some(i) = igpu {
                            primary_gpu = Some(i);
                        } else {
                            is_dimmed_sleep = true;
                            primary_gpu = Some(d);
                        }
                    }
                },
                Some(d) => primary_gpu = Some(d),
                None => {
                    primary_gpu = if cfg.selector == GpuSelector::Auto {
                        igpu
                    } else {
                        None
                    };
                }
            }
            secondary_gpu = None;
        }
        GpuSelector::Both => {
            if let Some(d) = dgpu {
                secondary_gpu = igpu.filter(|i| !i.same_device(&d));
                primary_gpu = Some(d);
            } else {
                // Single-iGPU host: avoid rendering the same iGPU twice.
                primary_gpu = igpu;
                secondary_gpu = None;
            }
        }
    }

    // Auto-hide the GPU pill on sampled VMs, headless hosts, or selectors matching no hardware
    // GPU with readable metrics so Pulse never wastes ~100 px of panel space on permanent
    // `--% --°C`. Prior to Sweep #1 (`is_unsampled_snapshot`), keep the pill active so the
    // first poller sweep actually probes NVML/DRM hardware.
    let has_live_gpu = primary_gpu
        .as_ref()
        .is_some_and(SelectedGpu::has_any_metric)
        || secondary_gpu
            .as_ref()
            .is_some_and(SelectedGpu::has_any_metric);
    if !has_live_gpu && !is_unsampled_snapshot(snapshot) {
        return hidden_pill(idx, TabId::Gpu, cfg.stacked_two_line, PillLabelKind::Gpu);
    }

    let usage_pct = primary_gpu
        .as_ref()
        .and_then(|g| g.usage_pct)
        .or_else(|| secondary_gpu.as_ref().and_then(|g| g.usage_pct));
    let temp_c = primary_gpu
        .as_ref()
        .and_then(|g| g.temp_c)
        .or_else(|| secondary_gpu.as_ref().and_then(|g| g.temp_c));

    let max_usage = [
        primary_gpu.as_ref().and_then(|g| g.usage_pct),
        secondary_gpu.as_ref().and_then(|g| g.usage_pct),
    ]
    .into_iter()
    .flatten()
    .reduce(f32::max);
    let max_temp = [
        primary_gpu.as_ref().and_then(|g| g.temp_c),
        secondary_gpu.as_ref().and_then(|g| g.temp_c),
    ]
    .into_iter()
    .flatten()
    .reduce(f32::max);

    let usage_sev = max_usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.gpu_usage.evaluate_high(v)
    });
    let temp_sev = max_temp.map_or(AlertSeverity::Normal, |v| {
        config.alerts.gpu_temp_c.evaluate_high(v)
    });
    let overall_sev = usage_sev.max(temp_sev);

    let metric_input = if cfg.show_usage || !cfg.show_temp {
        max_usage.map(|v| {
            MetricThresholdInput::new(
                v,
                config.alerts.gpu_usage.warn,
                config.alerts.gpu_usage.critical,
            )
        })
    } else {
        max_temp.map(|v| {
            MetricThresholdInput::new(
                v,
                config.alerts.gpu_temp_c.warn,
                config.alerts.gpu_temp_c.critical,
            )
        })
    };

    let ov = merged_override(&config.theme, ModuleId::Gpu);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(ModuleId::Gpu, &ov, metric_input);
    let icon_color = if is_dimmed_sleep {
        colors.secondary_text
    } else {
        severity_accent_color(&colors, colors.icon, overall_sev, icon_threshold)
    };
    let stroke_color = if is_dimmed_sleep {
        colors.secondary_text
    } else {
        severity_accent_color(&colors, colors.graph_stroke, overall_sev, stroke_threshold)
    };

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;
    let resolver = colors_cache.resolver();

    if let Some(ref primary) = primary_gpu {
        append_gpu_segments(
            &mut segments,
            &mut seg_count,
            cfg,
            primary,
            config,
            &colors,
            resolver,
            text_threshold,
        );
    } else if cfg.show_usage || cfg.show_temp || cfg.show_vram || cfg.show_power || cfg.show_freq {
        push_segment(
            &mut segments,
            &mut seg_count,
            PanelStr::from_str_trunc("--"),
            colors.secondary_text,
        );
    }

    if let Some(ref second) = secondary_gpu {
        append_gpu_segments(
            &mut segments,
            &mut seg_count,
            cfg,
            second,
            config,
            &colors,
            resolver,
            text_threshold,
        );
    }

    let ratio = if is_dimmed_sleep {
        0.0
    } else if cfg.show_usage || !cfg.show_temp {
        usage_pct.unwrap_or(0.0) / 100.0
    } else {
        temp_c.unwrap_or(0.0) / 100.0
    };

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.gpu_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Gpu,
        true,
        cfg.show_icon.then_some((PulseIcon::Gpu, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Gpu,
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_memory_pill(
    idx: usize,
    cfg: &MemoryPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Memory,
            cfg.stacked_two_line,
            PillLabelKind::Memory,
        );
    }
    let mem = &snapshot.memory;
    let has_mem = mem.total_kib > 0;
    let pct = has_mem.then_some(mem.usage_percent);
    let sev = pct.map_or(AlertSeverity::Normal, |v| {
        config.alerts.memory_usage.evaluate_high(v)
    });

    let metric_input = pct.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.memory_usage.warn,
            config.alerts.memory_usage.critical,
        )
    });
    let ov = merged_override(&config.theme, ModuleId::Memory);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(ModuleId::Memory, &ov, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, sev, icon_threshold);
    let stroke_color = severity_accent_color(&colors, colors.graph_stroke, sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    let used_bytes = mem.used_kib.saturating_mul(1024);
    let total_bytes = mem.total_kib.saturating_mul(1024);
    let avail_bytes = mem.available_kib.saturating_mul(1024);
    let primary_text_color = severity_text_color(&colors, sev, text_threshold);

    match cfg.display_mode {
        MemoryDisplayMode::Off => {}
        MemoryDisplayMode::Percent => {
            push_segment(
                &mut segments,
                &mut seg_count,
                fmt_percent(pct, cfg.decimal_places),
                primary_text_color,
            );
        }
        MemoryDisplayMode::UsedAmount => {
            let missing = match config.units.size_standard {
                SizeStandard::Iec => "--GiB",
                SizeStandard::Si => "--GB",
            };
            let txt = if has_mem {
                fmt_bytes_compact(used_bytes, config.units.size_standard, cfg.decimal_places)
            } else {
                PanelStr::from_str_trunc(missing)
            };
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
        MemoryDisplayMode::UsedOfTotal => {
            let txt = fmt_used_of_total(
                used_bytes,
                total_bytes,
                config.units.size_standard,
                cfg.decimal_places,
            );
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
        MemoryDisplayMode::AvailableAmount => {
            let missing = match config.units.size_standard {
                SizeStandard::Iec => "--GiB",
                SizeStandard::Si => "--GB",
            };
            let txt = if has_mem {
                fmt_bytes_compact(avail_bytes, config.units.size_standard, cfg.decimal_places)
            } else {
                PanelStr::from_str_trunc(missing)
            };
            push_segment(&mut segments, &mut seg_count, txt, primary_text_color);
        }
    }

    if cfg.show_swap && mem.swap_total_kib > 0 {
        let swap_sev = config
            .alerts
            .swap_usage
            .evaluate_high(mem.swap_usage_percent);
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_swap_compact(mem.swap_used_kib, config.units.size_standard),
            match swap_sev {
                AlertSeverity::Normal => colors.secondary_text,
                AlertSeverity::Warn => colors.warn,
                AlertSeverity::Critical => colors.critical,
            },
        );
    }

    if cfg.show_zram && !mem.zram_devices.is_empty() {
        let orig: u64 = mem
            .zram_devices
            .iter()
            .map(|z| z.orig_data_size_bytes)
            .sum();
        let compr: u64 = mem
            .zram_devices
            .iter()
            .map(|z| z.compr_data_size_bytes)
            .sum();
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let ratio = (compr > 0).then(|| (orig as f64 / compr as f64) as f32);
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_zram_ratio(ratio),
            colors.secondary_text,
        );
    }

    let ratio = pct.unwrap_or(0.0) / 100.0;
    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.memory_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Memory,
        true,
        cfg.show_icon.then_some((PulseIcon::Memory, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Memory,
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_fan_sensor_pill(
    idx: usize,
    cfg: &FanSensorPillConfig,
    snapshot: &SystemSnapshot,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        let label_kind = match &cfg.target {
            FanSensorTarget::SpecificSensor(k) if k.contains("/temp") => PillLabelKind::Sensor,
            _ => PillLabelKind::Fan,
        };
        return disabled_pill(idx, TabId::Sensors, cfg.stacked_two_line, label_kind);
    }
    let mut icon_kind = PulseIcon::Fan;
    let mut module_id = ModuleId::Fan;
    let mut severity = AlertSeverity::Normal;
    let mut metric_input = None;
    let mut ratio = 0.0_f32;
    let mut primary_text = PanelStr::from_str_trunc("--RPM");
    let mut pwm_percent: Option<f32> = None;

    match &cfg.target {
        FanSensorTarget::MaxFan => {
            if let Some(fastest) = snapshot.hwmon.fans.iter().max_by_key(|f| f.rpm) {
                if cfg.hide_when_zero && fastest.rpm == 0 {
                    return transient_hidden_pill(
                        idx,
                        TabId::Sensors,
                        cfg.stacked_two_line,
                        PillLabelKind::Fan,
                    );
                }
                primary_text = fmt_fan_rpm(Some(fastest.rpm));
                pwm_percent = fastest.pwm_percent;
                let max_ref = fastest.max_rpm.unwrap_or(5_000).max(1);
                #[allow(clippy::cast_precision_loss)]
                {
                    ratio = (fastest.rpm as f32 / max_ref as f32).clamp(0.0, 1.0);
                }
            } else if is_unsampled_snapshot(snapshot) {
                if cfg.hide_when_zero {
                    return transient_hidden_pill(
                        idx,
                        TabId::Sensors,
                        cfg.stacked_two_line,
                        PillLabelKind::Fan,
                    );
                }
            } else if cfg.hide_when_zero
                || snapshot.timings.hwmon_us > 0
                || !snapshot.hwmon.chips.is_empty()
            {
                return hidden_pill(
                    idx,
                    TabId::Sensors,
                    cfg.stacked_two_line,
                    PillLabelKind::Fan,
                );
            }
        }
        FanSensorTarget::AllFans => {
            let mut rpms = [0_u32; 8];
            let mut count = 0_usize;
            for fan in snapshot.hwmon.fans.iter().take(rpms.len()) {
                rpms[count] = fan.rpm;
                count += 1;
            }
            if count == 0 && is_unsampled_snapshot(snapshot) {
                if cfg.hide_when_zero {
                    return transient_hidden_pill(
                        idx,
                        TabId::Sensors,
                        cfg.stacked_two_line,
                        PillLabelKind::Fan,
                    );
                }
            } else if count == 0
                && (cfg.hide_when_zero
                    || snapshot.timings.hwmon_us > 0
                    || !snapshot.hwmon.chips.is_empty())
            {
                return hidden_pill(
                    idx,
                    TabId::Sensors,
                    cfg.stacked_two_line,
                    PillLabelKind::Fan,
                );
            }
            if cfg.hide_when_zero && count > 0 && rpms[..count].iter().all(|&r| r == 0) {
                return transient_hidden_pill(
                    idx,
                    TabId::Sensors,
                    cfg.stacked_two_line,
                    PillLabelKind::Fan,
                );
            }
            primary_text = fmt_all_fans(&rpms[..count]);
            pwm_percent = snapshot.hwmon.fans.iter().find_map(|f| f.pwm_percent);
            if let Some(&max_r) = rpms[..count].iter().max() {
                #[allow(clippy::cast_precision_loss)]
                {
                    ratio = (max_r as f32 / 5_000.0).clamp(0.0, 1.0);
                }
            }
        }
        FanSensorTarget::SpecificSensor(canonical_key) => {
            let matched = snapshot.hwmon.chips.iter().find_map(|chip| {
                chip.sensors
                    .iter()
                    .find(|s| sensor_id_matches_canonical_key(&s.id, canonical_key))
            });

            if let Some(sensor) = matched {
                if sensor.id.kind == SensorKind::Temperature {
                    icon_kind = PulseIcon::Thermal;
                    module_id = ModuleId::Thermal;
                } else if sensor.id.kind == SensorKind::Fan {
                    pwm_percent = snapshot
                        .hwmon
                        .fans
                        .iter()
                        .find(|f| sensor_id_matches_canonical_key(&f.id, canonical_key))
                        .and_then(|f| f.pwm_percent);
                }
                if cfg.hide_when_zero && sensor.value <= 0.0 {
                    let label_kind = if icon_kind == PulseIcon::Thermal {
                        PillLabelKind::Sensor
                    } else {
                        PillLabelKind::Fan
                    };
                    return transient_hidden_pill(
                        idx,
                        TabId::Sensors,
                        cfg.stacked_two_line,
                        label_kind,
                    );
                }
                primary_text = fmt_hwmon_sensor(
                    sensor.id.kind,
                    sensor.value,
                    config.units.temp,
                    cfg.decimal_places,
                );
                if let Some(rule) = config.alerts.sensor_overrides.get(canonical_key) {
                    severity = rule.evaluate_high(sensor.value);
                    metric_input = Some(MetricThresholdInput::new(
                        sensor.value,
                        rule.warn,
                        rule.critical,
                    ));
                }
                ratio = match sensor.id.kind {
                    SensorKind::Temperature | SensorKind::Pwm => {
                        (sensor.value / 100.0).clamp(0.0, 1.0)
                    }
                    SensorKind::Fan => (sensor.value / 5_000.0).clamp(0.0, 1.0),
                    SensorKind::Power => (sensor.value / 250.0).clamp(0.0, 1.0),
                    SensorKind::Voltage | SensorKind::Current => {
                        (sensor.value / 20.0).clamp(0.0, 1.0)
                    }
                };
            } else {
                if canonical_key.contains("/temp") {
                    icon_kind = PulseIcon::Thermal;
                    module_id = ModuleId::Thermal;
                }
                if cfg.hide_when_zero {
                    let label_kind = if icon_kind == PulseIcon::Thermal {
                        PillLabelKind::Sensor
                    } else {
                        PillLabelKind::Fan
                    };
                    if is_unsampled_snapshot(snapshot) {
                        return transient_hidden_pill(
                            idx,
                            TabId::Sensors,
                            cfg.stacked_two_line,
                            label_kind,
                        );
                    }
                    return hidden_pill(idx, TabId::Sensors, cfg.stacked_two_line, label_kind);
                }
                primary_text = PanelStr::from_str_trunc("--");
            }
        }
    }

    let ov = merged_override(&config.theme, module_id);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(module_id, &ov, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, severity, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, severity, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;
    push_segment(
        &mut segments,
        &mut seg_count,
        primary_text,
        severity_text_color(&colors, severity, text_threshold),
    );
    if cfg.show_pwm_percent {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(pwm_percent, 0),
            colors.secondary_text,
        );
    }

    let (visual, visual_key) =
        build_level_visual(cfg.visual, ratio, stroke_color, colors.pill_border);

    let label_kind = if icon_kind == PulseIcon::Thermal {
        PillLabelKind::Sensor
    } else {
        PillLabelKind::Fan
    };
    finalize_pill(
        idx,
        TabId::Sensors,
        true,
        cfg.show_icon.then_some((icon_kind, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        label_kind,
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_storage_pill(
    idx: usize,
    cfg: &StoragePillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Storage,
            cfg.stacked_two_line,
            PillLabelKind::Storage,
        );
    }
    let (read_bps, write_bps) = if let Some(ref dev) = cfg.device_filter {
        snapshot
            .storage
            .disks
            .iter()
            .find(|d| d.name == *dev)
            .map_or((0.0, 0.0), |d| {
                (d.read_bytes_per_sec, d.write_bytes_per_sec)
            })
    } else {
        // Aggregate physical disks only when present so stacked LUKS+LVM `dm-*` volumes
        // never triple-count storage throughput in the top bar.
        let has_physical = snapshot
            .storage
            .disks
            .iter()
            .any(|d| d.kind != DiskKind::Virtual);
        snapshot
            .storage
            .disks
            .iter()
            .filter(|d| !has_physical || d.kind != DiskKind::Virtual)
            .fold((0.0, 0.0), |(r, w), d| {
                (r + d.read_bytes_per_sec, w + d.write_bytes_per_sec)
            })
    };

    let mount_usage = cfg
        .show_mount_usage
        .then(|| {
            let target_mp = cfg.mount_point.as_deref().unwrap_or("/");
            snapshot
                .storage
                .mounts
                .iter()
                .find(|m| m.mount_point == target_mp)
                .or_else(|| snapshot.storage.mounts.first())
                .map(|m| m.usage_percent)
        })
        .flatten();

    let mount_sev = mount_usage.map_or(AlertSeverity::Normal, |v| {
        config.alerts.disk_usage.evaluate_high(v)
    });
    let metric_input = mount_usage.map(|v| {
        MetricThresholdInput::new(
            v,
            config.alerts.disk_usage.warn,
            config.alerts.disk_usage.critical,
        )
    });

    let ov = merged_override(&config.theme, ModuleId::Storage);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(ModuleId::Storage, &ov, metric_input);
    let icon_color = severity_accent_color(&colors, colors.icon, mount_sev, icon_threshold);
    let stroke_color =
        severity_accent_color(&colors, colors.graph_stroke, mount_sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_read {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_storage_rate(
                '↓',
                read_bps,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            colors.primary_text,
        );
    }
    if cfg.show_write {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_storage_rate(
                '↑',
                write_bps,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            colors.secondary_text,
        );
    }
    if cfg.show_mount_usage {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(mount_usage, 0),
            severity_text_color(&colors, mount_sev, text_threshold),
        );
    }

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_autoscale_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.disk_read_bytes_per_sec + pt.disk_write_bytes_per_sec,
        ),
        other => {
            let ratio = if let Some(mp) = mount_usage {
                mp / 100.0
            } else {
                // Soft log scale against 1 GiB/s peak for compact bar/ring visualization.
                let total = (read_bps + write_bps).max(0.0);
                #[allow(clippy::cast_possible_truncation)]
                let r = ((1.0 + total).ln() / (1.0 + 1024.0 * 1024.0 * 1024.0_f64).ln()) as f32;
                r.clamp(0.0, 1.0)
            };
            build_level_visual(other, ratio, stroke_color, colors.pill_border)
        }
    };

    finalize_pill(
        idx,
        TabId::Storage,
        true,
        cfg.show_icon.then_some((PulseIcon::Storage, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Storage,
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_network_pill(
    idx: usize,
    cfg: &NetworkPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Network,
            cfg.stacked_two_line,
            PillLabelKind::Network,
        );
    }
    let (rx_bps, tx_bps, wifi_signal) = if let Some(ref nic) = cfg.nic_filter {
        snapshot
            .network
            .interfaces
            .iter()
            .find(|i| i.name == *nic)
            .map_or((0.0, 0.0, None), |i| {
                (
                    i.rx_bytes_per_sec,
                    i.tx_bytes_per_sec,
                    i.wifi.as_ref().and_then(|w| w.signal_percent),
                )
            })
    } else {
        let wifi = snapshot
            .network
            .interfaces
            .iter()
            .filter(|i| !i.is_virtual)
            .find_map(|i| i.wifi.as_ref().and_then(|w| w.signal_percent));
        (
            snapshot.network.total_rx_bytes_per_sec,
            snapshot.network.total_tx_bytes_per_sec,
            wifi,
        )
    };

    let visible = cfg
        .effective_auto_hide_below_kbs()
        .is_none_or(|thresh_kbs| (rx_bps + tx_bps) / 1_000.0 >= f64::from(thresh_kbs));
    if !visible {
        return transient_hidden_pill(
            idx,
            TabId::Network,
            cfg.stacked_two_line,
            PillLabelKind::Network,
        );
    }

    let ov = merged_override(&config.theme, ModuleId::Network);
    let colors = colors_cache.resolve_module(ModuleId::Network, &ov, None);
    let resolver = colors_cache.resolver();
    let effective_bg = colors.pill_bg.alpha_blend_over(resolver.theme().bg_base);
    let min_ratio = f64::from(config.theme.effective_min_contrast_ratio());

    // Respect explicit user global/module text overrides; otherwise default to the
    // distinct palette NetworkDown / NetworkUp swatches with WCAG contrast guard.
    let down_color = if ov.primary_text.is_some() {
        colors.primary_text
    } else {
        let raw_down = resolver.palette().swatch(PresetSwatch::NetworkDown);
        if config.theme.contrast_guard_enabled {
            auto_adjust_contrast(raw_down, effective_bg, min_ratio)
        } else {
            raw_down
        }
    };
    let up_color = if ov.secondary_text.is_some() {
        colors.secondary_text
    } else {
        let raw_up = resolver.palette().swatch(PresetSwatch::NetworkUp);
        if config.theme.contrast_guard_enabled {
            auto_adjust_contrast(raw_up, effective_bg, min_ratio)
        } else {
            raw_up
        }
    };

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_down {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_net_rate(
                '↓',
                rx_bps,
                config.units.net,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            down_color,
        );
    }
    if cfg.show_up {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_net_rate(
                '↑',
                tx_bps,
                config.units.net,
                config.units.size_standard,
                cfg.decimal_places,
            ),
            up_color,
        );
    }
    if cfg.show_wifi_signal {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(wifi_signal.map(f32::from), 0),
            colors.secondary_text,
        );
    }

    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_autoscale_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            colors.graph_stroke,
            colors.graph_fill_alpha,
            |pt| pt.net_rx_bytes_per_sec + pt.net_tx_bytes_per_sec,
        ),
        other => {
            let total = (rx_bps + tx_bps).max(0.0);
            #[allow(clippy::cast_possible_truncation)]
            let ratio = ((1.0 + total).ln() / (1.0 + 125_000_000.0_f64).ln()) as f32;
            build_level_visual(
                other,
                ratio.clamp(0.0, 1.0),
                colors.graph_stroke,
                colors.pill_border,
            )
        }
    };

    finalize_pill(
        idx,
        TabId::Network,
        true,
        cfg.show_icon.then_some((PulseIcon::Network, colors.icon)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Network,
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn build_battery_pill(
    idx: usize,
    cfg: &BatteryPillConfig,
    snapshot: &SystemSnapshot,
    history_60s: &RingBuffer<HistoryPoint>,
    config: &PulseConfig,
    colors_cache: &mut FrameColorCache<'_>,
) -> (PanelPillModel, ItemRenderKey) {
    if !cfg.enabled {
        return disabled_pill(
            idx,
            TabId::Power,
            cfg.stacked_two_line,
            PillLabelKind::Battery,
        );
    }
    let present_bats: Vec<&BatterySnapshot> = snapshot
        .power
        .batteries
        .iter()
        .filter(|b| b.present)
        .collect();
    let Some(first_bat) = present_bats.first().copied() else {
        if is_unsampled_snapshot(snapshot) {
            return transient_hidden_pill(
                idx,
                TabId::Power,
                cfg.stacked_two_line,
                PillLabelKind::Battery,
            );
        }
        return hidden_pill(
            idx,
            TabId::Power,
            cfg.stacked_two_line,
            PillLabelKind::Battery,
        );
    };

    // Combine multi-battery laptops (e.g. ThinkPad Power Bridge) cleanly via energy-weighted
    // percentage and summed power draw.
    let (capacity_percent, power_watts, status, eta_secs) =
        summarize_present_batteries(&present_bats, first_bat);

    let ac_online = snapshot.power.ac_online == Some(true);
    let is_full_on_ac =
        ac_online && (status == BatteryStatus::Full || capacity_percent.is_some_and(|c| c >= 99.5));
    if cfg.hide_when_full_on_ac && is_full_on_ac {
        return transient_hidden_pill(
            idx,
            TabId::Power,
            cfg.stacked_two_line,
            PillLabelKind::Battery,
        );
    }

    let discharging = !ac_online && status != BatteryStatus::Charging;
    let sev = capacity_percent.map_or(AlertSeverity::Normal, |cap| {
        if discharging {
            config.alerts.battery_low.evaluate_low(cap)
        } else {
            AlertSeverity::Normal
        }
    });
    let metric_input = capacity_percent.and_then(|cap| {
        discharging.then(|| {
            MetricThresholdInput::new(
                cap,
                config.alerts.battery_low.warn,
                config.alerts.battery_low.critical,
            )
        })
    });

    let ov = merged_override(&config.theme, ModuleId::Battery);
    let icon_threshold = is_threshold_spec(ov.icon.as_ref());
    let stroke_threshold = is_threshold_spec(ov.graph_stroke.as_ref());
    let text_threshold = is_threshold_spec(ov.primary_text.as_ref());

    let colors = colors_cache.resolve_module(ModuleId::Battery, &ov, metric_input);
    let icon_kind = if status == BatteryStatus::Charging {
        PulseIcon::BatteryCharging
    } else {
        PulseIcon::Battery
    };
    let icon_color = severity_accent_color(&colors, colors.icon, sev, icon_threshold);
    let stroke_color = severity_accent_color(&colors, colors.graph_stroke, sev, stroke_threshold);

    let mut segments = [PillSegment::default(); MAX_PILL_SEGMENTS];
    let mut seg_count = 0;

    if cfg.show_percent {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_percent(capacity_percent, 0),
            severity_text_color(&colors, sev, text_threshold),
        );
    }
    if cfg.show_watts {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_watts(power_watts, cfg.decimal_places),
            colors.secondary_text,
        );
    }
    if cfg.show_time_remaining {
        push_segment(
            &mut segments,
            &mut seg_count,
            fmt_duration_short(eta_secs),
            colors.secondary_text,
        );
    }

    let ratio = capacity_percent.unwrap_or(0.0) / 100.0;
    let (visual, visual_key) = match cfg.visual {
        PillVisual::SparklineArea | PillVisual::SparklineLine => build_percent_sparkline(
            history_60s,
            cfg.visual == PillVisual::SparklineArea,
            stroke_color,
            colors.graph_fill_alpha,
            |pt| pt.battery_percent.map(|p| p / 100.0),
        ),
        other => build_level_visual(other, ratio, stroke_color, colors.pill_border),
    };

    finalize_pill(
        idx,
        TabId::Power,
        true,
        cfg.show_icon.then_some((icon_kind, icon_color)),
        parse_label(cfg.label.as_deref(), colors.secondary_text),
        seg_count,
        &segments,
        cfg.stacked_two_line,
        &colors,
        visual,
        visual_key,
        PillLabelKind::Battery,
    )
}

fn summarize_present_batteries(
    present_bats: &[&BatterySnapshot],
    first: &BatterySnapshot,
) -> (Option<f32>, Option<f32>, BatteryStatus, Option<u64>) {
    if present_bats.len() == 1 {
        let eta = if first.status == BatteryStatus::Charging {
            first.time_to_full_secs
        } else {
            first.time_to_empty_secs
        };
        return (first.capacity_percent, first.power_watts, first.status, eta);
    }

    let mut energy_now_sum = 0.0_f64;
    let mut energy_full_sum = 0.0_f64;
    let mut all_have_energy = true;
    let mut pct_sum = 0.0_f64;
    let mut pct_count = 0_u32;
    let mut power_sum = 0.0_f64;
    let mut any_power = false;
    let mut any_charging = false;
    let mut any_discharging = false;
    let mut all_full = true;

    for bat in present_bats {
        match (bat.energy_now_wh, bat.energy_full_wh) {
            (Some(now), Some(full)) if now.is_finite() && full.is_finite() && full > 0.0 => {
                energy_now_sum += f64::from(now.max(0.0));
                energy_full_sum += f64::from(full);
            }
            _ => all_have_energy = false,
        }
        if let Some(pct) = bat.capacity_percent
            && pct.is_finite()
        {
            pct_sum += f64::from(pct.clamp(0.0, 100.0));
            pct_count = pct_count.saturating_add(1);
        }
        if let Some(w) = bat.power_watts
            && w.is_finite()
        {
            power_sum += f64::from(w.max(0.0));
            any_power = true;
        }
        if bat.status == BatteryStatus::Charging {
            any_charging = true;
        }
        if bat.status == BatteryStatus::Discharging {
            any_discharging = true;
        }
        if bat.status != BatteryStatus::Full {
            all_full = false;
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    let capacity_percent = if all_have_energy && energy_full_sum > 0.0 {
        Some(((energy_now_sum / energy_full_sum) * 100.0).clamp(0.0, 100.0) as f32)
    } else if pct_count > 0 {
        Some((pct_sum / f64::from(pct_count)).clamp(0.0, 100.0) as f32)
    } else {
        first.capacity_percent
    };

    #[allow(clippy::cast_possible_truncation)]
    let power_watts = any_power.then_some(power_sum as f32);

    let status = if any_charging {
        BatteryStatus::Charging
    } else if any_discharging {
        BatteryStatus::Discharging
    } else if all_full {
        BatteryStatus::Full
    } else {
        first.status
    };

    let eta = if status == BatteryStatus::Charging && all_have_energy && power_sum > 0.05 {
        let rem_wh = (energy_full_sum - energy_now_sum).max(0.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Some(((rem_wh / power_sum) * 3_600.0).round() as u64)
    } else if status == BatteryStatus::Discharging && all_have_energy && power_sum > 0.05 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Some(((energy_now_sum / power_sum) * 3_600.0).round() as u64)
    } else if status == BatteryStatus::Charging {
        present_bats.iter().find_map(|b| b.time_to_full_secs)
    } else {
        present_bats.iter().find_map(|b| b.time_to_empty_secs)
    };

    (capacity_percent, power_watts, status, eta)
}

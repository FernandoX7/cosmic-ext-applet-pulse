// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

use super::*;
use pulse_config::{ColorSpec, ModuleColorOverride, ModuleId, PulseConfig};
use pulse_config::{PaletteId, ThemeContext, WCAG_LARGE_AA, contrast_ratio};
use pulse_telemetry::{MemorySnapshot, SwapDeviceKind};
use pulse_telemetry::{SwapDeviceSnapshot, SystemSnapshot, ZramSnapshot};

use crate::widgets::charts::OverviewChartCaches;

const GIB_KIB: u64 = 1024 * 1024;
const MIB_BYTES: u64 = 1024 * 1024;
const GIB_BYTES: u64 = 1024 * 1024 * 1024;

#[test]
fn memory_breakdown_zero_total_is_safe() {
    let b = compute_memory_breakdown(&MemorySnapshot::default());
    assert_eq!(b.total_kib, 0);
    assert_eq!(b.active_kib, 0);
    assert_eq!(b.cache_kib, 0);
    assert_eq!(b.free_kib, 0);
    assert_eq!(b.active_frac, 0.0);
    assert_eq!(b.cache_frac, 0.0);
    assert_eq!(b.free_frac, 0.0);
    assert!(b.active_frac + b.cache_frac <= 1.0);
    assert_eq!(b.usage_percent, None);
}

#[test]
fn memory_breakdown_partitions_cleanly_without_double_counting_shmem_or_cache() {
    // Realistic 64 GiB Linux `/proc/meminfo` snapshot where `Cached` includes `Shmem`
    // and total cache + buffers + SReclaimable slightly exceeds `MemAvailable - MemFree`.
    let total = 64 * GIB_KIB;
    let free = 12 * GIB_KIB;
    let available = 42 * GIB_KIB;
    let used = total - available; // 22 GiB
    let mem = MemorySnapshot {
        total_kib: total,
        free_kib: free,
        available_kib: available,
        used_kib: used,
        buffers_kib: 2 * GIB_KIB,
        cached_kib: 28 * GIB_KIB,
        shmem_kib: 3 * GIB_KIB,
        slab_reclaimable_kib: 5 * GIB_KIB,
        usage_percent: 34.375,
        ..Default::default()
    };

    let b = compute_memory_breakdown(&mem);
    assert_eq!(b.active_kib, 22 * GIB_KIB);
    // Remaining = 42 GiB, Free = 12 GiB => cache ceiling = 30 GiB;
    // raw reclaimable = (28 - 3) + 2 + 5 = 32 GiB, clamped to 30 GiB so Free stays 12 GiB.
    assert_eq!(b.cache_kib, 30 * GIB_KIB);
    assert_eq!(b.free_kib, 12 * GIB_KIB);
    assert_eq!(b.active_kib + b.cache_kib + b.free_kib, total);
    assert!(b.active_frac + b.cache_frac <= 1.0);
    assert!((b.active_frac + b.cache_frac + b.free_frac - 1.0).abs() < 1e-5);
    assert_eq!(b.usage_percent, Some(34.375));
}

#[test]
fn memory_breakdown_subtracts_shmem_when_below_cache_ceiling() {
    // Total = 32 GiB, Active = 10 GiB, Remaining = 22 GiB, MemFree = 10 GiB -> ceiling = 12 GiB.
    // Cached = 10 GiB including 4 GiB Shmem + 1 GiB Buffers + 1 GiB SReclaimable -> 8 GiB cache.
    let mem = MemorySnapshot {
        total_kib: 32 * GIB_KIB,
        used_kib: 10 * GIB_KIB,
        available_kib: 22 * GIB_KIB,
        free_kib: 10 * GIB_KIB,
        cached_kib: 10 * GIB_KIB,
        shmem_kib: 4 * GIB_KIB,
        buffers_kib: GIB_KIB,
        slab_reclaimable_kib: GIB_KIB,
        usage_percent: 31.25,
        ..Default::default()
    };

    let b = compute_memory_breakdown(&mem);
    assert_eq!(b.active_kib, 10 * GIB_KIB);
    assert_eq!(b.cache_kib, 8 * GIB_KIB);
    assert_eq!(b.free_kib, 14 * GIB_KIB);
    assert_eq!(b.active_kib + b.cache_kib + b.free_kib, 32 * GIB_KIB);
    assert!(b.active_frac + b.cache_frac <= 1.0);
}

#[test]
fn memory_breakdown_clamps_overshoot_and_non_finite_usage() {
    let mem = MemorySnapshot {
        total_kib: 16 * GIB_KIB,
        used_kib: 20 * GIB_KIB,
        free_kib: 4 * GIB_KIB,
        cached_kib: 2 * GIB_KIB,
        shmem_kib: 5 * GIB_KIB,
        usage_percent: f32::NAN,
        ..Default::default()
    };

    let b = compute_memory_breakdown(&mem);
    assert_eq!(b.active_kib, 16 * GIB_KIB);
    assert_eq!(b.cache_kib, 0);
    assert_eq!(b.free_kib, 0);
    assert!((b.active_frac - 1.0).abs() < f32::EPSILON);
    assert_eq!(b.cache_frac, 0.0);
    assert_eq!(b.free_frac, 0.0);
    assert!(b.active_frac + b.cache_frac <= 1.0);
    assert_eq!(b.usage_percent, Some(100.0));
}

#[test]
fn zram_aggregation_computes_byte_weighted_ratio_and_ignores_unconfigured_devices() {
    let mem = MemorySnapshot {
        zram_devices: vec![
            ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 8 * GIB_BYTES,
                orig_data_size_bytes: 600 * MIB_BYTES,
                compr_data_size_bytes: 200 * MIB_BYTES, // 3.0x
                mem_used_total_bytes: 215 * MIB_BYTES,
                ..Default::default()
            },
            ZramSnapshot {
                name: String::from("zram1"),
                disksize_bytes: 8 * GIB_BYTES,
                orig_data_size_bytes: 400 * MIB_BYTES,
                compr_data_size_bytes: 100 * MIB_BYTES, // 4.0x
                mem_used_total_bytes: 110 * MIB_BYTES,
                ..Default::default()
            },
            // Uninitialized kernel zram slot with zero size/usage must be ignored.
            ZramSnapshot {
                name: String::from("zram2"),
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let zram = aggregate_zram(&mem);
    assert!(zram.present);
    assert_eq!(zram.device_count, 2);
    assert_eq!(zram.disksize_bytes, 16 * GIB_BYTES);
    assert_eq!(zram.orig_bytes, 1000 * MIB_BYTES);
    assert_eq!(zram.compr_bytes, 300 * MIB_BYTES);
    assert_eq!(zram.mem_used_bytes, 325 * MIB_BYTES);

    // Byte-weighted ratio = 1000 / 300 = 3.333... (NOT unweighted average 3.5).
    let ratio = zram.compression_ratio.expect("weighted ratio present");
    assert!((ratio - (10.0 / 3.0)).abs() < 1e-4);
    assert_eq!(format_zram_ratio(Some(ratio)), "3.3×");
    assert_eq!(format_zram_ratio(Some(9.96)), "10×");
    assert_eq!(format_zram_ratio(Some(142.0)), "99+×");
    assert_eq!(format_zram_ratio(None), "--×");
    assert_eq!(format_zram_ratio(Some(f32::NAN)), "--×");
}

#[test]
fn zram_same_filled_pages_with_zero_compressed_bytes_never_divide_by_zero() {
    let mem = MemorySnapshot {
        zram_devices: vec![ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 4 * GIB_BYTES,
            orig_data_size_bytes: 128 * MIB_BYTES,
            compr_data_size_bytes: 0,
            same_pages: 32_768,
            ..Default::default()
        }],
        ..Default::default()
    };

    let zram = aggregate_zram(&mem);
    assert!(zram.present);
    assert_eq!(zram.orig_bytes, 128 * MIB_BYTES);
    assert_eq!(zram.compression_ratio, None);
    assert_eq!(format_zram_ratio(zram.compression_ratio), "--×");
}

fn test_palette_and_config() -> (PulseConfig, MemoryCardPalette) {
    let config = PulseConfig::default();
    let caches = OverviewChartCaches::new();
    let snap = SystemSnapshot::default();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let palette = resolve_memory_palette(&ctx, &MemoryBreakdown::default());
    (config, palette)
}

fn sample_zram_only_mem() -> MemorySnapshot {
    MemorySnapshot {
        swap_total_kib: 16 * GIB_KIB,
        swap_used_kib: 2 * GIB_KIB,
        swap_devices: vec![SwapDeviceSnapshot {
            path: String::from("/dev/zram0"),
            kind: SwapDeviceKind::Zram,
            size_kib: 16 * GIB_KIB,
            used_kib: 2 * GIB_KIB,
            priority: 100,
        }],
        zram_devices: vec![ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 16 * GIB_BYTES,
            orig_data_size_bytes: 2 * GIB_BYTES,
            compr_data_size_bytes: 660 * MIB_BYTES,
            mem_used_total_bytes: 700 * MIB_BYTES,
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn swap_topology_handles_no_swap_and_zram_only_states() {
    let (config, palette) = test_palette_and_config();

    // 1. No swap at all.
    let no_swap = summarize_swap(&MemorySnapshot::default());
    assert!(!no_swap.zram.present);
    assert_eq!(no_swap.topology, SwapTopology::NoSwap);
    assert_eq!(no_swap.combined_total_kib, 0);
    let no_zram_row = build_zram_row_model(&no_swap.zram, &palette, SizeStandard::Iec);
    let no_disk_row = build_disk_swap_row_model(&no_swap.topology, &palette, &config);
    assert_eq!(no_zram_row.badge_label, "Off");
    assert_eq!(no_disk_row.badge_label, "No swap");

    // 2. ZRAM-only (standard Pop!_OS ZRAM without disk swapfile).
    let zram_only = summarize_swap(&sample_zram_only_mem());
    assert!(zram_only.zram.present);
    assert_eq!(zram_only.topology, SwapTopology::ZramOnly);
    assert_eq!(zram_only.bar_secondary_ratio, None);
    assert!((zram_only.bar_primary_ratio - 0.125).abs() < 1e-4);
    let z_row = build_zram_row_model(&zram_only.zram, &palette, SizeStandard::Iec);
    let d_row = build_disk_swap_row_model(&zram_only.topology, &palette, &config);
    assert_eq!(z_row.detail_text.as_deref(), Some("2.0GiB"));
    assert_eq!(z_row.badge_label, "3.1×");
    assert_eq!(d_row.badge_label, "ZRAM only");

    // 3. Configured ZRAM with 0 bytes used displays `Idle` badge and disksize.
    let idle_zram_mem = MemorySnapshot {
        zram_devices: vec![ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 16 * GIB_BYTES,
            ..Default::default()
        }],
        ..Default::default()
    };
    let idle_zram = summarize_swap(&idle_zram_mem);
    let idle_z_row = build_zram_row_model(&idle_zram.zram, &palette, SizeStandard::Iec);
    assert_eq!(idle_z_row.detail_text.as_deref(), Some("16GiB"));
    assert_eq!(idle_z_row.badge_label, "Idle");
}

#[test]
fn swap_topology_handles_disk_swapfile_partition_and_mixed_badges() {
    let (config, palette) = test_palette_and_config();

    // 1. ZRAM + idle disk `/swapfile`.
    let mut zram_plus_idle_file = sample_zram_only_mem();
    zram_plus_idle_file.swap_total_kib = 24 * GIB_KIB;
    zram_plus_idle_file.swap_devices.push(SwapDeviceSnapshot {
        path: String::from("/swapfile"),
        kind: SwapDeviceKind::File,
        size_kib: 8 * GIB_KIB,
        used_kib: 0,
        priority: -2,
    });
    let hybrid_idle = summarize_swap(&zram_plus_idle_file);
    assert!(matches!(
        hybrid_idle.topology,
        SwapTopology::DiskSwap {
            label: DiskSwapLabel::Swapfile,
            used_kib: 0,
            total_kib,
            device_count: 1,
            ..
        } if total_kib == 8 * GIB_KIB
    ));
    assert_eq!(hybrid_idle.bar_secondary_ratio, Some(0.0));
    let d_idle_row = build_disk_swap_row_model(&hybrid_idle.topology, &palette, &config);
    assert_eq!(d_idle_row.row_label, "Swapfile");
    assert_eq!(d_idle_row.detail_text.as_deref(), Some("8GiB"));
    assert_eq!(d_idle_row.badge_label, "Idle");

    // 2. ZRAM + high/critical disk `/swapfile` escalation.
    let mut zram_plus_crit_file = zram_plus_idle_file.clone();
    zram_plus_crit_file.swap_devices[1].used_kib = 7_600 * 1024; // ~92.8% of 8 GiB
    zram_plus_crit_file.swap_used_kib = 2 * GIB_KIB + 7_600 * 1024;
    let hybrid_crit = summarize_swap(&zram_plus_crit_file);
    let sec_ratio = hybrid_crit
        .bar_secondary_ratio
        .expect("hybrid bar has secondary disk swap ratio");
    assert!(sec_ratio > 0.0);
    assert!(hybrid_crit.bar_primary_ratio + sec_ratio <= 1.0);
    let d_crit_row = build_disk_swap_row_model(&hybrid_crit.topology, &palette, &config);
    assert_eq!(d_crit_row.row_label, "Swapfile");
    assert_eq!(d_crit_row.badge_label, "Crit");
    assert_eq!(d_crit_row.badge_color, palette.critical);

    // 3. Swap partition only (no ZRAM).
    let part_only_mem = MemorySnapshot {
        swap_total_kib: 16 * GIB_KIB,
        swap_used_kib: 4 * GIB_KIB,
        swap_usage_percent: 25.0,
        swap_devices: vec![SwapDeviceSnapshot {
            path: String::from("/dev/nvme0n1p4"),
            kind: SwapDeviceKind::Partition,
            size_kib: 16 * GIB_KIB,
            used_kib: 4 * GIB_KIB,
            priority: -2,
        }],
        ..Default::default()
    };
    let part_only = summarize_swap(&part_only_mem);
    assert!(!part_only.zram.present);
    assert_eq!(part_only.bar_secondary_ratio, None);
    assert!((part_only.bar_primary_ratio - 0.25).abs() < 1e-4);
    let d_part_row = build_disk_swap_row_model(&part_only.topology, &palette, &config);
    assert_eq!(d_part_row.row_label, "Swap Part");
    assert_eq!(d_part_row.detail_text.as_deref(), Some("4.0/16GiB"));
    assert_eq!(d_part_row.badge_label, "Active");

    // 4. Mixed swapfile + swap partition -> `Disk Swap`.
    let mut mixed_disk = zram_plus_idle_file;
    mixed_disk.swap_devices.push(SwapDeviceSnapshot {
        path: String::from("/dev/dm-0"),
        kind: SwapDeviceKind::Partition,
        size_kib: 8 * GIB_KIB,
        used_kib: 12 * GIB_KIB, // 12 / 16 GiB = 75% -> Warn (`High`)
        priority: -3,
    });
    let mixed = summarize_swap(&mixed_disk);
    let d_mixed_row = build_disk_swap_row_model(&mixed.topology, &palette, &config);
    assert_eq!(d_mixed_row.row_label, "Disk Swap");
    assert_eq!(d_mixed_row.badge_label, "High");
    assert_eq!(d_mixed_row.badge_color, palette.warn);
}

#[test]
fn swap_topology_meminfo_fallback_distinguishes_zram_only_vs_extra_disk_swap() {
    // When `/proc/swaps` is empty, ZRAM `disksize` (within 64 KiB header slack) => ZramOnly.
    let zram_only_fallback = MemorySnapshot {
        swap_total_kib: 8 * GIB_KIB - 4,
        swap_used_kib: GIB_KIB,
        zram_devices: vec![ZramSnapshot {
            name: String::from("zram0"),
            disksize_bytes: 8 * GIB_BYTES,
            orig_data_size_bytes: GIB_BYTES,
            compr_data_size_bytes: 340 * MIB_BYTES,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(
        summarize_swap(&zram_only_fallback).topology,
        SwapTopology::ZramOnly
    );

    // Extra capacity beyond ZRAM disksize => DiskSwap with remainder total.
    let mut with_extra_disk = zram_only_fallback;
    with_extra_disk.swap_total_kib = 16 * GIB_KIB;
    with_extra_disk.swap_used_kib = 3 * GIB_KIB;
    assert!(matches!(
        summarize_swap(&with_extra_disk).topology,
        SwapTopology::DiskSwap {
            label: DiskSwapLabel::DiskSwap,
            used_kib,
            total_kib,
            ..
        } if used_kib == 2 * GIB_KIB && total_kib == 8 * GIB_KIB
    ));
}

#[test]
fn palette_resolution_keeps_cache_distinct_and_escalates_memory_thresholds() {
    let caches = OverviewChartCaches::new();
    let snap = SystemSnapshot::default();
    let normal_breakdown = MemoryBreakdown {
        total_kib: 32 * GIB_KIB,
        active_kib: 16 * GIB_KIB,
        cache_kib: 8 * GIB_KIB,
        free_kib: 8 * GIB_KIB,
        active_frac: 0.5,
        cache_frac: 0.25,
        free_frac: 0.25,
        usage_percent: Some(50.0),
    };

    for palette_id in PaletteId::ALL {
        for theme_ctx in [ThemeContext::cosmic_dark(), ThemeContext::cosmic_light()] {
            let mut config = PulseConfig::default();
            config.theme.palette = palette_id;
            let ctx = OverviewContext::new(&config, &snap, &[], theme_ctx, &caches, false);
            let resolved = resolve_memory_palette(&ctx, &normal_breakdown);
            assert_ne!(
                resolved.cache_arc, resolved.active_arc,
                "cache_arc collided with active_arc for {palette_id:?} (is_dark={})",
                theme_ctx.is_dark
            );
            assert!(
                rgb_l1_distance(resolved.cache_arc, resolved.active_arc) >= 40,
                "insufficient separation between active and cache arcs for {palette_id:?}"
            );
            let module_colors = ctx.module_colors(ModuleId::Memory, None);
            let effective_bg = module_colors.pill_bg.alpha_blend_over(theme_ctx.bg_base);
            assert!(
                contrast_ratio(resolved.cache_arc, effective_bg) >= WCAG_LARGE_AA,
                "cache_arc failed WCAG graphical contrast for {palette_id:?}"
            );
        }
    }

    // Verify Warn (>= 80%) and Critical (>= 92%) escalation on default thresholds.
    let config = PulseConfig::default();
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );

    let normal_pal = resolve_memory_palette(&ctx, &normal_breakdown);
    assert_eq!(normal_pal.card_accent_border, None);

    let warn_pal = resolve_memory_palette(
        &ctx,
        &MemoryBreakdown {
            usage_percent: Some(85.0),
            ..normal_breakdown
        },
    );
    assert_eq!(warn_pal.card_accent_border, Some(warn_pal.warn));
    assert_eq!(warn_pal.active_arc, warn_pal.warn);
    assert_eq!(warn_pal.hero_value_text, warn_pal.warn);

    let crit_pal = resolve_memory_palette(
        &ctx,
        &MemoryBreakdown {
            usage_percent: Some(95.0),
            ..normal_breakdown
        },
    );
    assert_eq!(crit_pal.card_accent_border, Some(crit_pal.critical));
    assert_eq!(crit_pal.active_arc, crit_pal.critical);
    assert_eq!(crit_pal.hero_value_text, crit_pal.critical);
}

#[test]
fn a11y_description_and_view_honor_iec_si_and_render_without_panicking() {
    let caches = OverviewChartCaches::new();

    // Sampling (empty) snapshot.
    let empty_snap = SystemSnapshot::default();
    let mut config = PulseConfig::default();
    let empty_ctx = OverviewContext::new(
        &config,
        &empty_snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let _ = view(&empty_ctx);
    let empty_desc = build_a11y_description(
        &compute_memory_breakdown(&empty_snap.memory),
        &summarize_swap(&empty_snap.memory),
        SizeStandard::Iec,
    );
    assert!(empty_desc.contains("sampling"));

    // Populated hybrid ZRAM + Swapfile snapshot rendered under both IEC and SI.
    let populated = SystemSnapshot {
        memory: MemorySnapshot {
            total_kib: 32 * GIB_KIB,
            free_kib: 8 * GIB_KIB,
            available_kib: 14 * GIB_KIB,
            used_kib: 18 * GIB_KIB,
            cached_kib: 7 * GIB_KIB,
            buffers_kib: GIB_KIB,
            shmem_kib: 2 * GIB_KIB,
            usage_percent: 56.25,
            swap_total_kib: 24 * GIB_KIB,
            swap_used_kib: 2 * GIB_KIB,
            swap_devices: vec![
                SwapDeviceSnapshot {
                    path: String::from("/dev/zram0"),
                    kind: SwapDeviceKind::Zram,
                    size_kib: 16 * GIB_KIB,
                    used_kib: 2 * GIB_KIB,
                    priority: 100,
                },
                SwapDeviceSnapshot {
                    path: String::from("/swapfile"),
                    kind: SwapDeviceKind::File,
                    size_kib: 8 * GIB_KIB,
                    used_kib: 0,
                    priority: -2,
                },
            ],
            zram_devices: vec![ZramSnapshot {
                name: String::from("zram0"),
                disksize_bytes: 16 * GIB_BYTES,
                orig_data_size_bytes: 2 * GIB_BYTES,
                compr_data_size_bytes: 660 * MIB_BYTES,
                mem_used_total_bytes: 700 * MIB_BYTES,
                ..Default::default()
            }],
            ..Default::default()
        },
        ..Default::default()
    };

    let breakdown = compute_memory_breakdown(&populated.memory);
    let swap = summarize_swap(&populated.memory);

    let iec_desc = build_a11y_description(&breakdown, &swap, SizeStandard::Iec);
    assert!(iec_desc.contains("GiB"));
    assert!(iec_desc.contains("3.1×"));
    assert!(iec_desc.contains("Swapfile idle"));

    let si_desc = build_a11y_description(&breakdown, &swap, SizeStandard::Si);
    assert!(si_desc.contains("GB"));
    assert!(!si_desc.contains("GiB"));

    config.units.size_standard = SizeStandard::Si;
    let populated_ctx = OverviewContext::new(
        &config,
        &populated,
        &[],
        ThemeContext::cosmic_light(),
        &caches,
        false,
    );
    let _ = view(&populated_ctx);
}

#[test]
fn custom_threshold_override_drives_active_arc_without_being_clobbered() {
    let caches = OverviewChartCaches::new();
    let snap = SystemSnapshot::default();
    let custom_warn = Rgba8::rgb(0xFF, 0x99, 0x00);
    let mut config = PulseConfig::default();
    config.theme.contrast_guard_enabled = false;
    config.theme.module_overrides.insert(
        ModuleId::Memory,
        ModuleColorOverride {
            graph_stroke: Some(ColorSpec::Threshold {
                normal: Rgba8::rgb(0x22, 0xAA, 0xFF),
                warn: custom_warn,
                critical: Rgba8::rgb(0xFF, 0x22, 0x44),
                mode: pulse_config::ThresholdMode::Step,
            }),
            ..Default::default()
        },
    );
    let ctx = OverviewContext::new(
        &config,
        &snap,
        &[],
        ThemeContext::cosmic_dark(),
        &caches,
        false,
    );
    let breakdown = MemoryBreakdown {
        total_kib: 32 * GIB_KIB,
        active_kib: 27 * GIB_KIB,
        usage_percent: Some(85.0),
        ..Default::default()
    };
    let resolved = resolve_memory_palette(&ctx, &breakdown);
    assert_eq!(resolved.active_arc, custom_warn);
}

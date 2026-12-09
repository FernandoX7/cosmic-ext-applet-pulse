// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Read-only bare-metal telemetry inspector and Hot-Tier latency benchmark for `pulse-telemetry`.
//!
//! Usage:
//! - Default (procfs/sysfs + NVML): `cargo run -p pulse-telemetry --example dump`
//! - Full (+ `UDisks2` SMART, `NetworkManager` Wi-Fi, `system76-power` / `UPower`):
//!   `cargo run -p pulse-telemetry --all-features --example dump`
//! - Optional flags: `--samples <N>` (default 10), `--sleep-ms <N>` (default 250), `--fdinfo`

use std::thread;
use std::time::Duration;

use pulse_telemetry::{
    CoretempMode, CpuSnapshot, DrmGpuSnapshot, HwmonSnapshot, MemorySnapshot, NetworkSnapshot,
    NvidiaGpuSnapshot, PollMask, PowerSnapshot, StorageSnapshot, SweepTimings, TelemetryEngine,
};

const BYTES_PER_MIB: f64 = 1024.0 * 1024.0;
const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const BYTES_PER_TB: f64 = 1_000_000_000_000.0;

struct CliOptions {
    samples: usize,
    sleep_ms: u64,
    include_fdinfo: bool,
}

impl CliOptions {
    fn parse() -> Self {
        let mut opts = Self {
            samples: 10,
            sleep_ms: 250,
            include_fdinfo: false,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--fdinfo" => opts.include_fdinfo = true,
                "--samples" => {
                    if let Some(val) = args.next().and_then(|s| s.parse::<usize>().ok()) {
                        opts.samples = val.max(1);
                    }
                }
                "--sleep-ms" => {
                    if let Some(val) = args.next().and_then(|s| s.parse::<u64>().ok()) {
                        opts.sleep_ms = val;
                    }
                }
                _ => {}
            }
        }
        opts
    }
}

struct LatencyStats {
    samples: usize,
    min_us: u64,
    median_us: u64,
    p95_us: u64,
    max_us: u64,
    last_us: u64,
}

impl LatencyStats {
    fn from_samples(raw: &[u64]) -> Self {
        let last_us = raw.last().copied().unwrap_or(0);
        let mut sorted = raw.to_vec();
        sorted.sort_unstable();
        let len = sorted.len();
        if len == 0 {
            return Self {
                samples: 0,
                min_us: 0,
                median_us: 0,
                p95_us: 0,
                max_us: 0,
                last_us: 0,
            };
        }
        let median_us = sorted[len / 2];
        let p95_idx = ((len.saturating_mul(95)) / 100).min(len - 1);
        Self {
            samples: len,
            min_us: sorted[0],
            median_us,
            p95_us: sorted[p95_idx],
            max_us: sorted[len - 1],
            last_us,
        }
    }
}

fn main() {
    let opts = CliOptions::parse();
    let mut engine = TelemetryEngine::new();
    engine.set_coretemp_mode(CoretempMode::PackageOnly);

    // 1. Warm-up sweep + brief sleep so rate/CPU delta collectors establish a real baseline.
    let _ = engine.sweep_panel_closed();
    if opts.sleep_ms > 0 {
        thread::sleep(Duration::from_millis(opts.sleep_ms));
    }

    // 2. Measure consecutive Hot-Tier (`panel_closed`) sweeps.
    let mut closed_total_us = Vec::with_capacity(opts.samples);
    let mut closed_hot_us = Vec::with_capacity(opts.samples);
    let mut package_only_temp = None;
    let mut last_closed_timings = SweepTimings::default();

    for _ in 0..opts.samples {
        let snap = engine.sweep_panel_closed();
        closed_total_us.push(snap.timings.total_us);
        closed_hot_us.push(snap.timings.hot_tier_us);
        package_only_temp = snap.cpu.coretemp.package_celsius;
        last_closed_timings = snap.timings;
    }

    let total_stats = LatencyStats::from_samples(&closed_total_us);
    let hot_stats = LatencyStats::from_samples(&closed_hot_us);

    // 3. Run full interactive popup sweep (`AllCores` + Warm-Tier hwmon/fans/mounts/top-5 procs).
    engine.set_coretemp_mode(CoretempMode::AllCores);
    let popup_mask = if opts.include_fdinfo {
        PollMask::full()
    } else {
        PollMask::popup_open()
    };
    let _ = engine.sweep(popup_mask);
    if opts.include_fdinfo {
        // Tier-2 `/proc/<pid>/fdinfo` computes engine busy % across two monotonic samples.
        thread::sleep(Duration::from_millis(opts.sleep_ms.clamp(50, 250)));
        let _ = engine.sweep(popup_mask);
    }

    // 4. Refresh Cold-Tier D-Bus sources when compiled with `--features dbus`.
    let dbus_note = run_cold_dbus(&mut engine, popup_mask);

    let snap = engine.latest();

    println!("========================================================================");
    println!(" Pulse Bare-Metal Hardware Telemetry Dump (Read-Only)");
    println!("========================================================================");
    print_timings(
        &total_stats,
        &hot_stats,
        last_closed_timings,
        snap.timings,
        package_only_temp,
        engine.history_60s().len(),
        engine.history_60s().capacity(),
        engine.history_300s().len(),
        engine.history_300s().capacity(),
        &dbus_note,
    );
    print_cpu(&snap.cpu);
    print_memory(&snap.memory);
    print_hwmon(&snap.hwmon);
    print_nvidia_gpus(&snap.nvidia_gpus);
    print_drm_gpus(&snap.drm_gpus);
    print_storage(&snap.storage);
    print_network(&snap.network);
    print_power(&snap.power);
}

#[cfg(feature = "dbus")]
fn run_cold_dbus(engine: &mut TelemetryEngine, mask: PollMask) -> String {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return String::from("dbus: failed to create single-threaded Tokio runtime");
    };

    rt.block_on(async move {
        match pulse_telemetry::dbus::system_bus().await {
            Ok(conn) => {
                let timings = engine.refresh_cold_dbus(&conn, mask).await;
                format!(
                    "dbus: connected (cold refresh completed in {} us)",
                    timings.cold_tier_us
                )
            }
            Err(err) => format!("dbus: system bus unavailable ({err})"),
        }
    })
}

#[cfg(not(feature = "dbus"))]
fn run_cold_dbus(_engine: &mut TelemetryEngine, _mask: PollMask) -> String {
    String::from("dbus: disabled (re-run with `--all-features` for SMART, Wi-Fi SSID & profiles)")
}

#[allow(clippy::too_many_arguments)]
fn print_timings(
    total_stats: &LatencyStats,
    hot_stats: &LatencyStats,
    closed: SweepTimings,
    popup: SweepTimings,
    package_only_temp: Option<f32>,
    ring60_len: usize,
    ring60_cap: usize,
    ring300_len: usize,
    ring300_cap: usize,
    dbus_note: &str,
) {
    println!("\n[0] Sweep Timings & History Rings");
    println!(
        "  panel_closed ({} sweeps) total_us : min={} median={} p95={} max={} last={}",
        total_stats.samples,
        total_stats.min_us,
        total_stats.median_us,
        total_stats.p95_us,
        total_stats.max_us,
        total_stats.last_us,
    );
    println!(
        "  panel_closed ({} sweeps) hot_us   : min={} median={} p95={} max={} last={}",
        hot_stats.samples,
        hot_stats.min_us,
        hot_stats.median_us,
        hot_stats.p95_us,
        hot_stats.max_us,
        hot_stats.last_us,
    );
    println!(
        "  panel_closed last breakdown (us)  : cpu={} mem={} nvml={} drm={} disk={} net={} pwr={} hwmon={}",
        closed.cpu_us,
        closed.memory_us,
        closed.nvidia_gpu_us,
        closed.drm_gpu_us,
        closed.storage_us,
        closed.network_us,
        closed.power_us,
        closed.hwmon_us,
    );
    println!(
        "  popup_open breakdown (us)         : total={} hot={} warm={} cold={} | cpu={} mem={} hwmon={} nvml={} drm={} disk={} net={} pwr={}",
        popup.total_us,
        popup.hot_tier_us,
        popup.warm_tier_us,
        popup.cold_tier_us,
        popup.cpu_us,
        popup.memory_us,
        popup.hwmon_us,
        popup.nvidia_gpu_us,
        popup.drm_gpu_us,
        popup.storage_us,
        popup.network_us,
        popup.power_us,
    );
    println!(
        "  PackageOnly coretemp              : {}",
        fmt_opt_f32(package_only_temp, " C"),
    );
    println!(
        "  History rings                     : 60s={ring60_len}/{ring60_cap}, 300s={ring300_len}/{ring300_cap}"
    );
    println!("  Cold-Push / D-Bus                 : {dbus_note}");
}

fn print_cpu(cpu: &CpuSnapshot) {
    println!("\n[1] CPU & Coretemp");
    println!(
        "  Aggregate usage : {}",
        fmt_opt_f32(cpu.usage_percent, "%")
    );
    if let Some(b) = cpu.breakdown {
        println!(
            "  Breakdown       : user={:.1}% sys={:.1}% iowait={:.1}% irq={:.1}% steal={:.1}%",
            b.user_percent, b.system_percent, b.iowait_percent, b.irq_percent, b.steal_percent,
        );
    }
    if let Some(la) = cpu.load_avg {
        println!(
            "  Load average    : {:.2} {:.2} {:.2} (entities {}/{})",
            la.one, la.five, la.fifteen, la.runnable_entities, la.total_entities,
        );
    }
    println!(
        "  Frequency       : avg={} max={} | governor={} driver={} epp={}",
        fmt_opt_f32(cpu.avg_freq_mhz, " MHz"),
        fmt_opt_f32(cpu.max_freq_mhz, " MHz"),
        cpu.governor.as_deref().unwrap_or("n/a"),
        cpu.scaling_driver.as_deref().unwrap_or("n/a"),
        cpu.energy_performance_preference
            .as_deref()
            .unwrap_or("n/a"),
    );
    println!(
        "  Coretemp pkg    : {} (max={} crit={}) | per-core sensors: {}",
        fmt_opt_f32(cpu.coretemp.package_celsius, " C"),
        fmt_opt_f32(cpu.coretemp.package_max_celsius, " C"),
        fmt_opt_f32(cpu.coretemp.package_crit_celsius, " C"),
        cpu.coretemp.core_temps.len(),
    );
    if !cpu.coretemp.core_temps.is_empty() {
        let summary: Vec<String> = cpu
            .coretemp
            .core_temps
            .iter()
            .map(|c| format!("{}(t{})={:.0}C", c.label, c.index, c.celsius))
            .collect();
        println!("  Coretemp cores  : {}", summary.join(", "));
    }
    println!("  Logical cores   : {} detected", cpu.cores.len());
    for chunk in cpu.cores.chunks(6) {
        let row: Vec<String> = chunk
            .iter()
            .map(|c| {
                let util = c
                    .usage_percent
                    .map_or_else(|| String::from("  n/a"), |v| format!("{v:4.1}%"));
                let mhz = c
                    .freq_mhz()
                    .map_or_else(|| String::from("----"), |v| format!("{v:4.0}"));
                format!("c{:02}:{util}@{mhz}MHz", c.core_id)
            })
            .collect();
        println!("    {}", row.join("  "));
    }
    if !cpu.top_processes.is_empty() {
        println!("  Top CPU procs   :");
        for p in &cpu.top_processes {
            println!(
                "    pid={:<7} cpu={:5.1}% threads={:<4} state={} name={}",
                p.pid, p.cpu_percent, p.threads, p.state, p.name,
            );
        }
    }
}

fn print_memory(mem: &MemorySnapshot) {
    println!("\n[2] Memory, Swap & ZRAM");
    println!(
        "  RAM             : {:.2} / {:.2} GiB ({:.1}%) | avail={:.2} GiB free={:.2} GiB",
        mem.used_gib(),
        mem.total_gib(),
        mem.usage_percent,
        kib_to_gib(mem.available_kib),
        kib_to_gib(mem.free_kib),
    );
    println!(
        "  Cache & Kernel  : buffers={:.2} GiB cached={:.2} GiB slab={:.2} GiB (reclaim={:.2} GiB) shmem={:.2} GiB",
        kib_to_gib(mem.buffers_kib),
        kib_to_gib(mem.cached_kib),
        kib_to_gib(mem.slab_kib),
        kib_to_gib(mem.slab_reclaimable_kib),
        kib_to_gib(mem.shmem_kib),
    );
    println!(
        "  Swap total      : {:.2} / {:.2} GiB ({:.1}%)",
        kib_to_gib(mem.swap_used_kib),
        kib_to_gib(mem.swap_total_kib),
        mem.swap_usage_percent,
    );
    for dev in &mem.swap_devices {
        println!(
            "    swap {:?} {:<24} used={:.2} / {:.2} GiB prio={}",
            dev.kind,
            dev.path,
            kib_to_gib(dev.used_kib),
            kib_to_gib(dev.size_kib),
            dev.priority,
        );
    }
    for z in &mem.zram_devices {
        let ratio = z
            .compression_ratio()
            .map_or_else(|| String::from("n/a"), |r| format!("{r:.2}x"));
        println!(
            "    zram {:<8} algo={:<6} disk={:.2} GiB orig={:.2} MiB compr={:.2} MiB mem={:.2} MiB ratio={ratio}",
            z.name,
            z.algorithm.as_deref().unwrap_or("n/a"),
            bytes_to_gib(z.disksize_bytes),
            bytes_to_mib(z.orig_data_size_bytes),
            bytes_to_mib(z.compr_data_size_bytes),
            bytes_to_mib(z.mem_used_total_bytes),
        );
    }
    if !mem.top_processes.is_empty() {
        println!("  Top RAM procs   :");
        for p in &mem.top_processes {
            println!(
                "    pid={:<7} rss={:8.1} MiB ({:4.1}%) shared={:7.1} MiB name={}",
                p.pid,
                kib_to_mib(p.rss_kib),
                p.memory_percent,
                kib_to_mib(p.shared_kib),
                p.name,
            );
        }
    }
}

fn print_hwmon(hwmon: &HwmonSnapshot) {
    println!(
        "\n[3] Hwmon Sensor Tree & Fans ({} chips, {} fans)",
        hwmon.chips.len(),
        hwmon.fans.len(),
    );
    if !hwmon.fans.is_empty() {
        println!("  Fans:");
        for fan in &hwmon.fans {
            println!(
                "    {:<34} {:<16} {:>5} RPM (pwm={})",
                fan.id.canonical_key(),
                fan.label,
                fan.rpm,
                fmt_opt_f32(fan.pwm_percent, "%"),
            );
        }
    }
    for chip in &hwmon.chips {
        println!(
            "  Chip {} [{}] ({}, {:?}): {} sensors",
            chip.chip_name,
            chip.device_id,
            chip.hwmon_dir,
            chip.bus_class,
            chip.sensors.len(),
        );
        for s in &chip.sensors {
            let fault = if s.fault { " FAULT" } else { "" };
            println!(
                "    {:<36} {:<18} val={:>8.2} max={} crit={}{fault}",
                s.id.canonical_key(),
                s.label,
                s.value,
                fmt_opt_f32(s.max, ""),
                fmt_opt_f32(s.crit, ""),
            );
        }
    }
}

fn print_nvidia_gpus(gpus: &[NvidiaGpuSnapshot]) {
    println!("\n[4] NVIDIA GPUs (NVML + RTD3) ({} detected)", gpus.len());
    for g in gpus {
        println!(
            "  gpu{} [{}] {} | driver={} state={:?}",
            g.index,
            g.pci_bus_id,
            g.name,
            g.driver_version.as_deref().unwrap_or("n/a"),
            g.power_state,
        );
        println!(
            "    util: gpu={} mem={} enc={} dec={} | pstate={}",
            fmt_opt_u32(g.gpu_util_percent, "%"),
            fmt_opt_u32(g.memory_util_percent, "%"),
            fmt_opt_u32(g.encoder_util_percent, "%"),
            fmt_opt_u32(g.decoder_util_percent, "%"),
            g.pstate
                .map_or_else(|| String::from("n/a"), |p| format!("P{p}")),
        );
        println!(
            "    vram: {} / {} MiB | temp={} (hotspot={}) | power={} / {} W | clocks: gfx={} mem={}",
            g.vram_used_bytes.map_or_else(
                || String::from("n/a"),
                |b| format!("{:.0}", bytes_to_mib(b))
            ),
            g.vram_total_bytes.map_or_else(
                || String::from("n/a"),
                |b| format!("{:.0}", bytes_to_mib(b))
            ),
            fmt_opt_f32(g.temperature_celsius, " C"),
            fmt_opt_f32(g.hotspot_temp_celsius, " C"),
            fmt_opt_f32(g.power_draw_watts, ""),
            fmt_opt_f32(g.power_limit_watts, ""),
            fmt_opt_u32(g.graphics_clock_mhz, " MHz"),
            fmt_opt_u32(g.memory_clock_mhz, " MHz"),
        );
    }
}

fn print_drm_gpus(gpus: &[DrmGpuSnapshot]) {
    println!("\n[5] DRM Multi-GPU (Intel/AMD) ({} detected)", gpus.len());
    for g in gpus {
        println!(
            "  {} [{}] {:?} (0x{:04x}:0x{:04x}) driver={} state={:?} busy={}",
            g.card_name,
            g.pci_bus_id,
            g.vendor,
            g.vendor_id,
            g.device_id,
            g.driver,
            g.power_state,
            fmt_opt_f32(g.gpu_busy_percent, "%"),
        );
        println!(
            "    freq: act={} cur={} min={} max={} | temp={} power={} fan={}",
            fmt_opt_u32(g.act_freq_mhz, " MHz"),
            fmt_opt_u32(g.cur_freq_mhz, " MHz"),
            fmt_opt_u32(g.min_freq_mhz, " MHz"),
            fmt_opt_u32(g.max_freq_mhz, " MHz"),
            fmt_opt_f32(g.temperature_celsius, " C"),
            fmt_opt_f32(g.power_watts, " W"),
            fmt_opt_u32(g.fan_rpm, " RPM"),
        );
        for gt in &g.gt_freqs {
            println!(
                "    gt{}: act={} cur={} min={} max={} boost={}",
                gt.gt_index,
                fmt_opt_u32(gt.act_freq_mhz, " MHz"),
                fmt_opt_u32(gt.cur_freq_mhz, " MHz"),
                fmt_opt_u32(gt.min_freq_mhz, " MHz"),
                fmt_opt_u32(gt.max_freq_mhz, " MHz"),
                fmt_opt_u32(gt.boost_freq_mhz, " MHz"),
            );
        }
        if g.vram_total_bytes.is_some() || g.gtt_total_bytes.is_some() {
            println!(
                "    vram={} / {} MiB | gtt={} / {} MiB",
                g.vram_used_bytes.map_or_else(
                    || String::from("n/a"),
                    |b| format!("{:.0}", bytes_to_mib(b))
                ),
                g.vram_total_bytes.map_or_else(
                    || String::from("n/a"),
                    |b| format!("{:.0}", bytes_to_mib(b))
                ),
                g.gtt_used_bytes.map_or_else(
                    || String::from("n/a"),
                    |b| format!("{:.0}", bytes_to_mib(b))
                ),
                g.gtt_total_bytes.map_or_else(
                    || String::from("n/a"),
                    |b| format!("{:.0}", bytes_to_mib(b))
                ),
            );
        }
        if !g.fdinfo_engines.is_empty() {
            let eng: Vec<String> = g
                .fdinfo_engines
                .iter()
                .map(|e| format!("{}={:.1}%", e.name, e.busy_percent))
                .collect();
            println!("    fdinfo engines: {}", eng.join(", "));
        }
    }
}

fn print_storage(storage: &StorageSnapshot) {
    println!(
        "\n[6] Storage ({} disks, {} mounts, {} SMART drives)",
        storage.disks.len(),
        storage.mounts.len(),
        storage.smart.len(),
    );
    for d in &storage.disks {
        println!(
            "  disk {:<10} {:?} {:>7.1} GiB | R={:6.2} MiB/s ({:5.0} IOPS) W={:6.2} MiB/s ({:5.0} IOPS) busy={} | {}",
            d.name,
            d.kind,
            bytes_to_gib(d.size_bytes),
            d.read_bytes_per_sec / BYTES_PER_MIB,
            d.read_iops,
            d.write_bytes_per_sec / BYTES_PER_MIB,
            d.write_iops,
            fmt_opt_f32(d.busy_percent, "%"),
            d.model.as_deref().unwrap_or(""),
        );
    }
    for m in &storage.mounts {
        let ro = if m.read_only { " [RO]" } else { "" };
        println!(
            "  mount {:<18} {:<18} ({:<6}) {:>7.1} / {:>7.1} GiB ({:5.1}%){ro}",
            m.mount_point,
            m.device,
            m.fs_type,
            bytes_to_gib(m.used_bytes),
            bytes_to_gib(m.total_bytes),
            m.usage_percent,
        );
    }
    for s in &storage.smart {
        let tbw = s.total_data_written_bytes.map_or_else(
            || String::from("n/a"),
            |b| format!("{:.2} TB", bytes_to_tb(b)),
        );
        let tbr = s.total_data_read_bytes.map_or_else(
            || String::from("n/a"),
            |b| format!("{:.2} TB", bytes_to_tb(b)),
        );
        println!(
            "  SMART {:<10} {:?} healthy={:?} temp={} wear={} spare={} poh={} R={tbr} W={tbw} errs={} | {}",
            s.device_name,
            s.protocol,
            s.healthy,
            fmt_opt_f32(s.temperature_celsius, " C"),
            fmt_opt_u8(s.percentage_used, "%"),
            fmt_opt_u8(s.available_spare_percent, "%"),
            fmt_opt_u64(s.power_on_hours, "h"),
            fmt_opt_u64(s.media_errors, ""),
            s.model.as_deref().unwrap_or(""),
        );
    }
}

fn print_network(net: &NetworkSnapshot) {
    println!(
        "\n[7] Network ({} interfaces | primary={} | phys RX={:.1} KiB/s TX={:.1} KiB/s)",
        net.interfaces.len(),
        net.primary_interface.as_deref().unwrap_or("none"),
        net.total_rx_bytes_per_sec / 1024.0,
        net.total_tx_bytes_per_sec / 1024.0,
    );
    for iface in &net.interfaces {
        let tags = match (iface.is_vpn, iface.is_virtual) {
            (true, _) => "vpn",
            (false, true) => "virt",
            (false, false) => "phys",
        };
        println!(
            "  {:<14} {:<8?} [{:<4}] {:<7?} spd={:<10} drv={:<10} RX={:7.1} KiB/s TX={:7.1} KiB/s (tot {:.1}/{:.1} MiB)",
            iface.name,
            iface.kind,
            tags,
            iface.link_state,
            fmt_opt_u32(iface.speed_mbps, " Mbps"),
            iface.driver.as_deref().unwrap_or("-"),
            iface.rx_bytes_per_sec / 1024.0,
            iface.tx_bytes_per_sec / 1024.0,
            bytes_to_mib(iface.rx_bytes_total),
            bytes_to_mib(iface.tx_bytes_total),
        );
        if let Some(w) = &iface.wifi {
            println!(
                "    Wi-Fi: ssid={} signal={} ({}) freq={} bitrate={}",
                w.ssid.as_deref().unwrap_or("n/a"),
                fmt_opt_u8(w.signal_percent, "%"),
                w.signal_dbm
                    .map_or_else(|| String::from("n/a"), |dbm| format!("{dbm} dBm")),
                fmt_opt_u32(w.frequency_mhz, " MHz"),
                fmt_opt_u32(w.bitrate_kbps, " kbps"),
            );
        }
    }
}

fn print_power(power: &PowerSnapshot) {
    println!(
        "\n[8] Power, Battery & Profiles ({} batteries)",
        power.batteries.len(),
    );
    println!(
        "  AC online={:?} | profile={:?} | graphics={:?} | dgpu_power={:?} | thresholds={:?}",
        power.ac_online,
        power.active_profile,
        power.graphics_mode,
        power.dgpu_power_enabled,
        power.charge_thresholds,
    );
    for b in &power.batteries {
        println!(
            "  {} {:?} present={} cap={} power={} | energy={}/{} Wh (design={} Wh health={}) | V={} I={} cycles={}",
            b.name,
            b.status,
            b.present,
            fmt_opt_f32(b.capacity_percent, "%"),
            fmt_opt_f32(b.power_watts, " W"),
            fmt_opt_f32(b.energy_now_wh, ""),
            fmt_opt_f32(b.energy_full_wh, ""),
            fmt_opt_f32(b.energy_full_design_wh, ""),
            fmt_opt_f32(b.health_percent, "%"),
            fmt_opt_f32(b.voltage_volts, " V"),
            fmt_opt_f32(b.current_amps, " A"),
            fmt_opt_u32(b.cycle_count, ""),
        );
    }
}

fn kib_to_mib(kib: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        kib as f64 / 1024.0
    }
}

fn kib_to_gib(kib: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        kib as f64 / (1024.0 * 1024.0)
    }
}

fn bytes_to_mib(bytes: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        bytes as f64 / BYTES_PER_MIB
    }
}

fn bytes_to_gib(bytes: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        bytes as f64 / BYTES_PER_GIB
    }
}

fn bytes_to_tb(bytes: u64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    {
        bytes as f64 / BYTES_PER_TB
    }
}

fn fmt_opt_f32(val: Option<f32>, suffix: &str) -> String {
    val.map_or_else(|| String::from("n/a"), |v| format!("{v:.1}{suffix}"))
}

fn fmt_opt_u32(val: Option<u32>, suffix: &str) -> String {
    val.map_or_else(|| String::from("n/a"), |v| format!("{v}{suffix}"))
}

fn fmt_opt_u64(val: Option<u64>, suffix: &str) -> String {
    val.map_or_else(|| String::from("n/a"), |v| format!("{v}{suffix}"))
}

fn fmt_opt_u8(val: Option<u8>, suffix: &str) -> String {
    val.map_or_else(|| String::from("n/a"), |v| format!("{v}{suffix}"))
}

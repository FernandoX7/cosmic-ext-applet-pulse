<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse（`cosmic-ext-applet-pulse`）— 性能与发布加固审计

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <strong>简体中文</strong>
</p>

本文档记录了 **Pulse v0.1.0**（`cosmic-ext-applet-pulse`）在 Pop!_OS COSMIC 26.04 生产环境中的实时性能、系统调用、内存/线程泄漏与韧性压力审计结果。下文每一项数据均在真实硬件上的 `cosmic-panel` 中实测获得，无任何估算或推算成分。

---

## 1. 测试硬件、操作系统与构建环境

| 组件 | 实测环境配置 |
| :--- | :--- |
| **整机系统** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX（24 核 / 24 线程） |
| **iGPU** | Intel Arrow Lake-S Graphics（`0000:00:02.0`，`i915`） |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU（`0000:02:00.0`，驱动 `595.104.02`，PCI 运行时电源管理 `active` / `control=on`） |
| **内存** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM（`zram0`） |
| **显示器** | Sharp `LQ180D1JW01`（`eDP-2`，`3840×2400 @ 120.000 Hz`，**200% HiDPI 缩放**） |
| **操作系统与内核** | Pop!_OS 26.04 LTS（`resolute`），Linux `7.2.15-76070215-generic`（`HZ=100` `USER_HZ`） |
| **面板** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **工具链** | `rustc 1.100.1 (20ddd0171 2026-11-25)`，`cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **GUI / 运行时锁定版本** | `libcosmic 1.0.0` 与 `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc`（`tiny-skia` 软件渲染器，零 `wgpu`），`tokio 1.54.1`（`TOKIO_WORKER_THREADS=1`），`zbus 6.6.0`（仅 Tokio），`nvml-wrapper 0.13.0`，`accesskit_unix 0.18.0` @ `6c20249` |
| **分配器 / 运行时保护** | 启动时调用 `mallopt(M_ARENA_MAX, 2)`，弹窗关闭时调用 `malloc_trim(0)`，`TOKIO_WORKER_THREADS=1` |

### 发布版二进制审计（`cargo build --release -p cosmic-ext-applet-pulse`）

采用工作区 `[profile.release]` 配置构建：`opt-level = 3`、`lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = "symbols"`（x86_64 上使用 `clang + mold`）。

| 指标 | 加固前基线（`99d013f`） | 最终发布版（`86c0533`） | 变化量 |
| :--- | :--- | :--- | :--- |
| **磁盘占用大小（已剥离符号，含 Fluent i18n）** | `21,453,792` B（`20.46 MiB`，1,268 个键） | **`21,491,552` B（`20.50 MiB`，1,276 个键）** | `+37,760 B`（`+0.18%`） |
| **ELF `text`（`size`，含 `.rodata`）** | `20,894,010` B | **`20,931,097` B** | `+37,087 B`（`+0.18%`） |
| **ELF `data`（`size`）** | `555,736` B | **`556,472` B** | `+736 B`（`+0.13%`） |
| **ELF `bss`（`size`）** | `11,108` B | **`11,476` B** | `+368 B`（`+3.3%`） |
| **二进制格式（`file`）** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | 完全一致 |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **原生 `.deb`（`cargo-deb`）** | — | **`6,370,004` B（`6.07 MiB`）**，`Depends: libc6, libxkbcommon0` | 已验证（`dpkg-deb -I/-c`） |
| **动态共享库（`ldd`）** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`**（**零** `libvulkan`，**零** `libEGL`/`libGL`，**零** 硬链接 `libnvidia-ml`） | 零新增依赖 |

> **二进制体积说明：** 尽管新增了完整的面板空间预算引擎（`pulse_config::budget`）、顶栏空间预算工作室界面（`已隐藏 — 空间不足` 徽章、实时预算仪表、预设宽度卡片）、量化选择性 `TabChartCaches` 失效机制、即时 `PackageOnly` 逐核心 FD 释放（`86c0533`）以及 8 个新 Fluent 键，但得益于共享样式原语（`widgets/primitives.rs`）、统一的 `ChartProgram` 分发以及 `.sort_unstable_by`，发布版净体积增幅被控制在仅 **`+36.9 KiB`（`+0.18%`）**。下文完整的实时空闲/`strace`/20×/弹窗打开数据均在 `5e87307` 上记录，而关闭后即时的 `114 → 83` FD 回落则直接在 `86c0533` 上经过 5 次实机循环抽查验证。关于随后的第一波 11 种语言国际化与引入 `DeviceCapabilities` 之后的发布体积（二进制 `22,417,632` B / `21.38 MiB`、`.deb` `6,537,296` B / `6.23 MiB`、`14,289` 个已验证键 / 每种语言 `1,299` 个键）及实时 `de_DE.UTF-8` 关闭空闲审计，请参阅 [第 9 节](#9-11-种语言国际化与-devicecapabilities-发布体积)。

---

## 2. 执行摘要 — 预算目标对比实测结果（`5e87307`）

| 审计类别 | 目标预算 | 实测结果（`5e87307`） | 状态 |
| :--- | :--- | :--- | :---: |
| **关闭空闲线程数（无 GPU / RTD3）** | `<= 8` 个线程（`TOKIO_WORKER_THREADS=1`） | **`8` 个线程**（120 s 内最少 `8` / 最多 `8`） | 通过 |
| **关闭空闲线程数（Active-D0 NVML）** | 记录精确的 Active-D0 增量 | **`9` 个线程**（`+1` 个 `cuda0000b00002d` NVIDIA 驱动线程） | 通过 |
| **关闭空闲 RSS（无 GPU / RTD3）** | `< 30 MiB`（`< 30.7 MB`） | **`29.16 MiB`**（`29,856 kB` VmRSS；**PSS `24.91 MiB`**；Anon `6.06 MiB`；Shmem `360 kB`；`55` 个 FD） | 通过 |
| **关闭空闲 RSS（Active-D0 NVML）** | 记录精确的 Active-D0 增量 | **`49.24 MiB`**（`50,424 kB` VmRSS；PSS `44.78 MiB`；NVIDIA 驱动增量 `+20.09 MiB`；Shmem `464 kB`；`74` 个 FD） | 通过 |
| **空间隐藏 GPU 零 NVML 验证** | 被隐藏的已启用 GPU 胶囊加载 `0 kB` NVML | **`0` 个 NVIDIA/CUDA `.so` 映射（`0 kB`）**、**`8` 个线程**、RSS `28.44 MiB`（PSS `24.12 MiB`）、`42` 个 FD | 通过 |
| **关闭空闲 CPU（120 s，无 GPU）** | 单核 `< 0.5%` | 单核 **`0.0833%`**（`120.001 s` 内 `10` 个时钟滴答 — 较 `0.1083%` 基线 **`-23.1%`**） | 通过 |
| **关闭空闲 CPU（120 s，Active-D0 NVML）** | 单核 `< 0.5%` | 单核 **`0.1083%`**（`120.001 s` 内 `13` 个时钟滴答 — 较 `0.1250%` 基线 **`-13.4%`**） | 通过 |
| **`zbus 6` 线程策略** | 零 `zbus 6` `async-io` / `blocking` 线程 | **经 `Cargo.lock` + `strace` 验证**：`zbus 6.6.0` 严格仅使用 Tokio；唯一的一对 `async-io` + `blocking-1` 来自上游 `libcosmic` 的 `a11y`（`accesskit_unix@6c20249` → `zbus 5.19.0`） | 通过 |
| **遥测子进程 `execve` 调用** | `strace` 中 `0` 个遥测子进程 | 场景 A `62.67 s` 与场景 B `32.64 s` 稳态期间均为 **`0`**（全生命周期 `0` 个遥测子进程） | 通过 |
| **高频 `timerfd` 重绘循环** | 零 10–30 ms `timerfd` 循环 | 场景 A `62.67 s` 与场景 B `32.64 s` 稳态期间均为 **`0`** 次 `timerfd_settime` 调用 | 通过 |
| **20× 弹窗开/关泄漏验证** | `0` 线程/SHM/FD 泄漏；即时 FD 释放与 `malloc_trim(0)` | **20/20 验证（`5e87307`）+ 5/5 即时 FD 抽查（`86c0533`）**：`9 ↔ 10 ↔ 9` 线程、`464 ↔ 10,976 ↔ 464 kB` SHM、**`+0.3 s` 时 FD 立即 `114 → 83`**（`0` 次瞬态 `107` 快照）、每次关闭回收 `~12.2 MiB` | 通过 |
| **弹窗打开时 CPU（440 px @ 200% HiDPI）** | 全视图如实实时测量 | 概览 **`2.53%`**（较 `2.87%` **`-11.8%`**）、已暂停 **`1.00%`**（UI `0.25%`）、7 个标签页 **`0.58%–3.00%`**（**GPU `-31.6%`**、**存储 `-46.4%`**、**电源 `-30.1%`**、**内存 `-13.0%`**）、设置 **`0.60%`** | 通过 |
| **P0 面板溢出与方向切换极限测试** | 零 `cosmic-panel` 冻结、崩溃或弹窗错误 | **100% 通过**：全部 5 个预设 + 8 个模块 @ 大号字体（`1,511/540 px · 隐藏 6 项`）+ 设置打开时执行 `Top→Left→Bottom→Right→Top`；面板 PID `3710690` 未变，`0` 条弹窗日志错误 | 通过 |
| **压力测试：快速主题 / 方向 / 损坏 RON** | 零崩溃、零 panic、零线程/FD 泄漏 | **全部通过**：25 次 COSMIC 主题切换、8 次面板方向切换、冷启动及热重载损坏 RON 恢复 | 通过 |

---

## 3. 面板关闭状态下 120 秒空闲审计

在实时运行的 `cosmic-panel` 中，采用默认 `2000 ms` 关闭轮询间隔（`closed_poll_ms = 2000`），且无任何模拟鼠标/键盘活动的情况下，记录了两个纯净的 120 秒空闲窗口：

- **场景 A（无 GPU 顶栏）：** 采用 `PerformancePro` 布局并启用 CPU（迷你图 + 封装温度）、内存（% + 进度条）和网络胶囊——省略 GPU 胶囊，从而使 `PollMask` 排除 `GPU_NVML` 且绝不 `dlopen` `libnvidia-ml.so.1`。该场景代表未配备活跃独立 NVIDIA 显卡的系统，或独立显卡已挂起在 PCI D3cold 状态下的混合显卡笔记本。
- **场景 B（Active-D0 NVIDIA GPU）：** 在 Bonobo WS 上使用开箱即用的默认 `PulseConfig::default()`（`PerformancePro`：CPU + GPU + 内存 + 网络），此时 RTX 5090 Laptop GPU 保持在活跃 PCI D0 状态（`runtime_status = active`）。

### 内存、线程、FD 与 120 秒 CPU 对比（`5e87307`）

| 指标 | 场景 A：无 GPU（`PID 3885161`） | 场景 B：Active-D0 NVML（`PID 3886162`） | Active-D0 NVML 增量 | 加固前基线（场景 A / 场景 B） |
| :--- | :---: | :---: | :---: | :---: |
| **审计时长** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120 秒空闲 CPU（单核）** | **`0.0833%`**（`10` 滴答：`5u` + `5s`） | **`0.1083%`**（`13` 滴答：`6u` + `7s`） | `+0.0250%` | `0.1083%`（**`-23.1%`**）/ `0.1250%`（**`-13.4%`**） |
| **主线程上下文切换 / 秒** | `2.22 /s`（`250` 自愿，`17` 非自愿） | `2.22 /s`（`257` 自愿，`9` 非自愿） | `0.00 /s` | *（先前基线汇总全部线程：`10.86` / `11.22 /s`）* |
| **VmRSS（起始 → 结束）** | `29,756 → 29,856 kB`（**`29.16 MiB`**） | `50,300 → 50,424 kB`（**`49.24 MiB`**） | **`+20,568 kB`（`+20.09 MiB`）** | `27.38 MiB` / `47.45 MiB` |
| **PSS（按比例分摊集大小）** | `25,512 kB`（**`24.91 MiB`**） | `45,856 kB`（**`44.78 MiB`**） | `+20,344 kB`（`+19.87 MiB`） | `23.10 MiB` / `43.05 MiB` |
| **RssAnon（私有堆 / `.bss`）** | `6,208 kB`（`6.06 MiB`） | `22,728 kB`（`22.20 MiB`） | **`+16,520 kB`（`+16.13 MiB`）** | `5,344 kB` / `21,728 kB` |
| **RssFile（共享代码 / `.so`）** | `23,288 kB`（`22.74 MiB`） | `27,232 kB`（`26.59 MiB`） | `+3,944 kB`（`+3.85 MiB`） | `22,316 kB` / `26,376 kB` |
| **RssShmem（`softbuffer` Wayland SHM）** | **`360 kB`**（`0.35 MiB`） | **`464 kB`**（`0.45 MiB`） | `+104 kB`（更宽的 GPU 胶囊） | `376 kB`（`-16 kB`）/ `488 kB`（`-24 kB`） |
| **线程数（最少 / 最多 / 结束）** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`**（`cuda0000b00002d`） | `8` / `9` |
| **打开文件描述符（最少 / 最多 / 结束）** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`**（`/dev/nvidia*` + DRM） | `55` / `74` |
| **映射的 NVIDIA/CUDA `.so`（`smaps`）** | `0 kB`（`0` 个映射） | `5,628 kB` 文件 RSS（`11` 个映射：`libcuda.so.595.104.02`、`libnvidia-ml.so.595.104.02`、`/dev/nvidiactl`）+ `~16.1 MiB` `RssAnon` | 精确驱动开销 | 完全一致 |

### 空间隐藏 GPU 零 NVML 验证（`PID 3884294`）

为验证在面板关闭且 **已启用** 的末尾 GPU 胶囊因空间不足被隐藏时，`pulse_config::TopBarConfig::required_poll_plan_for_fit` 会彻底排除 `PollMask::GPU_NVML`，我们在冷启动环境下配置了 5 模块 `大号` 字体布局（`CPU | 内存 | 网络 | 存储 | GPU`，其中 `CPU` 与 `内存` 占满 `540 px` 面板上限，已启用的 `GPU` 胶囊因空间不足而隐藏）：

| 指标 | 实测结果（`PID 3884294`，经过 6 次关闭轮询稳定后） | 结论 |
| :--- | :--- | :---: |
| **`/proc/<pid>/smaps` 中的 NVIDIA / CUDA / NVML 映射** | **`0` 个映射（`0 kB` 虚拟内存，`0 kB` RSS）** | **通过 — 零 NVML `dlopen`** |
| **线程数** | **`8`**（未派生任何 `cuda0000b00002d` 工作线程） | **通过** |
| **VmRSS / PSS / RssShmem / 打开 FD 数** | `28.44 MiB`（`29,124 kB`）/ `24.12 MiB`（`24,699 kB`）/ `400 kB` / `42` 个 FD | **通过** |

> **为什么 Active-D0 NVML 会增加约 20 MiB RSS：** 即使 Pulse 自身未分配任何 GPU 缓冲区，NVIDIA 的 `libnvidia-ml.so.595.104.02` 也会拉入 `libcuda.so.595.104.02`，后者会映射 `5.50 MiB` 共享代码段和 `~16 MiB` 私有驱动 `.bss`/堆内存，并派生一个 `cuda0000b00002d` 事件线程。当 GPU 胶囊被禁用、因面板空间被隐藏，或所有 NVIDIA GPU 均处于 PCI D3cold 运行时挂起状态（`rtd3_sleep_guard = true`）时，Pulse 会完全跳过 `Nvml::init()`——零 NVIDIA 动态库映射，关闭空闲稳定保持在 **`8` 个线程 / `28.4–29.2 MiB` RSS（PSS `24.1–24.9 MiB`）**。
>
> **相对引入国际化前基线的坦诚 RSS 说明：** 相比引入 i18n 前的基线（场景 A `27.38 MiB` / 场景 B `47.45 MiB`），由于嵌入了 1,276 个键的 Fluent 本地化包以及空间预算/选择性缓存状态，冷启动关闭 RSS 增加了 `~1.8 MiB`（`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`），而 **120 秒关闭空闲 CPU 下降了 `-23.1%`（场景 A）与 `-13.4%`（场景 B）**，关闭态 Wayland SHM 也减少了 **`-16` 至 `-24 kB`**。

---

## 4. 完整的 `/proc/<pid>/task/*/comm` 线程细分

通过 `/proc/<pid>/task/*/comm`、`/proc/<pid>/task/*/wchan`、`strace -f` 启动阶段 `clone3`/`prctl(PR_SET_NAME)` 跟踪以及 `Cargo.lock` 依赖图验证：

| # | 线程 `comm` | `wchan`（空闲） | 场景 A（120s CPU） | 场景 B（120s CPU） | 精确来源与职责 |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%`（`8` 滴答） | `0.075%`（`9` 滴答） | 主 `winit`/`iced`/`tiny-skia` 界面与 Wayland 事件循环 |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | 单 Tokio 运行时工作线程（`TOKIO_WORKER_THREADS=1`）；运行 `cosmic-config` 监听器与惰性冷层 `zbus 6.6.0` |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | `libcosmic` / `sctk` `calloop` Wayland `cosmic_panel_applet` 协议线程（经 `strace` 确认接收 `cosmic_panel_applet` 注册表事件） |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | 由 `iced_winit` / `window_clipboard` 派生的 `smithay-clipboard 0.8.0` Wayland 数据设备线程 |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%`（`2` 滴答） | `0.042%`（`5` 滴答） | Pulse 唯一的专用系统遥测线程（轮询间通过 `mpsc::recv_timeout` 干净休眠；零额外定时器线程） |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | 上游 `accesskit_unix 0.18.0`（`wash2/accesskit#6c20249`）AT-SPI2 适配器线程，监听 `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | 仅由 #6 派生的上游 `zbus 5.19.0` 阻塞线程池线程（`accesskit_unix@6c20249` → `atspi` → `zbus 5`） |
| 8 | `async-io` | `ep_poll` | `0.000%`（`0` 滴答） | `0.000%`（`0` 滴答） | 仅由 #6 派生的上游 `zbus 5.19.0` `async-io` 反应器线程（`accesskit_unix@6c20249` → `atspi` → `zbus 5`） |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *（不存在）* | `0.000%`（`0` 滴答） | **仅 Active-D0 NVIDIA：** 面向 PCI 总线 `0000:02` 的 `libcuda.so.595.104.02` 内部驱动事件线程 |
| 10 | `tokio-rt-worker` *（瞬态，仅弹窗打开时）* | `ep_poll` | *（不存在）* | *（不存在）* | **仅弹窗打开时：** `libcosmic` `activation_token_subscription` Wayland 处理线程（因从 Tokio 中调用 `std::thread::spawn` 而继承 `tokio-rt-worker` 名称）；每次关闭弹窗置 `token_tx = None` 后干净退出 |

### `zbus 6` 仅基于 Tokio 验证（`Cargo.lock`）

直接审查 `Cargo.lock` 确认 Pulse 自身的 D-Bus 栈具有 **零** `async-io` 或 `blocking` 依赖：
- `pulse-telemetry 0.1.0`、`cosmic-ext-applet-pulse 0.1.0`、`cosmic-config 1.0.0`、`libcosmic 1.0.0`、`ashpd 0.14.3` → **`zbus 6.6.0`**（仅依赖 `zbus_macros`、`zbus_utils`；严格运行在 Pulse 的单个 Tokio 工作线程上）。
- `accesskit_unix 0.18.0`（`wash2/accesskit#6c20249`）、`atspi-common 0.13.0`、`atspi-proxies 0.13.0` → **`zbus 5.19.0`**（依赖 `async-io` + `blocking`）。该上游 `libcosmic` `a11y` 依赖是线程 #6–#8 的唯一来源。

### 热层持久化 `OwnedFd` 验证（场景 A，`55` 个 FD）

在场景 A 下检查 `/proc/3885161/fd`，确认在慢速 `hwmon` 总线（`spd5118`、`nvme`、`acpi_fan`、`iwlwifi`）上持有 **零** 个持久化 FD：
- 热层 `/proc` 与 `/sys` 持久化 `OwnedFd`：`/proc/stat`、`/proc/meminfo`、`/proc/loadavg`、`/proc/swaps`、`/proc/<pid>/net/dev`、`/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input`（`CoretempMode::PackageOnly` — 仅单个封装传感器）、`/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` 以及逐网卡 `{operstate,carrier}` 节点。
- 运行时 FD：`10` 个 `eventfd`、`8` 个 `eventpoll`、`4` 个 `socket`、`4` 个 `timerfd`（全部处于未武装状态）、`3` 个 `pipe`、`5` 个 SHM/memfd。

---

## 5. `strace` 稳态系统调用审计

由于 Pop!_OS 默认启用 `kernel.yama.ptrace_scope = 1`，我们在独立于未跟踪 120 秒 CPU 测量的专用运行中，将 `strace -f -ttt -T` 作为 `cosmic-panel` 内 `cosmic-ext-applet-pulse` 的直接父进程启动（100% 符合 YAMA 规范且无需 `sudo`，同时保留继承的 `WAYLAND_SOCKET` FD）。为隔离真实的面板关闭稳态活动，剔除了前 `15.0 s` 的启动/预热阶段。

### 场景 A — 无 GPU 关闭空闲（`62.67 s` 稳态窗口：`t = 15.0 s .. 77.67 s`）

- **系统调用总计：** `62.67 s` 内共 `3,020` 次 = 全部 8 个线程合计 **`48.19 次系统调用/秒`**（对比加固前基线 `48.45/s`）
- **稳态 `execve` / `execveat`：** **`0`**（全生命周期零遥测子进程；仅启动阶段存在上游 `winit-wayland`/`sctk-adwaita` 字体/Portal 查询引发的 `dbus-send`、`gsettings`、`fc-match`）
- **稳态 `timerfd_settime`：** **`0`**
- **稳态 NVML `ioctl`：** **`0`**（打开的 `/dev/nvidia*` FD 为 `0`）

| 系统调用 | 调用次数（`62.67 s`） | 次 / 秒 | 用途 |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | 热层持久化 `OwnedFd` 遥测读取 |
| `futex` | 724 | 11.55 | `pulse-poller` 的 `mpsc::recv_timeout(2s)` 休眠与互斥锁交接 |
| `read` | 313 | 4.99 | Eventfd/管道唤醒（`EAGAIN` 非阻塞排空） |
| `epoll_ctl` | 251 | 4.01 | `calloop` / `winit` 事件循环注册 |
| `epoll_pwait` | 251 | 4.01 | 主界面 + `sctk` + `smithay-clipboard` 空闲等待 |
| `write` | 196 | 3.13 | Eventfd 唤醒通知 |
| `epoll_wait` | 140 | 2.23 | Tokio 工作线程 + `accesskit_unix` 空闲等待 |
| `recvmsg` | 126 | 2.01 | Wayland 套接字读取 |
| `brk` | 60 | 0.96 | 轻微的 glibc 堆调整（`M_ARENA_MAX=2`） |
| `sendmsg` | 31 | 0.49 | **精确的 2.0 s 关闭面板 Wayland 帧提交（`62.67 s` 内 `31` 次）** |
| `madvise` | 18 | 0.29 | 堆内存页回收 |
| `openat` | 10 | 0.16 | **温层每 `6.0 s` 读取一次 `/sys/class/net/<nic>/speed`** |
| `close` | 10 | 0.16 | 与温层网卡速率检查对应的关闭调用 |
| `mprotect` | 2 | 0.03 | 分配器内存页保护属性更新 |

### 场景 B — Active-D0 NVML 关闭空闲（`32.64 s` 稳态窗口：`t = 15.0 s .. 47.64 s`）

- **系统调用总计：** `32.64 s` 内共 `1,849` 次 = 全部 9 个线程合计 **`56.64 次系统调用/秒`**（`602` 次 `pread64`、`21` 次 `openat`/`close`、`16` 次 `sendmsg` = `0.49 /s`）
- **稳态 `execve`：** **`0`** | **稳态 `timerfd_settime`：** **`0`**
- **NVML `ioctl` 频率（ADR 0003 实证）：** **`32.64 s` 内仅 `2` 次调用（`0.061 /s`）**——从实测角度证实，在连续 `3` 次 `0%` GPU 利用率采样后，**ADR 0003 15 秒空闲退避** 会将 Active-D0 NVML 查询从每 `2 s` 一次降至每 `15 s` 一次，使内核 PCI 运行时电源管理能够不受干扰地进入 D3cold。

---

## 6. 20× 弹窗开/关泄漏验证

### 测试方法

在全新默认配置的 `5e87307` Pulse 实例（`PID 3886162`，启用 Active-D0 RTX 5090）上实时驱动，通过 `/dev/uinput`（标准会话席位 ACL 下的 `python3-evdev` 虚拟绝对指针，零 root/`sudo`）向 `cosmic-comp` → `cosmic-panel` 发送真实的 Wayland 指针点击，随后在最终版 `86c0533`（`PID 3917621`）上执行 5 轮即时 FD 释放抽查：
1. 将光标移动至中性坐标并点击顶栏上的 Pulse CPU 胶囊，打开 `440 px` 毛玻璃 Bento 弹窗。
2. 由程序校验打开状态（`RssShmem > 4,000 kB` 且 `Threads >= 10`），在打开后 `+1.5 s` 采样并记录 `/proc/<pid>/{status,smaps_rollup,fd}`。
3. 点击弹窗顶部的关闭（`×`）按钮以关闭弹窗。
4. 由程序校验关闭状态（`RssShmem < 1,000 kB` 且 `Threads == 9`），分别在关闭后立即（`+0.3 s`，用于检验 `malloc_trim(0)`、Wayland 线程销毁和 FD 释放）以及关闭稳定后（`+1.5 s`）采样并记录 `/proc/<pid>/{status,smaps_rollup,fd}`。
5. 连续重复 **20 轮循环**（`20/20` 次打开已验证，`20/20` 次关闭已验证），随后在关闭状态静置 `+5.0 s`。

### 泄漏验证表（`PID 3886162`，加固后 `5e87307`）

| 检查点 | VmRSS | RssAnon | RssShmem | PSS | 线程数 | 打开 FD（+0.3 s → +1.5 s） | 备注 |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **基线（0 次打开，关闭）** | `50,424 kB`（`49.24 MiB`） | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | 弹窗打开前的冷关闭状态 |
| **第 1 轮 — 打开** | `64,592 kB`（`63.08 MiB`） | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` 令牌线程、`+10.27 MiB` 2× HiDPI SHM、惰性 `zbus 6` + `AllCores` FD |
| **第 1 轮 — 关闭** | `52,300 kB`（`51.07 MiB`） | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | 通过 `malloc_trim(0)` + SHM 释放回收 `-12,292 kB`；`+9` 个一次性惰性 `zbus 6` / 温层 FD |
| **第 5 轮 — 打开** | `64,808 kB`（`63.29 MiB`） | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | 完全一致的 `10` 线程、`10,976 kB` SHM、`114` FD |
| **第 5 轮 — 关闭** | `52,600 kB`（`51.37 MiB`） | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | 较第 1 轮线程/SHM/FD 增量为 `0` |
| **第 10 轮 — 打开** | `64,908 kB`（`63.39 MiB`） | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | 完全一致的 `10` 线程、`10,976 kB` SHM、`114` FD |
| **第 10 轮 — 关闭** | `52,728 kB`（`51.49 MiB`） | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | RSS 增速放缓并趋于平台（5 轮仅 `+128 kB`） |
| **第 15 轮 — 打开** | `64,928 kB`（`63.41 MiB`） | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | 完全一致的 `10` 线程、`10,976 kB` SHM、`114` FD |
| **第 15 轮 — 关闭** | `52,760 kB`（`51.52 MiB`） | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | 第 10–15 轮仅 `+32 kB` |
| **第 20 轮 — 打开** | `65,024 kB`（`63.50 MiB`） | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | 完全一致的 `10` 线程、`10,976 kB` SHM、`114` FD |
| **第 20 轮 — 关闭** | `52,852 kB`（`51.61 MiB`） | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **全部 20 轮实现 `0` 线程泄漏、`0 kB` SHM 泄漏、`0` FD 泄漏** |
| **20× 结束静置后（+5 s）** | **`52,852 kB`（`51.61 MiB`）** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 轮已验证；第 1→20 轮总增量 `+552 kB`（较基线 `+640 kB` 收紧 `-88 kB`）** |

### 泄漏分析
- **零线程泄漏（20/20 轮均为 `9 → 10 → 9`）：** 证明 `PulseApplet::subscription` 将 `activation_token_subscription` 门控在 `self.nav.popup` 之上，并在 `finish_popup_close()` 中置 `self.token_tx = None`，从而在每次关闭时干净终止 `libcosmic` 的 Wayland 激活令牌处理线程。
- **零 Wayland SHM 泄漏（20/20 轮均为 `464 → 10,976 → 464 kB`）：** 每次调用 `destroy_popup` 时，完整的 `10.27 MiB` `softbuffer` 弹窗缓冲区都会被立即释放。
- **关闭后即时 FD 回收（`+0.3 s` 时立即 `114 → 83`，在 `86c0533` 上验证）：** 在 `5e87307` 上，Wayland 表面 FD 会立即释放（`+0.3 s` 时 `114 → 107`），而 `CpuCollector` 在下次扫描时关闭其 24 个逐核心 `coretemp` FD（`+1.5 s` 时 `107 → 83`）。在 `86c0533`（`CpuCollector::set_coretemp_mode(PackageOnly)` 直接调用 `close_core_fds()` 而无需等待下次轮询）之后，在 `PID 3917621` 上进行的 5 轮实时抽查确认 **`5/5` 轮均在 `+0.3 s` 时立即实现 `114 → 83` FD 回落**（`0` 次瞬态 `107` 快照、`9 ↔ 10 ↔ 9` 线程、`464 ↔ 10,976 ↔ 464 kB` SHM、`cosmic-panel` PID `3710690` 未变、`0` 条弹窗日志错误）。切换至非温度标签页（GPU、存储、内存、网络、电源、设置）同样会瞬时将 FD 从 `114 → 90` 释放。
- **经由 `malloc_trim(0)` 形成渐近 RSS 平台：** 每次关闭弹窗时，关闭态 RSS 会立即下降 **`~12.2 MiB`**。从第 1 轮关闭（`52,300 kB`）到第 20 轮关闭（`52,852 kB`）剩余的 `+552 kB` 增量随历史环形缓冲区与 `cosmic-text` 字形缓存趋稳而明显递减（第 1–5 轮 `+300 kB` → 第 5–10 轮 `+128 kB` → 第 10–15 轮 `+32 kB` → 第 15–20 轮 `+92 kB`）。

---

## 7. 韧性压力测试

### 7.1 快速 COSMIC 主题切换
在实时面板 `PID 3509237` 上连续切换实时桌面主题配置（`com.system76.CosmicTheme.{Mode,Dark,Light}`），涵盖 **浅色**、**深色**、**高对比度（`is_high_contrast = true`）**、**毛玻璃关闭/开启（`frosted_applets = false/true`，`frosted = Low/High`）** 以及 **自定义强调色（`#FF9F1CFF` 琥珀黄 / `#2EC4B6FF` 翡翠绿）**（2 轮验证共 25 次快速切换，间隔 `0.7–0.8 s`）：
- **崩溃 / 重启次数：** `0`（全部 25 次切换期间 `same_pid = true`）
- **线程 / FD / SHM 稳定性：** 每次切换全程稳固保持 `9` 线程、`74` FD、`488 kB` SHM
- **RSS 包络：** 基线 `48,916 kB` → 恢复后 `49,016 kB`（25 次完整主题重载总计仅 `+100 kB`）

### 7.2 水平 ↔ 垂直面板方向切换
在 `PID 3509237` 上实时循环切换 `com.system76.CosmicPanel.Panel/v1/anchor`：`Top → Left → Bottom → Right → Top`，完成 2 轮完整循环（共 `8` 次切换，每次停留 `1.5 s`）：
- **崩溃 / 布局卡死次数：** `0`（全部 8 次切换期间 `same_pid = true`）
- **资源稳定性：** 在所有水平和垂直方向上均保持完全一致的 `48,972 kB` VmRSS、`21,944 kB` RssAnon、`488 kB` RssShmem、`9` 线程与 `74` FD。

### 7.3 损坏与部分 RON 配置恢复
1. **冷启动损坏测试：** 停止 Pulse，然后向 `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/` 写入损坏的 RON 文件：
   - `top_bar`：结构体中途截断（`(items: [Cpu((show_icon: true, label: Some("BROKEN`）
   - `theme`：语法错误（`{{{ NOT VALID RON ::: @@@ 12345 ]]]`）
   - `closed_poll_ms`：类型不匹配（`"not_a_u64_interval"`）
   - `units`：**有效的** 部分配置键（`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`）
   - **结果：** Pulse 干净完成冷启动（`PID 3540951`），损坏的配置键回退至 `PerformancePro` 默认值，同时 **完整保留有效的 `units`**（肉眼确认实时面板渲染为 `°F` 与 `Kbps`），并在 10 秒检查期内稳定运行（`0.10%` CPU、`48,752 kB` RSS、`9` 线程、`74` FD，`journalctl` 中零 panic）。
2. **实时热重载损坏测试：** 在 `PID 3540951` 运行期间，直接向 `v1/` 写入无效的 `alerts`（`CORRUPT_HOT_WRITE(((`）以及溢出的 `open_poll_ms`（`42949672959999999999999999`）。
   - **结果：** 零崩溃（`same_pid = true`），线程数恒定 `9`、FD 恒定 `74`，RSS `48,884 kB`，`journalctl` 中零 panic。

### 7.4 P0 面板溢出与方向切换冻结极限测试（`5e87307`）
在安装 `X-OverflowMinSize=1` 且 `cosmic-panel` PID `3710690` 运行的情况下，打开 Pulse 的 **设置 → 顶栏** 弹窗，并在以下全部操作期间始终保持弹窗打开：
1. 依次实时点击全部 **5 个一键预设**（*极简模式*、*性能专业*、*温控监测*、*全能遥测*、*仅微环*）。
2. 应用 **8 模块 `大号` 字体压力布局**（`1,511 / 540 px · 因空间不足隐藏 6 项`），肉眼确认顶栏主动裁剪生效（在 `540 px` 上限内干净渲染 `2/8` 个适配胶囊）以及设置页面内实时显示琥珀色 `已隐藏 — 空间不足` 模块徽章。
3. 在设置弹窗保持打开的状态下执行完整的 **4 方向实时面板循环切换**（`Top → Left → Bottom → Right → Top`）。
4. 极限测试后的响应性核查：面板时钟流畅走时（`03:48:59 → 03:49:01`），点击 Pulse 可顺畅切换弹窗开合（`4,304 ↔ 14,816 kB` SHM）。
- **结果：100% 通过。** `cosmic-panel` PID `3710690` 从未变化，`journalctl --user` 记录到 **`0`** 条 `No parent surface found for popup` 及 **`0`** 条 `surface missing from known popups` 日志，未发生任何冻结或小程序崩溃。

---

## 8. 弹窗打开时 CPU 与 `libcosmic` `Autosize` 分析（`5e87307`）

在 `PID 3886162`（逻辑宽度 `440 px` = 200% HiDPI 缩放下物理宽度 `880 px`，启用毛玻璃、Active-D0 RTX 5090、`open_poll_ms = 1000`）上实时测得；测量期间将光标固定在中性坐标 `(40, 1200)` 以消除悬停扰动，并与加固前 `99d013f` 基线直接对比：

| 弹窗视图 | 采样窗口 | 加固后 CPU（`5e87307`） | 加固前基线 | 变化量 | 主界面 / `pulse-poller` | VmRSS（`PSS`） | RssShmem | 线程 / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **概览（实时 1 Hz）** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB`（`53.47`） | `10,976 kB` | `10 / 114` |
| **概览（已暂停 0 Hz）** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB`（`53.40`） | `10,976 kB` | `10 / 114` |
| **CPU 标签页（1 Hz）** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB`（`54.38`） | `10,976 kB` | `10 / 114` |
| **GPU 标签页（1 Hz）** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB`（`54.37`） | `10,976 kB` | **`10 / 90`** |
| **传感器 / 风扇标签页（1 Hz）** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB`（`55.72`） | `10,976 kB` | `10 / 114` |
| **存储标签页（1 Hz）** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB`（`54.94`） | `10,976 kB` | **`10 / 90`** |
| **内存标签页（1 Hz）** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB`（`54.87`） | `10,976 kB` | **`10 / 90`** |
| **网络标签页（1 Hz）** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB`（`55.17`） | `10,976 kB` | **`10 / 90`** |
| **电源标签页（1 Hz）** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB`（`55.00`） | `10,976 kB` | **`10 / 90`** |
| **设置工作室** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB`（`56.29`） | `10,976 kB` | **`10 / 90`** |
| **标签页关闭后（+3 s）** | — | — | — | — | — | **`54.26 MiB`（`48.96`）** | **`464 kB`** | **`9 / 83`** |

### 弹窗打开时 CPU 与 `libcosmic` `Autosize` 的坦诚分析
1. **详情标签页与概览的选择性缓存收益显著：** 将每次 1 Hz 采样时的盲目 `clear_all()` 替换为按活跃标签页量化的 `TabChartCaches` 失效、将 `OverviewChartCaches` 限定于 `TabId::Overview`、批量绘制逐核心网格填充以及折叠平坦迷你图线段后，实时 CPU 分别降低了：**存储 `-46.4%`（`1.25% → 0.67%`）**、**GPU `-31.6%`（`1.58% → 1.08%`）**、**电源 `-30.1%`（`0.83% → 0.58%`）**、**内存 `-13.0%`（`1.92% → 1.67%`）**、**概览 `-11.8%`（`2.87% → 2.53%`，UI 线程 `-22.5%`）** 和 **传感器 `-6.8%`（`2.50% → 2.33%`）**；与此同时，尽管新增了实时空间预算可视化仪，**设置工作室依然完全持平于 `0.60%`**。
2. **空闲时零 `Autosize` 失控重绘循环：** 在 `libcosmic@3479b2fd` 中，`popup_container()` 使用 `Autosize`（`src/widget/autosize.rs`）包裹弹窗，而 `iced/winit/src/lib.rs:1423–1467` 会在每次活跃窗口更新时注入 `Event::Wayland(RequestResize)`，并将 `requested_size.cast::<u32>()` 与物理表面尺寸进行比对。暂停实时概览遥测后，主 UI 线程从 `2.07%` 骤降至 **`0.25%`**（`12.0 s` 内仅 3 个滴答），证明 Pulse 的固定 `440 px` 布局（`POPUP_TARGET_WIDTH`）绝不会触发 configure/resize 反馈循环。
3. **剩余约 `2.1%` 实时概览 UI 开销的来源：** 由于 Pulse 刻意禁用 `wgpu` 以避免在面板小程序内引入 `~150–300 MiB` 的 Vulkan/Mesa GPU 上下文 RSS，因此每次 `1 Hz` 遥测更新都会通过 `iced_tiny_skia` 在 CPU 上光栅化逻辑尺寸 `440×~750`（200% HiDPI 下物理尺寸 `880×~1500`）的半透明毛玻璃 Bento 仪表盘，执行一次 `Autosize` 布局遍历，再经 `softbuffer` SHM 提交显示。由于 `libcosmic` 仅在用户主动查看时保持弹窗存活，一旦关闭弹窗，整机占用即刻回落至 **`0.083%–0.108%`**。
4. **活跃标签页资源门控端到端生效：** 从概览/CPU/传感器（`114` FD）切换到 GPU、存储、内存、网络、电源或设置时，会立即释放全部 24 个 `coretemp` `AllCores` FD（`114 → 90` FD）；在不扫描 `/proc/[pid]/stat`（`TOP_PROCS`）的标签页上，`pulse-poller` 的 CPU 占用低至 `0.08%`。

---

## 9. 11 种语言国际化与 `DeviceCapabilities` 发布体积

在单语言基线（`86c0533`）之后，Pulse 在 **零 `Cargo.lock` 依赖变更**（Flatpak `cargo-sources.json` 保持不变）的前提下，完成了两项 v0.1.0 收官里程碑：

1. **第一波 11 种语言本地化（`cf39170` / `176def4`）：** 新增 10 套完整的 LTR Fluent 语言目录（`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko`；历史里程碑共嵌入 `14,036` 个键 / 每种语言 `1,276` 个键）、本地化 `.desktop` 元数据，以及 440 px 实机视觉审计微调。
2. **跨设备 `DeviceCapabilities` 加固与 11 种语言 AppStream 元数据（`5505ec6`..`1e0aec7`）：** 新增零系统调用的 `DeviceCapabilities` 建模、感知可见性的顶栏空间预算（`fit_top_bar_to_budget_with_visibility`）、Zswap/双电池/DRM/ARM64 采集器加固、`传感器` 标签页更名、`省电` 与 `软件显示` 自适应状态、11 种语言 `metainfo.xml`，以及每种语言净增 `+23` 个 Fluent 键（**共 `14,289` 个已验证键；每种语言 `1,299` 个键**）。

### 发布版二进制与 `.deb` 体积演进

| 指标 | 单语言基线（`86c0533`） | 第一波 11 语言（`1,276` 键/语言） | 最终 v0.1.0（`1,299` 键/语言，`1e0aec7`） | 相对单语言基线变化 |
| :--- | :---: | :---: | :---: | :---: |
| **已剥离二进制（`target/release/cosmic-ext-applet-pulse`）** | `21,491,552` B（`20.50 MiB`） | `22,297,312` B（`21.26 MiB`） | **`22,417,632` B（`21.38 MiB`）** | **`+926,080` B（`+904.38 KiB`，`+4.31%`）** |
| **ELF `text`（`size`，含 `.rodata`）** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B（`+4.42%`） |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B（`0xf4e2c9`）/ `.rodata = 3,856,540` B（`0x3ad89c`）** | 嵌入的 FTL 目录位于 `.rodata` |
| **ELF `data` / `bss`（`size`）** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **二进制 SHA-256** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | 已验证（`just build-release`） |
| **原生 `.deb`（`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`）** | `6,370,004` B（`6.07 MiB`） | `6,489,756` B（`6.19 MiB`） | **`6,537,296` B（`6.23 MiB`）** | **`+167,292` B（`+163.37 KiB`，`+2.63%`）** |
| **动态共享库（`ldd`）** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | 完全一致 | **完全一致（`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`）** | 零新增依赖 |

> **引入 `DeviceCapabilities` 后的增量开销：** 与第一波 11 语言构建（二进制 `22,297,312` B / `.deb` `6,489,756` B）相比，跨设备 `DeviceCapabilities` 引擎、加固采集器、自适应界面状态、覆盖 11 种语言的 `+253` 个 Fluent 键（`14,036 → 14,289`）以及 11 语言 AppStream `metainfo.xml` 仅使已剥离发布版二进制增加 **`+120,320` B（`+117.50 KiB`，`+0.54%`）**，压缩后的 `.deb` 软件包仅增加 **`+47,540` B（`+46.43 KiB`，`+0.73%`）**。

### 非英语环境实时关闭空闲抽查（`de_DE.UTF-8`，冷启动，严格关闭 25 s）

在同一台 Bonobo WS 的 `cosmic-panel` 中实测（`PID 1881378`，`LANGUAGE=LANG=de_DE.UTF-8`，默认 `PerformancePro` 配置且启用 Active-D0 RTX 5090，严格关闭 `25 s`）：

| 指标 | 实时 `de_DE.UTF-8`（`PID 1881378`） | 单语言 Active-D0 基线（场景 B） | 变化量 |
| :--- | :---: | :---: | :---: |
| **GPU 状态** | Active-D0 RTX 5090（`0000:02:00.0`，`active`/`on`，11 个映射） | Active-D0 RTX 5090（11 个映射） | 完全一致 |
| **VmRSS** | **`52,292 kB`（`51.07 MiB`）** | `50,424 kB`（`49.24 MiB`） | `+1,868 kB`（`+1.82 MiB`） |
| **PSS** | **`47,805 kB`（`46.68 MiB`）** | `45,856 kB`（`44.78 MiB`） | `+1,949 kB`（`+1.90 MiB`） |
| **RssAnon** | **`23,572 kB`（`23.02 MiB`）** | `22,728 kB`（`22.20 MiB`） | **`+844 kB`（`+0.82 MiB`）** |
| **RssFile** | `28,256 kB`（`27.59 MiB`） | `27,232 kB`（`26.59 MiB`） | `+1,024 kB`（`+1.00 MiB`） |
| **RssShmem** | **`464 kB`（`0.45 MiB`）** | `464 kB`（`0.45 MiB`） | **`0 kB`** |
| **线程数 / 打开 FD** | **`9` 线程 / `74` FD** | `9` 线程 / `74` FD | **`0` / `0`** |

> **单语言堆加载确认：** 仅 **`+844 kB`** 的 `RssAnon` 增量证实 `LANGUAGE_LOADER` 只会将当前激活的单个非英语 Fluent 语言包与英语回退解析到堆内存中，绝不会加载全部 11 套嵌入式目录。在 `cosmic-panel` 中对 `de`、`ru`、`zh-Hans` 与 `ja` 进行的实机视觉审计（面板 PID `3710690` 未变、`0` 条弹窗日志错误、在 `cf39170` 和 `176def4` 之后全部 12/12 视图验证通过）亦确认在 440 px 宽度下零裁剪、零意外换行。

---

## 10. 可复现的审计命令

```bash
# 1. Build stripped fat-LTO release binary and inspect size / dynamic links
cargo build --release -p cosmic-ext-applet-pulse
ls -lh target/release/cosmic-ext-applet-pulse
size target/release/cosmic-ext-applet-pulse
file target/release/cosmic-ext-applet-pulse
ldd target/release/cosmic-ext-applet-pulse

# 2. Verify live PID, memory breakdown, thread roster, and open FDs in cosmic-panel
PID=$(pidof -s cosmic-ext-applet-pulse)
grep -E 'VmRSS|RssAnon|RssFile|RssShmem|Threads' /proc/$PID/status
grep -E '^(Rss|Pss):' /proc/$PID/smaps_rollup
for t in /proc/$PID/task/*; do echo "$(basename "$t") $(cat "$t/comm") $(cat "$t/wchan")"; done
ls -1 /proc/$PID/fd | wc -l

# 3. Compute exact 120-second idle CPU % from /proc/<pid>/stat (utime + stime)
HZ=$(getconf CLK_TCK)
T0=$(awk '{print $14+$15}' /proc/$PID/stat)
sleep 120
T1=$(awk '{print $14+$15}' /proc/$PID/stat)
awk -v d=$((T1-T0)) -v hz="$HZ" 'BEGIN { printf "120s CPU (1 core): %.4f%% (%d ticks)\n", (d/hz)/120*100, d }'

# 4. Verify zero zbus 6 async-io/blocking deps in Cargo.lock
cargo tree -e features -i zbus

# 5. Steady-state strace (YAMA ptrace_scope=1 compliant without sudo: trace as parent wrapper)
# Place a temporary wrapper at ~/.local/bin/cosmic-ext-applet-pulse executing:
#   exec strace -f -ttt -T -o /tmp/pulse-strace.log -- /path/to/target/release/cosmic-ext-applet-pulse "$@"
# Run for 75s in cosmic-panel, restore the real ELF binary, then verify zero steady-state
# execve and timerfd_settime calls after the first 15s startup window.
```

<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Pulse 图标" />

# Pulse

**适用于 COSMIC™ 桌面的硬件遥测与传感器监视器**

*零抖动顶栏胶囊 · 440 px 毛玻璃 Bento 仪表盘 · 7 个诊断标签页 · RTD3 安全的 NVML · 严格只读*

[![版本](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![许可证：GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![目标平台：Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 种语言 · 14,289 个键](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#支持的语言)
[![零 wgpu · 严格只读](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#严格只读与最小权限保证)
[![空闲 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | **简体中文**

[界面展示](#视觉展示) · [为什么选择 Pulse？](#为什么选择-pulse) · [架构](#架构) · [性能](#经过验证的实时性能预算) · [安装](#安装与快速上手) · [贡献](#贡献与开发)

</div>

---

**Pulse**（`cosmic-ext-applet-pulse`，App ID `io.github.fernandox7.CosmicExtAppletPulse`）是一款以净室方式独立开发、严格只读的硬件遥测与传感器监视器面板小程序，使用 `libcosmic` 和 `cosmic-config` 以 Rust 原生构建，专为 **Pop!_OS COSMIC™ 26.04+** 打造。

它集 **零抖动可组合顶栏**、**440 px 毛玻璃 Bento 概览**、**7 个深度诊断标签页**、**内联设置与配色工作室** 以及 **总线感知的三层 Linux 遥测引擎** 于一身——从底层开始精心设计，在弹窗关闭时几乎悄无声息（空闲 CPU `0.083%`、RSS `29.16 MiB`、`8` 个线程），全程不初始化 `wgpu`、不派生任何遥测子进程，也绝不唤醒处于 D3cold 挂起状态的独立显卡。

---

## 视觉展示

<table>
  <tr>
    <th width="50%">深色主题 — 毛玻璃 Bento 概览</th>
    <th width="50%">浅色主题 — 原生 COSMIC™ 自适应</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="COSMIC 深色主题下的 Pulse 毛玻璃 Bento 概览" />
      <br />
      <sub>实时零抖动顶栏胶囊、24 核逐核心 CPU 网格、多 GPU 卡片、双风扇 RPM 仪表、DDR5/NVMe 温度、带 ZRAM 压缩比的分段 RAM 环形图，以及 SMART 存储概览。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="COSMIC 浅色主题下的 Pulse 毛玻璃 Bento 概览" />
      <br />
      <sub>通过原生 <code>app_popup</code> 表面实时跟随 COSMIC 浅色、深色、高对比度、强调色以及毛玻璃合成器模糊设置。</sub>
    </td>
  </tr>
  <tr>
    <th>多 GPU 诊断 &amp; RTD3 D3cold 保护</th>
    <th>传感器 &amp; 风扇深度视图</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Pulse 多 GPU 诊断标签页" />
      <br />
      <sub>即时切换 NVIDIA NVML 与 Intel/AMD DRM，提供 VRAM 细分、功耗/功耗上限、频率、解耦的 PCIe TX/RX，以及零唤醒的 PCI D3cold 休眠保护。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Pulse 传感器与风扇诊断标签页" />
      <br />
      <sub>半圆形风扇 RPM 仪表配合一键“固定到顶栏”控件，以及完整分组的 Linux <code>hwmon</code> 传感器树，涵盖风扇、CPU 核心、DDR5 DIMM、NVMe 驱动器和 Wi-Fi。</sub>
    </td>
  </tr>
  <tr>
    <th>顶栏空间预算工作室</th>
    <th>三层 RGBA / HSVA &amp; WCAG 2.1 配色工作室</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Pulse 顶栏空间预算工作室" />
      <br />
      <sub>静态实时顶栏预览、实时像素预算仪表（<code>483 / 540 px · 适配良好</code>）、5 个感知面板方向的一键预设，以及支持空间不足时自动隐藏的优先级模块编排器。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Pulse 三层 RGBA 与 WCAG 2.1 配色工作室" />
      <br />
      <sub>弹窗原生的 HSVA/RGBA 滑块、<code>#RRGGBB</code>/<code>#RRGGBBAA</code> HEX 编辑器、实时 WCAG 2.1 对比度徽章（<code>AAA 7.1:1</code>）、精选色板，以及可分享的 RON/JSON 主题包。</sub>
    </td>
  </tr>
</table>

---

## 为什么选择 Pulse？

### 零抖动可组合顶栏与空间预算
- **原生支持水平与垂直面板：** 通过 `suggested_size(bool)` 和 `suggested_padding(bool)` 动态调整图标与间距，适配顶部、底部、左侧和右侧的 COSMIC 面板及程序坞。
- **确定性的固定宽度槽位：** `estimate_slot_width_px` 预留稳定的水平槽位，实时指标永远不会挤动相邻小程序；同时 `PanelRenderKey` 脏标记门控会在显示文本和迷你图未变化时跳过 Wayland 重绘。
- **可收缩的溢出保护：** 声明 `X-OverflowMinSize=1` 并计算按优先级排序的 `TopBarFitPlan`（`fit_top_bar_to_budget_with_visibility`），在面板空间紧张时平滑隐藏末尾的胶囊——并同步裁剪对应的采集器，使因空间不足而隐藏的 GPU 胶囊映射的 NVML 内存为 **`0 kB`**。

### 440 px 毛玻璃 Bento 概览与跨设备自适应
- **地道的 COSMIC 毛玻璃效果：** 仅通过 `Action::Surface(app_popup / destroy_popup)` 打开弹窗，获得真正的 Wayland 合成器模糊与 `radius_m` 圆角裁剪，并统一加宽至 `440 px`，确保双列 Bento 网格和配色工作室永不被截断。
- **适配真实硬件（`DeviceCapabilities`）：** 无需任何额外系统调用即可从实时快照中自动推导硬件能力——从容适配多 GPU 工作站、混合显卡笔记本、无风扇台式机、ARM64 开发板和虚拟机（优雅处理 `Zswap`、`省电` 电源模式、`软件显示`、`>64` 核 CPU 柱状分组、紧凑的 5 位数风扇 RPM 仪表，以及不存在的硬件胶囊占用 `0 px`）。

### RTD3 安全的多 GPU 与零子进程遥测
- **绝不唤醒休眠中的独立显卡：** 在 `Nvml::init()` 之前以及每次查询之前检查 `/sys/bus/pci/devices/<bdf>/power/runtime_status`，在连续 3 次空闲采样后将使用率为 `0%` 的 GPU 降频至 ADR 0003 规定的 15 秒退避，过滤唤醒后的功耗尖峰，并采用安全的 D3cold 释放方式（`mem::forget`），确保 Pulse 在轮询或退出时都不会唤醒已挂起的 NVIDIA GPU。
- **零遥测子进程：** 以内存安全的 Rust 直接读取 `/proc`、`/sys`、受 RTD3 门控的 `libnvidia-ml.so.1` 以及仅基于 Tokio 的 `zbus 6` D-Bus——不调用 `nvidia-smi`、`sensors`、`smartctl`、`lscpu`、`ps`，也不派生任何 shell。

### 零权限告警、沙盒感知与 11 种语言
- **Portal 优先的阈值通知：** 内置 CPU（使用率与温度）、GPU（使用率与温度）、RAM、Swap、磁盘容量和低电量规则，并支持自定义 `hwmon` 传感器阈值（温度/风扇）——配合迟滞死区与冷却时间，通过零权限的 `org.freedesktop.portal.Notification` 发送通知（在原生环境中回退至 `org.freedesktop.Notifications`）。
- **周到的 Flatpak 集成：** 通过 `OnceLock` 一次性缓存沙盒状态，在受沙盒限制的视图（宿主机 PID / 挂载点）中显示简洁的毛玻璃提示，并使用 Wayland XDG 激活令牌和零僵尸进程的 `pidfd_open` + `AsyncFd` 回收机制启动 `cosmic-monitor`（或自定义的 `system_monitor_command`，在 Flatpak 中经由 `flatpak-spawn --host`）。

> [!TIP]
> 点击 **概览** Bento 网格中的任意摘要卡片即可直接跳转到对应的深度诊断标签页——也可以在 **设置 → 顶栏** 中直接配置自定义点击行为和各胶囊的可见性。

<details>
<summary><strong>浏览全部 7 个深度诊断标签页</strong></summary>

1. **CPU：** 可在 `60s` / `5m` 之间切换的面积迷你图、用户态/内核态/I/O 等待使用率细分、逐核心柱状矩阵（将 `>64` 核工作站整齐归并为 64 根柱）并支持稀疏/混合架构 `coretemp` 及 ARM64/平台温度回退、`cpufreq` 调频器/EPP/频率、平均负载，以及 CPU 占用前 5 的进程。
2. **GPU：** 多 GPU 切换器（NVIDIA NVML + Intel/AMD DRM）、`休眠 (D3)` RTD3 徽章、`软件显示` 检测（`simpledrm`、`virtio_gpu`、`vmwgfx`）、频率、功耗/功耗上限、VRAM/GTT、热点/显存温度、解耦的 `PCIe` TX/RX 吞吐量，以及可选启用的同 UID DRM `/proc/<pid>/fdinfo` 引擎使用率。
3. **传感器：** 顶部风扇快捷条，配备半圆形 RPM 仪表（含目标 RPM/故障遥测）、PWM 占空比读数、一键 **固定到顶栏** 开关，以及完整分组的 Linux `hwmon` 芯片树（`coretemp`、`acpi_fan`、`spd5118` DDR5 DIMM、`nvme`、`iwlwifi`、`acpitz`、USB-C `ucsi`、GPU `hwmon`）。
4. **存储：** 逐设备的读/写双序列迷你图、LUKS/LVM/RAID `dm_name` 底层磁盘关联、`UDisks2` NVMe/ATA SMART 健康诊断（`60 s` `TtlCache`，支持一键手动刷新），以及本地文件系统容量条（排除远程/Flatpak 绑定挂载噪声）。
5. **内存：** 已用/缓存/空闲分段 RAM 环形图、`60s` / `5m` 历史、`ZRAM` 压缩比与节省量、Linux `Zswap`/`Zswapped` 遥测、磁盘交换设备，以及 RAM 占用前 5 的进程。
6. **网络：** 物理网卡汇总 RX/TX 摘要、虚拟/容器与 VPN/Tailscale 筛选、逐网卡双序列迷你图、本次会话与开机以来的字节总量、错误/丢包计数器，以及按需显示的 `NetworkManager` Wi-Fi SSID、信号强度和协商速率元数据。
7. **电源：** 交流电源状态、单/双电池充放电功率、剩余时间、电池健康度/循环次数（基于标称 `voltage_min_design` 精确计算 Wh）、只读充电阈值、GPU 功耗读数，以及实时的 `system76-power` / `UPower.PowerProfiles` 电源模式（`性能`、`平衡`、`省电`）与可切换显卡模式。

</details>

<details>
<summary><strong>浏览 5 个一键顶栏布局预设</strong></summary>

每个预设都经过调校，可轻松容纳在 COSMIC 默认 `<= 500 px` 的面板翼区上限之内：

| 预设 | 默认宽度 | 包含模块 | 最适合 |
| :--- | :---: | :--- | :--- |
| **极简模式** | `123 px` | CPU % · 内存 % *（无边框）* | 超紧凑面板与窄程序坞 |
| **性能专业** *（默认）* | `483 px` | CPU 迷你图 + % + 封装 °C · GPU % + °C · 内存条 + % · 网络 ↓/↑ | 工作站、游戏与日常使用 |
| **温控监测** | `427 px` | CPU % + 封装 °C · GPU °C + W · 最高风扇 RPM · 存储读/写 *（独立胶囊）* | 散热、温度与磁盘 I/O |
| **全能遥测** | `498 px` | CPU % + °C · GPU %/D3 · 内存 % · 存储读/写 · 网络 ↓/↑ · 电池 % + W *（紧凑）* | 全遥测笔记本与工作站 |
| **仅微环** | `146 px` | CPU · GPU · 内存 · 电池的环形指示 *（台式机上电池自动隐藏）* | 高密度图标风格顶栏 |

</details>

<details>
<summary><strong>浏览三层配色工作室 &amp; 全部 13 套精选配色方案</strong></summary>

打开 **设置 → 配色**，即可直接在 440 px 弹窗内自定义每一个视觉层：

- **第 1 层 — 13 套精选配色方案：** *系统原生（实时强调色）*、*青绿与琥珀*、*Catppuccin Mocha*、*Catppuccin Latte*、*Nord Frost*、*Tokyo Night*、*Dracula*、*Gruvbox*、*Rosé Pine*、*Solarized*、*热力图谱*、*单色简约* 和 *赛博霓虹*。
- **第 2 层 — 各模块与各元素覆盖：** 可在全部 8 个 `ModuleId` 域（**CPU**、**GPU**、**内存**、**温度**、**风扇**、**存储**、**网络**、**电池**）中独立微调 9 种颜色与填充透明度元素（全局或按模块）。
- **第 3 层 — RGBA / HSVA / HEX 工作室与 WCAG 2.1 保护：** 调整色相/饱和度/明度/Alpha 滑块，粘贴 `#RRGGBB` / `#RRGGBBAA` HEX 代码，在纯色与“正常→警告→严重”阈值渐变之间切换，启用自动 **WCAG 2.1 AA / AAA** 对比度保护，并导出/导入经过验证的 **RON** 或 **JSON** 主题包（上限 `64 KiB`）。

</details>

---

## 架构

Pulse 在编译期强制执行严格的 crate 边界，使硬件采集器和配置模型完全无界面、易于测试，并与 GUI 工具包彻底隔离：

```mermaid
flowchart LR
    subgraph T["crates/pulse-telemetry (MPL-2.0 · Zero GUI / wgpu)"]
        HOT["Hot Tier<br/>OwnedFd + pread64<br/>/proc · coretemp · RTD3 NVML"]
        WARM["Warm Tier<br/>Open-on-Demand<br/>hwmon · cpufreq · PCIe · fdinfo"]
        COLD["Cold / Push Tier<br/>Tokio-Only zbus 6<br/>SMART 60s · Power · Wi-Fi"]
        ENG["TelemetryEngine<br/>PollMask · 60s/300s Rings"]
        HOT & WARM & COLD --> ENG
    end

    subgraph C["crates/pulse-config (MPL-2.0 · Zero GUI)"]
        CFG["PulseConfig v1 (RON)<br/>DeviceCapabilities<br/>TopBarFitPlan · PollPlan<br/>3-Tier RGBA / WCAG 2.1"]
    end

    subgraph A["crates/cosmic-ext-applet-pulse (GPL-3.0-only · Zero wgpu)"]
        POLLER["pulse-poller Thread<br/>mpsc::recv_timeout<br/>XDG Portal Alerts"]
        UI["PanelRenderKey Gate<br/>libcosmic tiny-skia UI<br/>Top Bar · 440 px Bento<br/>7 Tabs · Settings · pidfd"]
        POLLER --> UI
    end

    ENG -->|"SystemSnapshot"| CFG
    ENG -->|"Sweeps"| POLLER
    CFG -->|"PollPlan"| POLLER
    CFG -->|"Theme & Fit"| UI
```

> [!NOTE]
> **为什么完全不用 `wgpu`？** 在长期驻留的 Wayland 面板小程序中启用 Vulkan/Mesa `wgpu`，通常会额外增加 `~150–300 MiB` 的常驻驱动/上下文 RSS，并唤醒独立显卡。Pulse 借助 `iced_tiny_skia` 软件光栅化实现清晰渲染，使面板关闭时的内存保持在 `30 MiB` RSS 以下（PSS `24.9 MiB`），并在每次关闭时立即释放全部 `10.27 MiB` 的 HiDPI 弹窗 SHM 缓冲区。

---

## 经过验证的实时性能预算

以下所有数据均在 **System76 Bonobo WS**（Intel Core Ultra 9 275HX 24 核、NVIDIA GeForce RTX 5090 Laptop GPU 驱动 `595.104.02`、3840×2400 @ 200% HiDPI、Linux `7.2.15`）上的 Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` 中实时测得。完整的测试方法、`/proc/<pid>/task/*/comm` 线程清单、`strace -c` 系统调用表、20× 泄漏验证以及可复现的审计命令，均记录在 [`docs/PERFORMANCE.md`](./PERFORMANCE.md) 中。

| 指标 | 目标预算 | 实测结果 | 备注 |
| :--- | :--- | :--- | :--- |
| **发布版二进制大小** | 紧凑、零 GPU 库 | **`21.38 MiB`**（`22,417,632` B） | Fat LTO、已剥离符号（含 11 种 Fluent 语言 / `14,289` 个键及 `DeviceCapabilities`，较单语言基线 `+4.31%`；`.deb` **`6.23 MiB`** / `6,537,296` B）；`ldd` 仅链接 `libxkbcommon`、`libgcc_s`、`libm`、`libc` |
| **关闭空闲线程数（无 GPU / RTD3）** | `<= 8` 个线程 | **`8` 个线程**（最少 `8` / 最多 `8`） | `TOKIO_WORKER_THREADS=1`，单个 `pulse-poller` 系统线程；映射的 NVIDIA/CUDA 库为 `0` |
| **关闭空闲线程数（Active-D0 NVML）** | 记录精确增量 | **`9` 个线程** | 当独立显卡保持在活跃 PCI D0 状态时，`+1` 个 `cuda0000b00002d` NVIDIA 驱动线程 |
| **空间隐藏 GPU 零 NVML** | 被隐藏的 GPU 跳过 NVML | **`0 kB` NVML / `8` 个线程** | 因面板空间不足而隐藏的末尾 GPU 胶囊映射 `0` 个 NVIDIA/CUDA `.so` 文件（RSS `28.44 MiB` / PSS `24.12 MiB`） |
| **关闭空闲 RSS（无 GPU / RTD3）** | `< 30 MiB` | **`29.16 MiB`** VmRSS（PSS `24.91 MiB`） | Anon `6.06 MiB`、Shmem `360 kB`、`55` 个 FD；glibc `M_ARENA_MAX=2` |
| **关闭空闲 RSS（Active-D0 NVML）** | 记录精确增量 | **`49.24 MiB`** VmRSS（PSS `44.78 MiB`） | NVIDIA 驱动增量 `+20.09 MiB`（`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`）、Shmem `464 kB`、`74` 个 FD |
| **关闭空闲 CPU（120 s）** | 单核 `< 0.5%` | 无 GPU **`0.083%`** / Active-D0 **`0.108%`** | 在 `2 s` 关闭轮询间隔下，较加固前基线分别 **`-23.1%`** / **`-13.4%`** |
| **`strace` 稳态卫生** | `0` 次 `execve`、`0` 个 `timerfd` 循环 | **`0` 次遥测 `execve`**、**`0` 次 `timerfd_settime`** | 无 GPU 时 `48.19` 次系统调用/秒（`62.7 s` 内 `888` 次 `pread64` 对比 `10` 次 `openat`）；**`32.6 s` 内仅 `2` 次 NVML `ioctl`**（ADR 0003 15 s 退避） |
| **20× 弹窗开/关泄漏验证** | `0` 泄漏 | **`0` 线程、SHM 与 FD 泄漏**（20/20） | `9 ↔ 10 ↔ 9` 线程、`464 ↔ 10,976 ↔ 464 kB` SHM，`+0.3 s` 时 FD 立即 `114 → 83`（在 `86c0533` 上 `5/5` 验证）；每次关闭回收 `~12.2 MiB` |
| **弹窗打开时 CPU（440 px @ 200% HiDPI）** | 如实实时测量 | 概览 **`2.53%`**（`1 Hz`，**`-11.8%`**） | 已暂停（`0 Hz`）：`1.00%`（UI `0.25%`）；7 个标签页：**`0.58%–3.00%`**（**GPU `-31.6%`**、**存储 `-46.4%`**、**电源 `-30.1%`**）；设置：**`0.60%`** |
| **P0 溢出与韧性压力测试** | 零冻结 / 崩溃 / panic | **全部通过** | 全部 5 个预设 + 8 个模块 @ 大号字体（`1,511/540 px`）+ 设置打开状态下 `Top→Left→Bottom→Right→Top`（`0` 个面板/弹窗错误），另有 25 次主题切换与损坏 RON 恢复 |

> [!NOTE]
> **线程透明度：** Pulse 自身的 D-Bus 栈（`zbus 6.6.0`）严格仅使用 Tokio，零 `async-io`/`blocking` 依赖；仅有的一对 `async-io` + `blocking-1` 线程完全来自上游 `libcosmic` 的 `a11y`（`accesskit_unix@6c20249` → `zbus 5.19.0`）。完整线程清单请参阅 [`docs/PERFORMANCE.md`](./PERFORMANCE.md)。

### 坦诚的生态对比

下列每款监视器都面向不同的桌面环境或设计理念。以下是对 Pulse 所处定位的坦诚架构对比：

| 能力 | **Pulse**（`cosmic-ext-applet-pulse`） | **Astra Monitor** *（GNOME）* | **轻量级 COSMIC 小程序** *（例如 `minimon`、基于 `sysinfo` 的实现）* |
| :--- | :--- | :--- | :--- |
| **目标桌面** | Pop!_OS COSMIC™ 26.04+ 原生（`libcosmic` + Wayland） | GNOME Shell（GJS / GTK / Clutter） | COSMIC™ 面板（`libcosmic`） |
| **渲染器 / GPU 初始化** | `tiny-skia` 软件渲染（未启用任何 `wgpu` 特性） | GNOME Shell 合成器（Clutter/Cogl） | 通常为默认 `libcosmic`（`wgpu` / Vulkan 初始化）或极简文本 |
| **运行时线程与堆调优** | `TOKIO_WORKER_THREADS=1`、glibc `M_ARENA_MAX=2`、`malloc_trim(0)` | 运行在 `gnome-shell` JS 进程内 | 通常为按核心数扩展的默认 Tokio 运行时 |
| **遥测采集方式** | 总线感知的三层 Rust 实现（`Hot` `OwnedFd`+`pread64` / `Warm` 按需打开 / `ColdPush` D-Bus） | GJS + `libgtop` + 周期性 CLI/sysfs 探测 | 通常为 `sysinfo` crate 快照 |
| **零遥测子进程** | 是 — 严格零 shell / CLI 工具 | 部分（某些后端依赖 `nvidia-smi` / `sensors` 等辅助工具） | 通常是（通过 `sysinfo`） |
| **NVIDIA RTD3 D3cold 保护** | 初始化前 PCI `runtime_status` 门控 + ADR 0003 15 s 空闲退避 + 安全 D3cold 释放 | 可配置轮询 / 外部工具 | 常常缺失，或轮询时唤醒独立显卡 |
| **深度诊断与传感器** | 440 px 毛玻璃 Bento 概览 + 7 个标签页（含完整 `hwmon`、SMART、ZRAM/Zswap、电源） | 丰富的 GNOME 弹出菜单与图表 | 紧凑顶栏 / 轻量弹窗摘要 |
| **主题与无障碍** | 内联三层 RGBA/WCAG 2.1 配色工作室、13 套配色方案、RON/JSON 主题包、`a11y` | 丰富的 GNOME 样式设置 | 继承基础 COSMIC 主题 / 强调色 |
| **权限姿态** | 严格只读、零 `sudo`/Polkit、零 `X-HostWaylandDisplay`、Flatpak `--device=dri` | GNOME Shell 扩展（进程内运行） | 因小程序而异 |

---

## 安装与快速上手

### 1. COSMIC Store / Flatpak（沙盒安装）

在 [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak) 中发布后，即可在 **COSMIC Store** 中搜索 **Pulse**，或添加 COSMIC Flatpak 远程仓库并通过终端安装：

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> 在 Flatpak 沙盒内，Linux PID 与挂载命名空间隔离会限制对宿主机 `/proc/<pid>` 进程列表和宿主机挂载点的访问。Pulse 将沙盒权限严格保持在最小范围（仅 `--device=dri`，绝不使用 `--filesystem=host` 或 `--filesystem=/sys/*`），并在这些视图中显示一个低调的一键 **打开系统监视器** 辅助按钮。如果您希望在 Pulse 内部直接查看完整、不受沙盒限制的宿主机进程与挂载点信息，请安装下方的原生 `.deb` 包。

### 2. 原生 `.deb` 包（完整宿主机遥测）

从 [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases) 下载最新的 `.deb` 和 `SHA256SUMS`，校验校验和后安装：

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

或者从源码本地构建 `.deb`（需要 [`cargo-deb`](https://github.com/kornelski/cargo-deb)）：

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. 从源码构建与离线发行版打包

安装稳定版 Rust `>= 1.93`（`edition = "2024"`）、[`just`](https://github.com/casey/just) 以及 Pop!_OS 原生构建头文件：

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

克隆仓库，构建 fat-LTO 发布版二进制（`just`），然后安装到 `~/.local`（默认）或自定义前缀：

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# Build optimized release binary and install to ~/.local
just
just prefix="$HOME/.local" install

# Or install system-wide / uninstall
just prefix=/usr/local install
just uninstall
```

**发行版打包者（`rootdir` / `DESTDIR` 与离线 vendoring）：**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### 将 Pulse 添加到 COSMIC 面板 / 程序坞

1. 打开 **COSMIC 设置** → **桌面** → **面板**（或 **程序坞**）。
2. 点击 **配置面板小程序** → **添加小程序**。
3. 选择 **Pulse**，并将其放置在您偏好的面板区域（**开头**、**中间** 或 **末尾**）。

---

## 支持的语言

Pulse 内置 **11 种完整的 Wave-1 从左到右（LTR）语言**（**共 `14,289` 个经过验证的 Fluent 键；每种语言 `1,299` 个键**），通过 [`i18n-embed`](https://crates.io/crates/i18n-embed) 和 [Project Fluent](https://projectfluent.org/) 嵌入，同时提供 11 种语言的 `.desktop` 与 AppStream `metainfo.xml` 元数据，以及位于 [`docs/i18n/`](../) 下的翻译文档：

| 语言代码 | 语言 | 界面目录 | 文档 |
| :--- | :--- | :--- | :--- |
| `en` | 英语 *（规范回退语言）* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | 德语（*Deutsch*） | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | 西班牙语（*Español*） | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | 法语（*Français*） | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | 意大利语（*Italiano*） | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | 日语（*日本語*） | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | 韩语（*한국어*） | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | 波兰语（*Polski*） | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | 葡萄牙语 — 巴西（*Português (Brasil)*） | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | 俄语（*Русский*） | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | 简体中文（*简体中文*） | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](./README.md) |

- **自动协商 COSMIC 桌面语言：** 将地区性桌面语言标签准确映射（`zh-CN` / `zh-SG` → `zh-Hans`、`es-ES` / `es-MX` → `es`、`de-DE` → `de`、`fr-FR` → `fr`、`pt-BR`、`ru-RU` → `ru`、`pl-PL` → `pl`、`it-IT` → `it`、`ja-JP` → `ja`、`ko-KR` → `ko`），并且只将当前语言和英语回退加载到内存中（在 `de_DE.UTF-8` 下实测 `RssAnon` 仅 `+844 kB`）。
- **严格的 CI 校验（`just check-i18n`）：** 强制要求全部 11 种语言 100% 键/变量一致、斯拉夫语言（`ru`、`pl`）的 4 种 CLDR 复数形式、`PanelStr`（`<= 32` B）与 `A11yStr`（`<= 64` B）UTF-8 字节上限、商标保留，以及 `440 px` 弹窗宽度预算。

---

## 严格只读与最小权限保证

Pulse 围绕可验证、由 CI 强制执行的安全边界构建：

- **严格只读遥测：** 仅读取 `/proc`、`/sys`、受 RTD3 门控的 `libnvidia-ml.so.1` 以及只读 D-Bus 端点。绝不写入 `/sys` 或硬件控制节点。
- **零权限提升：** 绝不请求 `root`、`sudo`、`CAP_SYS_RAWIO` 或 Polkit 认证。
- **零遥测子进程：** 绝不调用 shell、`nvidia-smi`、`sensors`、`smartctl`、`lscpu` 或 `ps`。
- **零 `X-HostWaylandDisplay`：** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` 完全不包含 `X-HostWaylandDisplay`。
- **最小化 Flatpak 沙盒：** 仅使用 `--device=dri`（绝不使用 `--device=all`、`--filesystem=/sys/*` 或 `--filesystem=host`），将 `--share=network` 严格限定用于 `/proc/net/dev` 宿主机网卡可见性（零出站套接字），并通过零权限的 `org.freedesktop.portal.Notification` 发送告警。

完整的 Flatpak `finish-args` 审计表、威胁模型以及私密漏洞报告 SLA，请参阅 [`SECURITY.md`](./SECURITY.md)。

---

## 贡献与开发

欢迎贡献！所有拉取请求都必须遵守 Pulse 的净室原创规则、SPDX 文件头、架构不变量以及 **开发者原创证书（Developer Certificate of Origin，`git commit -s`）**。

### 快速验证命令

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### 工作区 crate 边界

| Crate | 许可证 | 职责范围与允许的依赖 |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | 无界面的三层 Linux 遥测引擎（`Hot` / `Warm` / `ColdPush`，8 个硬件域，`RingBuffer`）。**零** `libcosmic`、`iced`、`wgpu`、`sysinfo`、`regex`、`async-io` 或 `blocking` 依赖。 |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | 带版本的 `cosmic-config` v1（RON）架构、三层 RGBA/WCAG 主题、`DeviceCapabilities` 以及 `TopBarFitPlan`/`PollPlan`。**仅** 依赖 `cosmic-config`（`macro`）、`serde`、`ron` 和 `pulse-telemetry`。 |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | COSMIC 面板小程序二进制：`pulse-poller`、零抖动顶栏、440 px 毛玻璃 Bento 概览、7 个标签页、设置与配色工作室、Portal 告警，以及 11 种语言的 Fluent 界面。 |

### 添加传感器采集器或翻译

- **新的硬件传感器 / 采集器：** 在 `crates/pulse-telemetry` 中实现一个纯粹、经过单元测试的只读解析器（选择合适的 `Hot`、`Warm` 或 `ColdPush` 层级，并确认零子进程/零写入），通过 `pulse_config::DeviceCapabilities` 暴露所需的能力标志，使用 `fl!()` 键接入界面视图，并通过 `cargo run --release -p pulse-telemetry --all-features --example dump` 进行实时基准测试。
- **新增或改进翻译：** 编辑 `i18n/<locale>/cosmic_ext_applet_pulse.ftl` 中的 Fluent 目录（或 `docs/i18n/<locale>/` 下的文档镜像），逐字保留品牌/商标术语，然后运行 `just check-i18n && just test`。

### 文档索引

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — 开发环境配置、crate 边界、不变量、本地化指南与 DCO 政策
- [`SECURITY.md`](./SECURITY.md) — 威胁模型、完整的 Flatpak `finish-args` 审计与漏洞报告
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Pop!_OS 26.04 实时基准测试、线程清单、`strace` 审计与 20× 泄漏验证
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — 发布与分发检查清单（GitHub、`pop-os/cosmic-flatpak`、COSMIC Orbit）
- [`CHANGELOG.md`](./CHANGELOG.md) — 完整的版本历史

---

## 许可与商标声明

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** 采用 **GNU 通用公共许可证 v3.0 only（`GPL-3.0-only`）** 授权——参见 [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0)。
- **`crates/pulse-telemetry`** 和 **`crates/pulse-config`** 采用 **Mozilla 公共许可证 2.0（`MPL-2.0`）** 授权——参见 [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0)。

COSMIC™ 是 System76, Inc. 的商标。Pulse（`cosmic-ext-applet-pulse`）是一个独立的社区项目，与 System76, Inc. 无任何关联，亦未获得其认可。参见 [`NOTICE`](../../../NOTICE)。

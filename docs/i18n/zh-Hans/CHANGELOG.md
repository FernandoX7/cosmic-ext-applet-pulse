# 更新日志

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> |
  <a href="../de/CHANGELOG.md">Deutsch</a> |
  <a href="../es/CHANGELOG.md">Español</a> |
  <a href="../fr/CHANGELOG.md">Français</a> |
  <a href="../it/CHANGELOG.md">Italiano</a> |
  <a href="../ja/CHANGELOG.md">日本語</a> |
  <a href="../ko/CHANGELOG.md">한국어</a> |
  <a href="../pl/CHANGELOG.md">Polski</a> |
  <a href="../pt-BR/CHANGELOG.md">Português (Brasil)</a> |
  <a href="../ru/CHANGELOG.md">Русский</a> |
  <strong>简体中文</strong>
</p>

本文件记录 **Pulse**（`cosmic-ext-applet-pulse`）的所有重要变更。

本日志格式基于 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)，且本项目遵循 [语义化版本（Semantic Versioning）](https://semver.org/spec/v2.0.0.html)。

## [0.1.1] - 2026-12-10

### 修复
- **Flatpak 内部绑定挂载过滤（`crates/pulse-telemetry`）：** 在 Flatpak 沙箱运行时，`is_flatpak_internal_mount()` 现已排除应用私有的 `/var/{cache,config,data,tmp}` 及用户主目录配置/主题绑定挂载（`/.config`、`/.var/app`、`/.local/share/{flatpak,fonts,icons,themes}`、`/.fonts`、`/.icons`、`/.themes`），防止 `/var/tmp` 等容器路径泄漏到 `storage.mounts`、概览存储卡片、存储标签页、顶栏指示器或磁盘告警中，同时完整保留宿主机原生挂载及通过 Flatseal 授权的挂载点。

## [0.1.0] - 2026-12-10

**Pulse** 首个公开发布版本——专为 Pop!_OS COSMIC™ 26.04+ 桌面原生打造的严格只读硬件遥测与传感器监视器小程序。

### 新增

#### 遥测引擎（`crates/pulse-telemetry`，`MPL-2.0`）
- **总线感知的三层遥测架构（`TelemetryEngine` + `PollMask`）：**
  - **热层（Hot Tier）：** 亚毫秒级持久化 `OwnedFd` + `pread64` 读取 `/proc/stat`、`/proc/loadavg`、`/proc/meminfo`、`/proc/swaps`、`/proc/diskstats`、`/proc/net/dev`、`coretemp` 封装传感器及 `/sys/class/power_supply/*`。
  - **温层（Warm Tier）：** 针对慢速/可移除 `hwmon` 总线（`spd5118` DDR5 DIMM、`nvme`、`acpi_fan`、`iwlwifi`、`acpitz`、USB-C `ucsi`）、逐核心 `cpufreq`、`/proc/mounts` + `statvfs`、CPU/RAM 占用前 5 的 `/proc/<pid>` 进程以及解耦的 `GPU_NVML_PCIE` 字节计数器按需打开扫描。
  - **冷层 / 推送层（Cold / Push Tier）：** 仅基于 Tokio 的 `zbus 6` 只读 D-Bus 集成，涵盖 `UDisks2` NVMe/ATA SMART 健康状态（60 s `TtlCache`，支持手动刷新）、`com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` / `net.hadess.PowerProfiles` 电源模式与显卡模式，以及 `org.freedesktop.NetworkManager` Wi-Fi SSID/信号元数据。
- **RTD3 安全的 NVIDIA NVML 与多 GPU DRM 支持：**
  - 在 `Nvml::init()` 以及每次查询之前严格检查 PCI `power/runtime_status`，确保 Pulse 绝不唤醒处于 D3cold 挂起状态的独立显卡。
  - 在连续 3 次 0% GPU 采样后启用 ADR 0003 15 秒空闲退避、唤醒后功耗尖峰过滤，以及在全部 NVIDIA GPU 处于挂起状态时采用安全的 D3cold `mem::forget` 释放语义。
  - 支持 Intel 与 AMD DRM sysfs GPU 遥测（频率、VRAM/GTT、使用率、内嵌 `hwmon`）以及按需启用的同 UID `/proc/<pid>/fdinfo` 引擎使用率分析。
- **有界滚动历史：** 固定容量的 `60s` 和 `300s` `RingBuffer` 历史缓冲区，零无界堆增长。

#### 配置与主题引擎（`crates/pulse-config`，`MPL-2.0`）
- **带版本的 `cosmic-config` v1（RON）架构：** 具备向前兼容的 `#[serde(default)]` 架构，可在文件损坏或残缺时安全回退；支持按胶囊 `enabled` 开关、网卡可见性筛选（`hidden_nics`、`show_virtual_nics`、`show_vpn_nics`）、传感器别名/隐藏、显示单位、轮询间隔以及可自定义的 `system_monitor_command`。
- **三层 RGBA 与 WCAG 2.1 主题引擎：**
  - 13 套精选配色方案（*系统原生*、*青绿与琥珀*、*Catppuccin Mocha*、*Catppuccin Latte*、*Nord Frost*、*Tokyo Night*、*Dracula*、*Gruvbox*、*Rosé Pine*、*Solarized*、*热力图谱*、*单色简约*、*赛博霓虹*）。
  - 自动 WCAG 2.1 对比度保护（`AA` / `AAA` 自动调整）以及确定性的 RON / 紧凑 JSON 可分享主题包导出与导入（上限 64 KiB）。
- **可组合顶栏、空间预算引擎与最小轮询规划器：** 5 套符合人体工学的一键布局预设（*极简模式*、*性能专业*、*温控监测*、*全能遥测*、*仅微环*，均满足 `<= 500 px`）、固定宽度的 `estimate_slot_width_px` 零抖动槽位估算、确定性的 `TopBarFitPlan`（`fit_top_bar_to_budget` / `fit_top_bar_to_budget_with_cross`，支持优先级隐藏、分隔符清理及保底可点击图标回退），以及感知适配结果的 `required_poll_mask_for_fit` 门控，确保关闭的面板和因空间隐藏的胶囊永不唤醒慢速总线或 NVIDIA NVML。

#### COSMIC 小程序界面与运行时（`crates/cosmic-ext-applet-pulse`，`GPL-3.0-only`）
- **零抖动 COSMIC 面板顶栏：** 通过 `suggested_size(bool)` / `suggested_padding(bool)` 支持水平与垂直面板，结合 `PanelRenderKey` 脏标记门控、缓存的 `tiny-skia` 迷你图/微环/进度条/多核柱状图以及悬停提示。
- **440 px 毛玻璃 Bento 概览：** 原生 COSMIC 毛玻璃弹窗模糊（`app_popup` / `destroy_popup`），内置 5 张可交互摘要卡片（CPU、带 D3 徽章的多 GPU、带半圆形 RPM 仪表的风扇与温度、已用/缓存/空闲环形图 + ZRAM/Swap 内存卡片，以及全宽存储 I/O + SMART 卡片）。
- **7 个深度诊断标签页：** 独立可滚动标签页，覆盖 **CPU**（`60s`/`5m` 迷你图、逐核心矩阵、cpufreq、高占用前 5 进程）、**GPU**（多 GPU 选择器、频率、PCIe TX/RX、功耗/D3 状态、可选 DRM `fdinfo`）、**传感器**（带固定到顶栏的风扇仪表 + 完整分组 `hwmon` 芯片树）、**存储**（逐设备读写迷你图、SMART 诊断、手动刷新、挂载点）、**内存**（环形图、ZRAM 压缩比、Zswap、交换设备、高占用前 5 内存进程）、**网络**（物理/虚拟/VPN 筛选、逐网卡双序列迷你图、Wi-Fi 元数据）和 **电源**（交流电/电池功率、剩余时间、健康度/循环次数、充电阈值、电源模式与显卡模式）。
- **内联设置与自定义工作室：** 5 个集成子标签页（`顶栏`、`配色`、`传感器`、`告警`、`常规`），包含静态实时顶栏预览、弹窗原生三层 RGBA/HSVA/HEX/WCAG 配色工作室、阈值规则编辑器以及完整 RON 配置导出/导入。
- **零权限桌面告警：** 具备严重度升级与冷却迟滞的阈值告警评估器，优先通过 XDG Desktop Portal（`org.freedesktop.portal.Notification`）派发通知，并在需要时平滑回退至 `org.freedesktop.Notifications`。
- **Flatpak 沙盒感知与安全系统监视器启动：** 通过 `OnceLock` 缓存沙盒检测状态，提供情境化的内联提示横幅，并使用 XDG 激活令牌与零僵尸 `pidfd_open` + `AsyncFd` 回收机制一键启动 `cosmic-monitor` / `flatpak-spawn --host`。
- **运行时效率：** `TOKIO_WORKER_THREADS=1`、glibc `M_ARENA_MAX=2`、弹窗关闭时调用 `malloc_trim(0)` 收缩堆内存、关闭时清除瞬态缓存，以及零 `wgpu` 运行时初始化。
- **本地化（`i18n/`）：** 基于 Project Fluent 的本地化方案（`i18n-embed` / `rust-embed`），包含 11 套完整的 Wave-1 LTR 语言目录（共 `14,289` 个键；`en`、`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko` 每种语言 `1,299` 个键）。

#### 视觉资产、打包与文档
- 净室原创 128×128 全彩 COSMIC 风格应用图标（`io.github.fernandox7.CosmicExtAppletPulse.svg`）以及单色符号面板图标（`io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`）。
- 11 种语言的 AppStream `metainfo.xml`（包含 `<summary>`、`<description>`、截图 `<caption>`、`<requires>`/`<recommends>` 显示尺寸、`<supports>` 交互方式、项目 URL 以及 `0.1.0` 发布说明）、6 张全新 Pop!_OS COSMIC 26.04 深色/浅色/诊断/工作室截图、最小权限可收缩 `.desktop` 文件（`X-OverflowMinSize=1`，零 `X-HostWaylandDisplay`）、原生 Debian `.deb` 打包（`cargo-deb`）、加固的 `pop-os/cosmic-flatpak` JSON 清单 + 离线 `cargo-sources.json`，以及 COSMIC Orbit 目录 JSON。
- 完善的文档体系：`README.md`、`docs/PERFORMANCE.md`、`docs/PUBLISHING.md`、`CONTRIBUTING.md`、`SECURITY.md`，以及升级至 `ubuntu-26.04` 的 GitHub Actions CI。

### 安全与性能加固（v0.1.0 发布前审计）
- **跨设备 `DeviceCapabilities` 引擎与自适应硬件支持：**
  - **遥测（`pulse-telemetry`）：** 新增 Linux `Zswap`/`Zswapped` 内存解析；DRM 集成显卡/独立显卡/`软件显示`（`simpledrm`、`virtio_gpu`、`vmwgfx` 等）分类，DRM 热点/显存温度、功耗上限、显存频率与风扇 PWM；风扇 `target_rpm`/故障字段；ARM64/平台/`thermal_zone` CPU 温度回退；双电池汇总与标称 `voltage_min_design` Wh 计算；在 `system76-power` 之外同步监听 `UPower.PowerProfiles` D-Bus 信号；`115%` 瞬态 NVML 功耗裕度与 `lib_missing` 锁存；LUKS/LVM/RAID 的 `dm_name`/底层磁盘解析以及远程/Flatpak 挂载点过滤；优先使用协商后的 Wi-Fi 速率。
  - **配置与预算（`pulse-config`）：** 新增直接由 `SystemSnapshot` 推导的零系统调用 `DeviceCapabilities`、感知可见性的 `fit_top_bar_to_budget_with_visibility`（不存在的硬件胶囊占用 `0 px`，绝不挤掉可见胶囊）、感知设备能力与瞬时隐藏状态的 `required_poll_plan_for_fit_with_context`，以及默认 `ClickBehavior::JumpToTab(TabId::Overview)`。
  - **自适应界面与告警（`cosmic-ext-applet-pulse`）：** 将 `风扇` 标签页重命名为 **`传感器`** 并重新平衡页眉标签页宽度；新增 **`省电`** 电源模式徽章；在概览 Bento 卡片、全部 7 个诊断标签页及设置（`未检测到` 硬件徽章）中优雅适配 **`软件显示`**、**`Zswap`**、`>64` 核 CPU 柱状分组、紧凑的 5 位数风扇 RPM 仪表、无风扇台式机与虚拟机零传感器回退；在 `AlertEvaluator` 中新增迟滞死区与静态系统挂载点过滤（`/recovery`、`/boot`、`/efi`）。
- **Flatpak 清单加固、离线发行版打包与 CI 升级：**
  - 使用官方 JSON `$schema`、`cargo --offline fetch/build --locked` 加固 `packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`，并将许可证文件安装至 `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`（`LICENSE-GPL-3.0`、`LICENSE-MPL-2.0`、`NOTICE`）。
  - 新增 `scripts/check-flatpak-sources.py`（`just check-flatpak-sources`），校验 100% `Cargo.lock` ↔ `cargo-sources.json` 一致性（含 git 子 crate 路由）、Flatpak 清单最小权限/锁定不变量以及 COSMIC Orbit 提交架构。
  - 将 `justfile` 与 COSMIC Orbit 及发行版打包流程对齐（`default = build-release`、`rootdir`/`DESTDIR`/`prefix`、`just vendor`、`just build-vendored`），设置工作区 `rust-version = "1.93"` 及 crate 元数据，并将 GitHub Actions CI（`ubuntu-26.04`）升级为涵盖 11 种语言 `check-i18n`、`check-flatpak-sources`、`RUSTDOCFLAGS="-D warnings" cargo doc`、无界面 crate 边界强制检查及暂存 `just install` 验证。
- **P0 面板空间预算安全与弹窗缩放保护：** 添加 `X-OverflowMinSize=1`，使 `cosmic-panel` 将 Pulse 归类为可收缩小程序并下发实时 `SuggestedBounds`，避免在弹窗打开时驱逐父表面；实现 `pulse_config::budget`（`TopBarFitPlan`、水平/垂直主轴适配、孤立分隔符清理、保底紧凑图标回退）、安全翼区上限（面板 `540/500 px`、程序坞 `720/640 px`）、弹窗打开期间单调宽度上限（`popup_safe_budget_px`）、符合人体工学的预设宽度调优（`全能遥测` 从 `892 -> 498 px`），以及感知适配结果的 `PollMask` 裁剪（经实测，当末尾 GPU 胶囊因空间不足隐藏时映射 `0 kB` NVML / `8` 个线程）。
- **空间预算设置工作室与界面精雕：** 将 `views/settings/top_bar` 拆分为 7 个专注的子模块并接入实时 `SettingsContext::panel_fit()`，配备实时空间预算进度条、`适配良好` / `因空间不足隐藏 N 项` / `图标回退` 状态胶囊、感知方向的预设宽度指示、优先级提示以及琥珀色 `已隐藏 — 空间不足` 模块徽章；修复顶栏 `暂停`/`设置`/`关闭` 提示框定位（`Position::Left`、`6 px` 间距、`300 ms` 延迟），避免遮挡 8 标签页导航栏；使 `colors.rs` 弹窗外框随 `popup_theme_ctx` 联动并施加 WCAG 2.1 对比度保护，对齐适配 `10000 RPM` 的 `60 px` 等宽告警读数，居中均分分段控件，并强化高对比度表面与边框清晰度。
- **共享 COSMIC 界面原语套件与架构清理：** 提取具体的非泛型毛玻璃原语（`src/widgets/primitives.rs`），将 `src/applet/` 拆分为聚焦的领域归约器（`navigation`、`popup`、`settings`、`telemetry`），将 `src/model/`、`src/widgets/charts/`、全部 5 张概览卡片及全部 7 个诊断标签页重构为模块化目录（单文件 `< 900` 行生产代码），并消除重复样式闭包和 `core::slice::sort` 膨胀（单语言发布基线 `21,491,552` B / `20.50 MiB`，净增量 `+36.9 KiB` / `+0.18%`，`.bss` `11,476` B）。
- **按活跃标签页选择性缓存失效与零分配热路径：** 新增按活跃标签页量化的选择性失效机制（`TabChartCaches::invalidate_for_active_tab`），借助 `OnceLock` 缓存字符串消除 `build_panel_frame` 中每次采样的 Fluent `RwLock`/String 抖动，消除 `TabUiState::record_snapshot` 中每次采样的磁盘/网卡键克隆，将 `Canvas` 程序统一为 `ChartProgram`，合并逐核心柱状绘制，并在关闭时立即同步 `TelemetryEngine` 模式并释放逐核心 `coretemp` FD，无需等待下次扫描。
- **Pop!_OS 26.04 实机验证（`docs/PERFORMANCE.md`）：** 100% 通过 P0 溢出与方向切换极限测试（`Top→Left→Bottom→Right→Top`，8 模块 @ 大号字体 `1,511/540 px · 隐藏 6 项`，`0` 个面板错误）及 20/20 次开/关零泄漏循环（`9↔10` 线程、`464↔10,976 kB` SHM、`83↔114` FD，每次关闭回收 `~12.2 MiB`），将 120 s 关闭空闲 CPU 降至无 GPU **`0.083%`**（`-23.1%`，RSS `29.16 MiB` / PSS `24.91 MiB`，`8` 线程）和 Active-D0 RTX 5090 **`0.108%`**（`-13.4%`，RSS `49.24 MiB`，`9` 线程），并大幅降低弹窗打开时的 CPU 占用：概览（`2.53%`，`-11.8%`）、GPU（`1.08%`，`-31.6%`）、存储（`0.67%`，`-46.4%`）、电源（`0.58%`，`-30.1%`）与内存（`1.67%`，`-13.0%`）。

### 国际化（第一波：11 种语言）
- **10 种全新完整 LTR 翻译（共 `14,289` 个 Fluent 键）：** 在规范英语（`en`）之外，新增德语（`de`）、西班牙语（`es`）、法语（`fr`）、巴西葡萄牙语（`pt-BR`）、俄语（`ru`）、简体中文（`zh-Hans`）、波兰语（`pl`）、意大利语（`it`）、日语（`ja`）和韩语（`ko`）的完整 `1,299` 键 Fluent 目录，确保商标安全的地道术语（`Pulse`、`COSMIC™`、`Pop!_OS`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`、`System76`），并为俄语和波兰语提供完整的 4 形式 CLDR 斯拉夫语复数规则（`one`/`few`/`many`/`other`）。
- **自动化 FTL 校验器（`scripts/check-i18n.py`）：** 新增零外部依赖的 Python 国际化审计脚本并接入 `just check-i18n`（`--require-all`）和 `just test`，强制检查 SPDX 文件头、全部 11 种 Wave-1 语言的 100% 键/变量一致性、斯拉夫语 CLDR 复数块、`PanelStr`（`<= 32` B）与 `A11yStr`（`<= 64` B）UTF-8 字节上限，以及 440 px 页眉/设置/提示框宽度预算。
- **多语言 Rust 格式化与协商测试（`src/localize.rs`）：** 强制验证精确的 11 语言嵌入、全部 `14,289` 个键及 24 个复数键在 10 个数值下的零错误 Fluent 渲染、斯拉夫语三词干复数校验，以及全部 12 组地区语言协商映射（`de-DE`、`es-ES`、`es-MX`、`fr-FR`、`pt-BR`、`ru-RU`、`zh-CN`/`zh-SG` → `zh-Hans`、`pl-PL`、`it-IT`、`ja-JP`、`ko-KR`，以及 `en-US`/`xx-YY` 英语回退）。
- **本地化桌面入口与 AppStream 元数据：** 为 `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` 添加全部 11 种语言的 `Comment[]` 与 `Keywords[]`，为 `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` 添加全部 11 种语言的 `<summary>`、`<description>` 与截图 `<caption>`（通过 `just check-metainfo` 验证，同时保持 `Name=Pulse` 及零 `X-HostWaylandDisplay`）。
- **Pop!_OS 440 px 多语言实机视觉修复（`cf39170`、`176def4`）：** 在 Pop!_OS 26.04 `cosmic-panel` 中实机审计德语、俄语、简体中文与日语（12/12 视图像素级整洁，`0` 条弹窗日志错误），收紧多语言下的概览卡片标题、内存图例标签（`de`、`ru`、`ja`、`pl`）、底栏按钮与预设标题，确保在 440 px 宽度下单行完美贴合。
- **经验证的 11 语言发布体积（`docs/PERFORMANCE.md`）：** 最终剥离符号的 fat-LTO 发布二进制为 `22,417,632` B（`21.38 MiB`，较单语言基线 `+904.38 KiB` / `+4.31%`），原生 `.deb` 为 `6,537,296` B（`6.23 MiB`，`+163.37 KiB` / `+2.63%`），`Cargo.lock` 依赖零变化；同时在 `de_DE.UTF-8` 冷启动关闭空闲 Active-D0 实机抽查中测得 VmRSS `51.07 MiB` / PSS `46.68 MiB` / `RssAnon` `+844 kB` / SHM 增量 `0 kB` / `9` 线程 / `74` FD。

[0.1.1]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases/tag/v0.1.0

# 安全策略

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <strong>简体中文</strong>
</p>

## 受支持的版本

| 版本 | 是否支持 |
| :--- | :--- |
| `0.1.x` | 是 |

安全修复将向后移植至当前次要版本分支，并通过 GitHub Releases（`.deb`）以及 `pop-os/cosmic-flatpak`（COSMIC Store）发布。

---

## 安全架构与威胁模型

Pulse 从零开始即被设计为面向 Pop!_OS COSMIC™ 桌面的 **最小权限、严格只读** 硬件遥测小程序。

### 核心安全不变量

1. **严格只读的硬件遥测（零写入、零提权）：**
   - Pulse 仅读取标准的非特权 Linux 内核伪文件系统（`/proc/*`、`/sys/class/*`、`/sys/devices/*`、`/sys/bus/pci/devices/*`）、动态加载的 `libnvidia-ml.so.1`（仅在 GPU 已处于活跃 PCI D0 状态时访问，绝不唤醒 D3cold 休眠中的 GPU）以及只读 D-Bus 属性/信号。
   - Pulse **绝不** 请求 `root`、`sudo`、Polkit 认证、`CAP_SYS_RAWIO`，或对 `/sys` 及硬件控制节点的写权限（不提供风扇曲线写入、电压调校、超频或电源模式修改）。

2. **零遥测子进程：**
   - Pulse **绝不** 派生 shell 或外部 CLI 工具（`nvidia-smi`、`sensors`、`smartctl`、`ip`、`iw`、`df`、`ps`、`lscpu`）来采集遥测数据。所有解析均采用内存安全的 Rust 直接基于内核文件、文件描述符（`pread64`）、NVML C 绑定以及仅基于 Tokio 的 `zbus 6` D-Bus 调用实现。

3. **受限且经净化的用户主动系统监视器启动：**
   - Pulse 中唯一的外部进程启动路径是用户点击弹窗底栏的 **打开系统监视器** 按钮（默认：`cosmic-monitor`，可通过 `system_monitor_command` 自定义）。
   - 包含 NUL 或换行符的命令字符串会被拒绝；合法命令不经由 shell，而是按 ASCII 空白拆分 argv 后直接通过 `execve` 执行。
   - 在 Flatpak 内部，启动流程经由 `flatpak-spawn --host` 并传递 XDG Wayland 激活令牌（`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`），子进程则通过 Linux `pidfd_open` + Tokio `AsyncFd`（`epoll`）异步回收，实现零僵尸进程且零额外系统线程。

4. **最小权限桌面入口（零 `X-HostWaylandDisplay`）：**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` 完全不包含 `X-HostWaylandDisplay`，防止特权 Wayland 合成器显示逃逸。

5. **最小化 Flatpak 沙盒权限（CI 强制验证）：**
   - Flatpak 清单（`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`）采用严格离线构建（`CARGO_NET_OFFLINE=true`，`cargo --offline fetch/build --locked`），将许可证声明安装至 `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`，并在每次提交时由 `scripts/check-flatpak-sources.py`（`just check-flatpak-sources`）进行审计。
   - Pulse 明确禁止使用 `--device=all`、`--filesystem=host`、`--filesystem=home`、`--filesystem=/sys/*`、`--socket=x11`、`--socket=fallback-x11`、`--talk-name=org.freedesktop.Notifications` 以及未使用的 `--system-talk-name=org.freedesktop.UPower`。
   - 桌面告警通知优先通过零权限的 XDG Portal 接口（`org.freedesktop.portal.Notification`）发送，仅在无 Portal 的原生安装环境中回退至 `org.freedesktop.Notifications`。

   **完整的 Flatpak `finish-args` 清单（与清单文件 100% 一致）：**

   | 标志 | 作用域 | 严格只读依据 |
   | :--- | :--- | :--- |
   | `--share=ipc` | 沙盒 IPC | 与合成器进行 Wayland 共享内存（`softbuffer` / SHM）表面传输。 |
   | `--share=network` | 宿主机网络命名空间 | 仅用于获取 Linux 宿主机网络命名空间可见性，以便 `/proc/net/dev` 显示宿主机物理网卡、虚拟网卡和 VPN 网卡的字节/数据包计数器（缺少此标志时，bubblewrap 会将进程隔离至仅含回环接口的命名空间）。**Pulse 不打开任何出站套接字，也不执行任何网络请求、统计分析或更新检查。** |
   | `--socket=wayland` | 显示 | 原生 COSMIC Wayland 面板与毛玻璃弹窗渲染（零 X11 回退）。 |
   | `--device=dri` | GPU 设备节点 | 只读 DRM sysfs/GPU 遥测与 Wayland 缓冲区访问（绝不使用 `--device=all`）。 |
   | `--filesystem=xdg-config/cosmic:ro` | COSMIC 配置 | 只读跟踪 COSMIC 桌面的浅色/深色/高对比度主题、强调色与面板布局。 |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Pulse 配置 | 仅限持久化 Pulse 自身的 `cosmic-config` v1 RON 设置。 |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | 会话 D-Bus | 实时 COSMIC 桌面设置与主题集成。 |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | 会话 D-Bus | 实时 COSMIC 设置守护进程子服务。 |
   | `--talk-name=org.freedesktop.Flatpak` | 会话 D-Bus | 用户点击时经由 `flatpak-spawn --host` 启动 COSMIC 系统监视器（`cosmic-monitor`）。 |
   | `--system-talk-name=org.freedesktop.UDisks2` | 系统 D-Bus | 只读 NVMe/ATA SMART 健康状态与驱动器容量回退（60 秒 TTL 缓存）。 |
   | `--system-talk-name=com.system76.PowerDaemon` | 系统 D-Bus | 只读读取 Pop!_OS 当前电源模式、可切换显卡模式与充电阈值。 |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | 系统 D-Bus | 只读标准电源模式查询与 `ActiveProfile` 信号更新。 |
   | `--system-talk-name=net.hadess.PowerProfiles` | 系统 D-Bus | 针对运行旧版 `power-profiles-daemon` 系统的只读回退。 |
   | `--system-talk-name=org.freedesktop.NetworkManager` | 系统 D-Bus | 只读获取当前 Wi-Fi SSID、信号强度与协商速率元数据。 |

6. **不可信输入加固：**
   - 导入的 RON/JSON 主题包强制执行严格的 `64 KiB` 大小上限（`MAX_THEME_BUNDLE_BYTES`）、显式架构版本校验，以及零代码执行的纯安全解析。
   - 损坏或截断的 `cosmic-config` v1 RON 文件会平滑回退到经验证的默认值，不会触发 panic。
   - 依赖供应链在 CI 中通过 `cargo-deny`（`advisories`、`licenses`、`sources`）持续审计。

### 范围外 / 已知平台边界

- 在 Flatpak 内部，宿主机 PID 命名空间隔离会将 `/proc/<pid>` 检查和宿主机挂载点可见性限制在沙盒之内；Pulse 会显示明确的内联提示横幅，引导用户使用 COSMIC 系统监视器或原生 `.deb` 包，而不会请求宽泛的 `--filesystem=host` 或 `--talk-name` 权限逃逸。
- 本地硬件遥测数值（CPU 负载、RAM 统计、温度、网卡字节计数器，以及授予 NetworkManager 读取权限时的 Wi-Fi SSID）仅显示在本地用户的桌面会话中；Pulse 不执行任何网络遥测、统计分析或联网更新检查。

---

## 报告安全漏洞

**请勿通过公开的 GitHub Issues 或拉取请求报告安全漏洞。**

请通过规范仓库的 **GitHub Security Advisories** 私密报告疑似漏洞：

- **私密报告链接：** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

如条件允许，请一并提供以下信息：

- 受影响的版本（例如 `v0.1.0`）及安装方式（Flatpak、`.deb` 或源码构建）。
- 对漏洞及安全影响的清晰描述（例如权限边界绕过、沙盒逃逸、命令注入、解析器崩溃/DoS、依赖安全通告）。
- 最小复现步骤或概念验证输入（例如畸形的 RON/JSON 主题包或 sysfs 测试数据）。

### 响应 SLA

- **确认收到：** 收到报告后的 **72 小时** 内。
- **分类与严重程度评估：** **7 天** 内。
- **修复与协调披露：** 严重/高危问题将优先安排在 **14–30 天** 内发布补丁版本，并在公开安全通告前与报告者充分协调。除非报告者要求匿名，否则将在安全通告与 `CHANGELOG.md` 中予以致谢。

# 为 Pulse（`cosmic-ext-applet-pulse`）做贡献

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <strong>简体中文</strong>
</p>

感谢您有兴趣为 **Pulse** 做出贡献——这是一款专为 COSMIC™ 桌面（仅限 Pop!_OS 26.04+）打造的严格只读硬件遥测与传感器监视器小程序。

---

## 先决条件

- **目标操作系统 / 桌面：** Pop!_OS COSMIC 26.04+（Wayland 原生 `cosmic-panel`；不提供 GNOME、GTK 或 X11 回退）。
- **Rust 工具链：** 稳定版 Rust `>= 1.93`（`edition = "2024"`，`resolver = "3"`），包含 `rustfmt` 和 `clippy`。
- **系统构建库（Debian / Pop!_OS）：**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **推荐的开发工具：**
  - [`just`](https://github.com/casey/just)（`cargo install just --locked`）
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny)（`cargo install cargo-deny --locked`）
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb)（`cargo install cargo-deb --locked`，构建 `.deb` 时可选）
  - `x86_64` 上可选的更快链接方式：安装 `clang` 和 `mold` 后，`justfile` 会在本地自动检测，无需将其硬编码进 `.cargo/config.toml`。

---

## 工作区架构与 Crate 边界

Pulse 强制执行严格的 crate 隔离，使遥测与配置逻辑同 GUI 工具包彻底解耦：

| Crate | 许可证 | 职责与依赖边界 |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | 无界面、严格只读的 Linux 硬件遥测，覆盖 8 个领域（CPU、内存/ZRAM、`hwmon`、NVIDIA RTD3 门控 NVML、Intel/AMD DRM、存储/SMART、网络/Wi-Fi、电源/电池）。**零** `libcosmic`、`iced`、`wgpu`、`sysinfo` 或 `regex` 依赖。可选的 `dbus` 特性仅使用基于 Tokio 的 `zbus 6`。 |
| `crates/pulse-config` | `MPL-2.0` | 带版本的 `cosmic-config` v1（RON）架构、三层 RGBA/WCAG 2.1 主题引擎（13 套精选配色方案 + RON/JSON 主题包）、零系统调用的 `DeviceCapabilities` 模型，以及感知可见性的 `TopBarFitPlan` 空间预算 / 轮询规划器。**仅** 依赖 `cosmic-config`（`macro`）、`serde`、`ron` 和 `pulse-telemetry`。**零** GUI/`libcosmic`/`iced` 依赖。 |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | 精简的 COSMIC 面板小程序二进制（`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`）：`pulse-poller` 系统线程、零抖动顶栏胶囊、440 px 毛玻璃 Bento 概览、7 个深度诊断标签页、内联设置与配色工作室、D-Bus Portal 通知，以及 Fluent 本地化（`i18n/`）。 |

---

## 锁定的架构与策略不变量

违反以下任何一项不变量的拉取请求都将被拒绝：

1. **精确的 `libcosmic` 版本锁定与零 `wgpu` 特性：**
   - `libcosmic` 和 `cosmic-config` 在 `[workspace.dependencies]` 中锁定为 Pop!_OS 26.04 提交 `3479b2fdd44c91d573628afd28888beefbb62ddc`。
   - `libcosmic` 使用 `default-features = false`，仅启用 `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`。**绝不要** 启用 `"wgpu"` 或 `"no-wgpu"`。
2. **单线程 Tokio 与受限 glibc 内存分配区：**
   - `main()` 在调用 `cosmic::applet::run` 之前将 `TOKIO_WORKER_THREADS="1"`（除非用户显式覆盖）和 `M_ARENA_MAX=2` 设为默认值，并在弹窗关闭时调用 `malloc_trim(0)`。不要创建无界的后台线程池。
3. **仅基于 Tokio 的 `zbus 6`：**
   - `zbus` 必须保持 `default-features = false, features = ["tokio"]`。绝不要引入 `async-io` 或 `blocking`。
4. **严格只读遥测与零权限提升：**
   - **绝不要** 为遥测派生子进程（`Command`、shell、`nvidia-smi`、`sensors`、`smartctl`、`lscpu`）。
   - **绝不要** 请求 `sudo`、Polkit，或向 `/sys` / 硬件控制节点写入任何内容（禁止修改风扇曲线、超频或更改电源模式）。
   - **绝不要** 唤醒处于 RTD3 挂起状态的 NVIDIA GPU（当 `power/runtime_status != "active"` 时必须跳过 NVML；保留 ADR 0003 空闲退避与安全的 D3cold 释放语义）。
   - 绝不要在慢速 I2C/NVMe/ACPI `hwmon` 总线上持有持久化文件描述符；保持 `Hot`（`OwnedFd` + `pread`）、`Warm`（按需打开）与 `ColdPush`（D-Bus / TTL 缓存）三层职责清晰。
5. **最小权限桌面入口与 Flatpak 权限：**
   - **绝不要** 向 `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` 添加 `X-HostWaylandDisplay`。
   - 保持 Flatpak 权限最小化（仅 `--device=dri`，绝不使用 `--device=all` 或 `--filesystem=/sys/*`）。
6. **商标合规性（`NOTICE`）：**
   - 保持显示名称为 `Pulse`（绝不使用 `COSMIC Pulse`）、软件包/二进制前缀为 `cosmic-ext-`、简介为 `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"`，以及永久不变的 `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`。

---

## 净室原创性与 SPDX 文件头

- 所有代码、着色器/画布、图标和文档都必须是 **净室原创作品**。**请勿** 复制 System76 仓库、GNOME 扩展（如 Astra Monitor）或第三方小程序中的代码或素材。
- 每个 `.rs` 源文件都 **必须** 以对应的 SPDX 标识符和版权声明开头：
  - 在 `crates/cosmic-ext-applet-pulse/` 中：
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - 在 `crates/pulse-telemetry/` 和 `crates/pulse-config/` 中：
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- 所有新增的第三方 crate 都必须通过 `cargo deny check`，符合 `deny.toml` 中兼容 GPL-3.0-only / MPL-2.0 的许可证白名单。

---

## 本地化贡献（`i18n/` 与 `docs/i18n/`）

### 界面本地化（`i18n/`）

Pulse 通过 `i18n-embed` 和 `rust-embed` 使用 [Project Fluent](https://projectfluent.org/)，内置 11 套 Wave-1 从左到右（LTR）翻译目录，存放在 `i18n/<lang>/cosmic_ext_applet_pulse.ftl`（`en`、`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko`；共 `14,289` 个键；每种语言 `1,299` 个键）。

要新增或改进界面翻译：

1. 将 `i18n/en/cosmic_ext_applet_pulse.ftl` 复制到 `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl`（或编辑 `i18n/` 下已有的目录）。
2. 翻译消息值，同时逐字保留 Fluent 消息键、`{ $variable }` 占位符以及商标/品牌术语（`Pulse`、`COSMIC™`、`Pop!_OS`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`、`System76`）。
3. 保持简短的面板标签、标签页标题和徽章文本精炼，以满足 `PanelStr`（`<= 32` B）、`A11yStr`（`<= 64` B）以及 `440 px` 弹窗宽度预算。
4. 运行 `just check-i18n` 和 `just test`，验证所有 FTL 目录均能正常解析、键/变量 100% 一致且零格式错误。

在 `crates/cosmic-ext-applet-pulse/src/` 中添加新的面向用户的界面字符串时，请务必将对应键添加到 `i18n/en/cosmic_ext_applet_pulse.ftl`（并同步更新全部 11 种语言），且通过 `fl!()` 宏引用，不要硬编码英文文本。

### 文档翻译（`docs/i18n/`）

规范的英文文档位于仓库根目录（`README.md`、`CONTRIBUTING.md`、`SECURITY.md`）和 `docs/`（`PERFORMANCE.md`、`PUBLISHING.md`）。翻译文档镜像位于 `docs/i18n/<locale>/`，覆盖全部 10 种非英语 Wave-1 语言（`de`、`es`、`fr`、`it`、`ja`、`ko`、`pl`、`pt-BR`、`ru`、`zh-Hans`）。

要贡献或更新文档翻译：

1. 以对应的规范英文文档作为权威来源。
2. 逐字保留所有代码块、shell 命令、CLI 参数、实测基准数值、Mermaid 图表以及商标/品牌名称（`Pulse`、`COSMIC™`、`Pop!_OS`、`System76`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`）。
3. 确保从 `docs/i18n/<locale>/` 出发的相对链接有效（例如 `../../../data/screenshots/...`、`../../../NOTICE`、`../../../README.md`，以及同级语言切换器链接 `../<other-locale>/...`）。
4. 提交聚焦单一改动、附带 DCO 签署的 `docs(i18n): ...` 提交。

---

## 验证工作流

发起拉取请求前，请运行完整的验证套件：

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests, and check-i18n
just check-i18n            # Strict 11-locale Fluent catalog audit (--require-all)
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just verify-agents         # Confirm zero drift across generated AI harness adapters
just check-metainfo        # Validate .desktop entry and AppStream metainfo.xml (--pedantic --no-net)
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### 离线打包与暂存安装验证

针对发行版打包者与发布测试，`justfile` 支持离线 Cargo vendoring（生成包含 `vendor/config.toml` 的 `vendor.tar`，不修改 `.cargo/config.toml`）以及通过 `rootdir`、`DESTDIR` 和 `prefix` 进行暂存安装：

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

如果您修改了架构、不变量、配方或 `.agents/` 定义，请仅更新 `AGENTS.md`（保持在 10 KB 以内）和 `.agents/`——切勿手动编辑 `.claude/`、`.codex/`、`.opencode/` 或 `opencode.jsonc`——然后运行 `just sync-agents && just verify-agents`。

---

## 提交规范与开发者原创证书（DCO）

1. **约定式提交（Conventional Commits）：** 在提交标题前添加清晰的类型与可选作用域前缀：
   - `feat(telemetry): ...`、`fix(applet): ...`、`perf(ui): ...`、`i18n(es): ...`、`docs(readme): ...`、`ci: ...`、`chore(packaging): ...`
2. **DCO 签署（必需）：** 每次提交都必须包含 `Signed-off-by:` 尾注，证明您拥有在 Pulse 许可证（`GPL-3.0-only` / `MPL-2.0`）下贡献该工作的合法权利：

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. 保持拉取请求聚焦于单一主题，为解析器/配置/界面状态变更编写单元测试，并记录对空闲线程数、RSS 或 CPU 唤醒次数的任何性能影响。

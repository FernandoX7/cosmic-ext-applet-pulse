# 发布 Pulse（`cosmic-ext-applet-pulse`）

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <strong>简体中文</strong>
</p>

本指南是发布 **Pulse**（`v0.1.0` 及后续版本）的规范上线检查清单，确保在 GitHub、COSMIC Store / `pop-os/cosmic-flatpak` 以及 COSMIC Orbit 各平台始终保持其永久一致的身份标识。

## 规范标识（请勿更改）

| 字段 | 永久值 |
| :--- | :--- |
| **显示名称** | `Pulse`（绝不使用 `COSMIC Pulse`） |
| **简介** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **软件包与二进制名称** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **规范仓库地址** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **许可证** | `GPL-3.0-only`（`crates/cosmic-ext-applet-pulse`）、`MPL-2.0`（`crates/pulse-telemetry`、`crates/pulse-config`） |

> [!IMPORTANT]
> **App ID 永久性：** 即使未来某天 GitHub 仓库被转移到其他用户或组织名下，`APP_ID` 也 **必须保持为** `io.github.fernandox7.CosmicExtAppletPulse`。更改 App ID 将破坏现有用户的 `cosmic-config` 状态（`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`）、Flatpak 升级路径、AppStream 历史记录以及 COSMIC 面板小程序条目。

---

## 发布前验证

在开始步骤 1 之前，请确认 `main` 分支工作树干净，且本地所有自动化门禁检查全部通过：

```bash
just verify-agents
just lint
just test
just check-metainfo
just check-flatpak-sources
! grep -qi "X-HostWaylandDisplay" data/io.github.fernandox7.CosmicExtAppletPulse.desktop
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
just deb
dpkg-deb -c target/debian/cosmic-ext-applet-pulse_*.deb
```

确认已重新生成 `packaging/flatpak/cargo-sources.json`，并与最终发布版的 `Cargo.lock` 保持 100% 同步：

```bash
just flatpak-sources
just check-flatpak-sources
```

可按需验证离线发行版 vendored 构建，并对清单和 AppStream 元数据运行 `flatpak-builder-lint`（关于锁定 `"commit"` 之前预期出现的 Flathub 专项 `manifest` 提示，请参阅步骤 2 的说明）：

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

确认 `CHANGELOG.md` 与 `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` 中的版本号（`0.1.0`）和发布日期（`2026-12-10`）一致。

---

## 步骤 1：标记 `v0.1.0` 并发布 GitHub Release 与 `.deb` 构建产物

1. 确认本地 `main` 分支已包含全部已合并的发布提交，且工作树干净：

   ```bash
   git checkout main
   git status
   ```

2. 为 `v0.1.0` 创建带附注（或经 GPG/SSH 签名）的发布标签，并将 `main` 和标签推送至 `https://github.com/FernandoX7/cosmic-ext-applet-pulse`：

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. 构建发布版 `.deb` 软件包并生成 `SHA256SUMS`：

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. 在 `FernandoX7/cosmic-ext-applet-pulse` 上发布 `v0.1.0` GitHub Release：
   - 标题：`Pulse v0.1.0`
   - 说明：复制 [`CHANGELOG.md`](./CHANGELOG.md) 中的 `0.1.0` 章节，并附上 `.deb` 和 Flatpak 的快速安装命令。
   - 附加 `dist/` 目录下的两个文件：
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   或者通过 GitHub CLI 发布：

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. 记录精确的 `v0.1.0` git 提交哈希，供步骤 2 使用：

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## 步骤 2：向 `pop-os/cosmic-flatpak`（`master`）提交 Flatpak 清单 PR

COSMIC Store 通过 `pop-os/cosmic-flatpak` 仓库分发社区 COSMIC 小程序。

> [!CAUTION]
> **手动 PR 政策（`pop-os/cosmic-flatpak`）：**
> 根据 `pop-os/cosmic-flatpak` 严格的拉取请求政策，**Fernando 必须亲自撰写 PR 描述、勾选 PR 模板检查清单并手动创建附带 DCO 签署（`git commit -s`）的提交**——**请勿**在 PR 描述、评论或提交信息中使用 LLM/AI 生成的文本。`pop-os/cosmic-flatpak` 要求明确声明：
> 1. 遵守 **开发者原创证书（DCO）**（通过 `git commit -s` 添加 `Signed-off-by:` 尾注）。
> 2. 遵守 **System76 COSMIC™ 商标政策**（显示名称 `Pulse`、社区 `cosmic-ext-` 二进制名称、规范的商标归属声明）。
> 3. 完成 `.github/PULL_REQUEST_TEMPLATE.md` 中的每一项复选框（未完成的检查清单将被自动关闭）。
> 4. 在应用自身源码与清单之外，PR 描述及评论中不包含任何 LLM/AI 生成的内容。

1. Fork `https://github.com/pop-os/cosmic-flatpak` 并从 `master` 切出新分支：

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. 将 Pulse 的 Flatpak 清单与离线 Cargo 源复制到 `pop-os/cosmic-flatpak` 要求的 `app/<app-id>/` 目录结构中：

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. 在 `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` 的 `"tag": "v0.1.0"` 旁锁定步骤 1 记录的精确发布提交 SHA，以确保清单来源不可变且可复现：

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   再次核对 `just check-flatpak-sources` 所验证的清单加固不变量：
   - 使用官方 `$schema`（`flatpak-manifest.schema.json`）、`CARGO_NET_OFFLINE: "true"`、`cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` 以及 `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`。
   - 将许可证文件安装至 `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`（`LICENSE-GPL-3.0`、`LICENSE-MPL-2.0`、`NOTICE`）。
   - 最小权限 `finish-args`（仅 `--device=dri`、`--filesystem=xdg-config/cosmic:ro` + Pulse `:create`、`--share=network` 严格限定用于 `/proc/net/dev` 宿主机网卡可见性，零 `--filesystem=/sys/*` 或 `--filesystem=host`，零 `--socket=x11`，零 `org.freedesktop.Notifications`，零未使用的 `org.freedesktop.UPower`）。

4. 在本地针对清单、AppStream 元数据以及（完成本地 `flatpak-builder` 测试构建后的）构建目录或导出的 OSTree 仓库运行 `flatpak-builder-lint`：

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **`flatpak-builder-lint` 预期出现的 Flathub 专项提示：** `appstream` 退出码为 `0`（仅对驼峰命名 App ID 给出 `pedantic: 1`）。由于 `flatpak-builder-lint` 主要是面向 Flathub 的检查工具，`manifest` 要求在 `"tag"` 旁同时锁定 `"commit"`（可消除 `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`），但仍会报告面向 COSMIC Store（`pop-os/cosmic-flatpak`）有意保留的 Flathub 专项条目：`appid-url-not-reachable`（其检查无连字符的 `github.com/fernandox7/cosmicextappletpulse` 而非 `cosmic-ext-applet-pulse`）、`finish-args-only-wayland`（COSMIC 纯 Wayland 平台）以及 `finish-args-flatpak-spawn-access`（`--talk-name=org.freedesktop.Flatpak` 严格仅用于用户点击启动系统监视器）。

5. 附带 DCO 签署（`-s`）提交并推送您的 fork 分支：

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. 向 `pop-os/cosmic-flatpak` 的 **`master`** 分支发起 Pull Request，用自己的语言填写 `.github/PULL_REQUEST_TEMPLATE.md` 中的每一项复选框，并跟踪 CI 构建检查（`x86_64` 与 `aarch64` 上的 `flatpak-builder`）。

---

## 步骤 3：向 COSMIC Orbit 提交目录条目（`orbit.system76.com/contribute/`）

1. 首先确认 `main` 已推送到 GitHub（步骤 1），且原始全彩图标 URL 返回 HTTP `200`：

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. 查阅 [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/) 上的最新贡献说明。

3. Fork `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io`，将 `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` 中的 Pulse 目录条目添加至 `data/submissions/`：

   ```bash
   git clone https://github.com/<your-fork>/cosmic-ext-orbit.github.io.git
   cd cosmic-ext-orbit.github.io
   git checkout -b add-pulse-applet
   cp /path/to/cosmic-ext-applet-pulse/packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json \
      data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git add data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git commit -s -m "Add Pulse hardware telemetry applet"
   git push -u origin add-pulse-applet
   ```

4. 在 `cosmic-ext-orbit/cosmic-ext-orbit.github.io` 上发起 Pull Request，并附上 `v0.1.0` GitHub Release 链接以及步骤 2 中的 `pop-os/cosmic-flatpak` PR 链接。

---

## 步骤 4：加入 `cosmic-ext-orbit` 社区组织

1. 在 Pop!_OS Mattermost 的 `#cosmic-utils` 频道介绍 **Pulse**：
   - 频道地址：[https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - 简要分享 Pulse 的核心特性（原生 `libcosmic` 26.04+ 硬件遥测与传感器监视器、严格只读、RTD3 安全的 NVML、经过实测的关闭空闲预算）、截图、GitHub 仓库链接（`https://github.com/FernandoX7/cosmic-ext-applet-pulse`），以及 `pop-os/cosmic-flatpak` 和 COSMIC Orbit 的 PR 链接。

2. 联系 **Eduardo Flores**（[https://edfloreshz.dev/](https://edfloreshz.dev/)），表达以贡献者/维护者身份加入 `cosmic-ext-orbit` 社区 GitHub 组织的意向。

3. **在 `FernandoX7` 名下维持规范托管：**
   - 继续将 Pulse 规范托管在 `https://github.com/FernandoX7/cosmic-ext-applet-pulse`。
   - 即使未来仓库被转移至 `cosmic-ext-orbit` 或其他 GitHub 组织，`pulse-config`、`.desktop`、`metainfo.xml`、图标以及 Flatpak 清单中的 **`APP_ID` 也必须始终保持为 `io.github.fernandox7.CosmicExtAppletPulse`**，以确保现有用户的 `cosmic-config` 配置、COSMIC 面板小程序及 Flatpak 更新永不中断。

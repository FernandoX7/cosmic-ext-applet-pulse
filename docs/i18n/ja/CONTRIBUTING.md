# Pulse（`cosmic-ext-applet-pulse`）へのコントリビュート

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <strong>日本語</strong> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

COSMIC™ デスクトップ（Pop!_OS 26.04+ 専用）向けの厳格な読み取り専用ハードウェアテレメトリ＆センサーモニターアプレットである **Pulse** へのコントリビュートにご関心をお寄せいただき、ありがとうございます。

---

## 前提条件

- **対象 OS／デスクトップ：** Pop!_OS COSMIC 26.04+（Wayland ネイティブの `cosmic-panel` のみ。GNOME、GTK、X11 へのフォールバックなし）。
- **Rust ツールチェーン：** Stable Rust `>= 1.93`（`edition = "2024"`、`resolver = "3"`）、`rustfmt` および `clippy` を含む。
- **システムビルドライブラリ（Debian／Pop!_OS）：**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **推奨開発ツール：**
  - [`just`](https://github.com/casey/just)（`cargo install just --locked`）
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny)（`cargo install cargo-deny --locked`）
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb)（`cargo install cargo-deb --locked`、`.deb` ビルド用の任意ツール）
  - `x86_64` での任意リンク高速化：`clang` と `mold` をインストールすると、`.cargo/config.toml` にハードコードすることなく `justfile` がローカルで自動検出します。

---

## ワークスペースアーキテクチャとクレート境界

Pulse は厳格なクレート分離を強制しており、テレメトリおよび設定ロジックが GUI ツールキットから完全に切り離された状態を維持します：

| クレート | ライセンス | 責務と依存関係の境界 |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | 8 つのドメイン（CPU、メモリ／ZRAM、`hwmon`、NVIDIA RTD3 保護付き NVML、Intel／AMD DRM、ストレージ／SMART、ネットワーク／Wi-Fi、電源／バッテリー）にわたる、ヘッドレスで厳格な読み取り専用の Linux ハードウェアテレメトリ。`libcosmic`、`iced`、`wgpu`、`sysinfo`、`regex` への依存は **ゼロ**。任意の `dbus` 機能は Tokio 専用の `zbus 6` を使用。 |
| `crates/pulse-config` | `MPL-2.0` | バージョン管理された `cosmic-config` v1（RON）スキーマ、3 層 RGBA／WCAG 2.1 テーマエンジン（厳選 13 パレット + RON／JSON テーマバンドル）、syscall ゼロの `DeviceCapabilities` モデル、可視性を考慮した `TopBarFitPlan` スペースバジェット／更新プランナー。`cosmic-config`（`macro`）、`serde`、`ron`、`pulse-telemetry` に **のみ** 依存。GUI／`libcosmic`／`iced` への依存は **ゼロ**。 |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | 軽量な COSMIC パネルアプレットバイナリ（`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`）：`pulse-poller` OS スレッド、ズレのないトップバーピル、440 px Frosted Glass Bento 概要、7 つの詳細診断タブ、インライン設定＆カラースタジオ、D-Bus Portal 通知、Fluent ローカライズ（`i18n/`）。 |

---

## 固定されたアーキテクチャおよびポリシー不変条件

以下の不変条件のいずれかに違反するプルリクエストは却下されます：

1. **厳密な `libcosmic` ピン留めと `wgpu` 機能ゼロ：**
   - `libcosmic` と `cosmic-config` は `[workspace.dependencies]` で Pop!_OS 26.04 リビジョン `3479b2fdd44c91d573628afd28888beefbb62ddc` にピン留めされています。
   - `libcosmic` は `default-features = false` と `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]` を使用します。`"wgpu"` や `"no-wgpu"` は **決して** 有効化しないでください。
2. **シングルスレッド Tokio と上限付き glibc アリーナ：**
   - `main()` は `cosmic::applet::run` を呼び出す前に `TOKIO_WORKER_THREADS="1"`（ユーザーによる明示的な上書きがない限り）と `M_ARENA_MAX=2` を設定し、ポップオーバーを閉じた際に `malloc_trim(0)` を呼び出します。上限のないバックグラウンドスレッドプールは生成しないでください。
3. **Tokio 専用の `zbus 6`：**
   - `zbus` は必ず `default-features = false, features = ["tokio"]` を維持してください。`async-io` や `blocking` を決して引き込まないでください。
4. **厳格な読み取り専用テレメトリと権限昇格ゼロ：**
   - テレメトリ収集のためにサブプロセス（`Command`、シェル、`nvidia-smi`、`sensors`、`smartctl`、`lscpu`）を **決して** 起動しないでください。
   - `sudo` や Polkit を **決して** 要求せず、`/sys` やハードウェア制御ノードへ書き込みを行わないでください（ファンカーブの書き込み、オーバークロック、電源プロファイルの変更は禁止です）。
   - RTD3 でサスペンド中の NVIDIA GPU を **決して** 起こさないでください（`power/runtime_status != "active"` の場合は NVML をスキップし、ADR 0003 のアイドルバックオフおよび安全な D3cold ドロップセマンティクスを維持してください）。
   - 低速な I2C／NVMe／ACPI `hwmon` バス上で永続 FD を開かないでください。`Hot`（`OwnedFd` + `pread`）、`Warm`（必要時にオープン）、`ColdPush`（D-Bus／TTL キャッシュ）の階層分離を明確に保ってください。
5. **最小権限のデスクトップエントリと Flatpak 権限：**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` に `X-HostWaylandDisplay` を **決して** 追加しないでください。
   - Flatpak 権限は最小限に保ってください（`--device=dri` のみとし、`--device=all` や `--filesystem=/sys/*` は決して追加しないでください）。
6. **商標コンプライアンス（`NOTICE`）：**
   - 表示名は `Pulse`（決して `COSMIC Pulse` にしない）、パッケージ／バイナリの接頭辞は `cosmic-ext-`、概要は `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"`、永続的な `APP_ID = io.github.fernandox7.CosmicExtAppletPulse` を維持してください。

---

## クリーンルームの独自性と SPDX ヘッダー

- すべてのコード、シェーダー／キャンバス、アイコン、ドキュメントは **クリーンルームのオリジナル作品** でなければなりません。System76 リポジトリ、GNOME 拡張機能（Astra Monitor など）、またはサードパーティのアプレットからコードやアセットをコピーしないでください。
- すべての `.rs` ソースファイルは、対応する SPDX 識別子と著作権ヘッダーで始めなければなりません：
  - `crates/cosmic-ext-applet-pulse/` 内：
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - `crates/pulse-telemetry/` および `crates/pulse-config/` 内：
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- 新規に追加するすべてのサードパーティクレートは、`deny.toml` の GPL-3.0-only／MPL-2.0 互換ライセンス許可リストに対する `cargo deny check` に合格する必要があります。

---

## ローカライズへのコントリビュート（`i18n/` と `docs/i18n/`）

### UI ローカライズ（`i18n/`）

Pulse は `i18n-embed` および `rust-embed` を介して [Project Fluent](https://projectfluent.org/) を使用しており、11 言語の Wave-1 LTR 翻訳カタログを `i18n/<lang>/cosmic_ext_applet_pulse.ftl`（`en`、`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko`；合計 `14,289` キー；各言語 `1,299` キー）に格納しています。

UI 翻訳を追加または改善するには：

1. `i18n/en/cosmic_ext_applet_pulse.ftl` を `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` にコピーします（または `i18n/` 配下の既存カタログを編集します）。
2. Fluent のメッセージキー、`{ $variable }` プレースホルダー、および商標／ブランド表記（`Pulse`、`COSMIC™`、`Pop!_OS`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`、`System76`）をそのまま保持しつつ、メッセージ本文を翻訳します。
3. 短いパネルラベル、タブ名、バッジラベリングは簡潔に保ち、`PanelStr`（`<= 32` B）、`A11yStr`（`<= 64` B）、および `440 px` ポップオーバーの幅バジェットを満たすようにしてください。
4. `just check-i18n` と `just test` を実行し、すべての FTL カタログが 100% のキー／変数一致かつフォーマットエラーゼロで問題なく解析されることを確認します。

`crates/cosmic-ext-applet-pulse/src/` にユーザー向けの新しい UI 文字列を追加する場合は、必ず `i18n/en/cosmic_ext_applet_pulse.ftl` にキーを追加し（全 11 言語を同期した状態を維持）、英語リテラルをハードコードするのではなく `fl!()` マクロ経由で参照してください。

### ドキュメントの翻訳（`docs/i18n/`）

正規の英語ドキュメントはリポジトリルート（`README.md`、`CONTRIBUTING.md`、`SECURITY.md`）および `docs/`（`PERFORMANCE.md`、`PUBLISHING.md`）に配置されています。翻訳ドキュメントのミラーは、英語以外の Wave-1 全 10 言語（`de`、`es`、`fr`、`it`、`ja`、`ko`、`pl`、`pt-BR`、`ru`、`zh-Hans`）について `docs/i18n/<locale>/` 配下に配置されています。

ドキュメント翻訳にコントリビュートまたは更新するには：

1. 対応する正規の英語ファイルを信頼できる唯一の参照元（Source of Truth）として使用します。
2. すべてのコードブロック、シェルコマンド、CLI フラグ、実測ベンチマーク数値、Mermaid 図、および商標／ブランド名（`Pulse`、`COSMIC™`、`Pop!_OS`、`System76`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`）はそのまま保持します。
3. `docs/i18n/<locale>/` からの相対リンクが有効であることを維持します（例：`../../../data/screenshots/...`、`../../../NOTICE`、`../../../README.md`、および兄弟の `../<other-locale>/...` 言語スイッチャーリンク）。
4. 目的を絞った DCO 署名付きの `docs(i18n): ...` コミットを提出してください。

---

## 検証ワークフロー

プルリクエストを開く前に、完全な検証スイートを実行してください：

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

### オフラインパッケージングとステージングインストールの検証

ディストリビューションのパッケージ作成者およびリリーステスト向けに、`justfile` はオフラインの Cargo ベンダリング（`.cargo/config.toml` を変更せずに `vendor/config.toml` を含む `vendor.tar` を作成）および `rootdir`、`DESTDIR`、`prefix` を用いたステージングインストールをサポートしています：

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

アーキテクチャ、不変条件、レシピ、または `.agents/` 定義を変更する場合は、`AGENTS.md`（10 KB 未満に維持）と `.agents/` のみを更新し（`.claude/`、`.codex/`、`.opencode/`、`opencode.jsonc` は決して手動編集しないでください）、その後 `just sync-agents && just verify-agents` を実行してください。

---

## コミット規約と Developer Certificate of Origin（DCO）

1. **Conventional Commits：** コミットタイトルには明確なタイプと任意のスコープを先頭に付けてください：
   - `feat(telemetry): ...`、`fix(applet): ...`、`perf(ui): ...`、`i18n(es): ...`、`docs(readme): ...`、`ci: ...`、`chore(packaging): ...`
2. **DCO サインオフ（必須）：** すべてのコミットには、Pulse のライセンス（`GPL-3.0-only`／`MPL-2.0`）の下で成果物をコントリビュートする法的権利があることを証明する `Signed-off-by:` トレーラーを含める必要があります：

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. プルリクエストは単一の関心事に絞り、パーサー／設定／UI の状態変更に対するユニットテストを含め、アイドルスレッド数、RSS、または CPU ウェイクアップへのパフォーマンス影響がある場合はドキュメント化してください。

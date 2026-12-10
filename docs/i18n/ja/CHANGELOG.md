# 変更履歴

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> |
  <a href="../de/CHANGELOG.md">Deutsch</a> |
  <a href="../es/CHANGELOG.md">Español</a> |
  <a href="../fr/CHANGELOG.md">Français</a> |
  <a href="../it/CHANGELOG.md">Italiano</a> |
  <strong>日本語</strong> |
  <a href="../ko/CHANGELOG.md">한국어</a> |
  <a href="../pl/CHANGELOG.md">Polski</a> |
  <a href="../pt-BR/CHANGELOG.md">Português (Brasil)</a> |
  <a href="../ru/CHANGELOG.md">Русский</a> |
  <a href="../zh-Hans/CHANGELOG.md">简体中文</a>
</p>

**Pulse**（`cosmic-ext-applet-pulse`）に関する主な変更はすべてこのファイルに記録されます。

このファイルの形式は [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) に基づいており、本プロジェクトは [セマンティック バージョニング](https://semver.org/spec/v2.0.0.html) に準拠しています。

## [0.1.1] - 2026-12-10

### 修正
- **Flatpak 内部バインドマウントのフィルタリング（`crates/pulse-telemetry`）：** Flatpak 内で実行する際、アプリごとの `/var/{cache,config,data,tmp}` およびホームディレクトリ配下の設定・テーマ用バインドマウント（`/.config`、`/.var/app`、`/.local/share/{flatpak,fonts,icons,themes}`、`/.fonts`、`/.icons`、`/.themes`）を `is_flatpak_internal_mount()` で除外するように修正しました。これにより `/var/tmp` などのコンテナパスが `storage.mounts`、概要のストレージカード、ストレージタブ、トップバー表示、ディスク通知へ漏れるのを防ぎつつ、ネイティブ環境のホストマウントや Flatseal で許可されたマウントはそのまま維持されます。

## [0.1.0] - 2026-12-10

**Pulse** の最初の公開リリースです。Pulse は Pop!_OS COSMIC™ 26.04+ デスクトップ向けにネイティブで構築された、厳格な読み取り専用のハードウェアテレメトリ＆センサーモニターアプレットです。

### 追加

#### テレメトリエンジン（`crates/pulse-telemetry`、`MPL-2.0`）
- **バスを考慮した 3 層テレメトリアーキテクチャ（`TelemetryEngine` + `PollMask`）：**
  - **Hot 層：** `/proc/stat`、`/proc/loadavg`、`/proc/meminfo`、`/proc/swaps`、`/proc/diskstats`、`/proc/net/dev`、`coretemp` パッケージセンサー、`/sys/class/power_supply/*` に対して、永続的な `OwnedFd` と `pread64` によるサブミリ秒の読み取りを行います。
  - **Warm 層：** 低速または着脱可能な `hwmon` バス（`spd5118` DDR5 DIMM、`nvme`、`acpi_fan`、`iwlwifi`、`acpitz`、USB-C `ucsi`）、コア別 `cpufreq`、`/proc/mounts` + `statvfs`、`/proc/<pid>` からの CPU／RAM 上位 5 プロセス、分離された `GPU_NVML_PCIE` バイトカウンタを、必要時にのみ開いてスキャンします。
  - **Cold／Push 層：** Tokio 専用の `zbus 6` による読み取り専用 D-Bus 連携で、`UDisks2` の NVMe／ATA SMART 健全性（手動更新付きの 60 秒 `TtlCache`）、`com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` / `net.hadess.PowerProfiles` の電源プロファイルとグラフィックスモード、`org.freedesktop.NetworkManager` の Wi-Fi SSID／電波強度メタデータを取得します。
- **RTD3 セーフな NVIDIA NVML とマルチ GPU DRM 対応：**
  - `Nvml::init()` の前およびすべての照会の前に PCI `power/runtime_status` を厳格にチェックし、D3cold でサスペンド中の外部 GPU を Pulse が起こすことは決してありません。
  - GPU 使用率 0% のサンプルが 3 回連続すると 15 秒のアイドルバックオフに移行する ADR 0003、復帰直後の消費電力スパイクのフィルタリング、すべての NVIDIA GPU がサスペンド中の場合の安全な D3cold `mem::forget` ドロップセマンティクスを実装しています。
  - Intel および AMD の DRM sysfs GPU テレメトリ（周波数、VRAM／GTT、使用率、組み込み `hwmon`）に加え、オプトインで同一 UID の `/proc/<pid>/fdinfo` によるエンジン使用率を取得できます。
- **上限付きのローリング履歴：** 固定容量の `60s` および `300s` の `RingBuffer` 履歴により、ヒープが無制限に増加することはありません。

#### 設定＆テーマエンジン（`crates/pulse-config`、`MPL-2.0`）
- **バージョン管理された `cosmic-config` v1（RON）スキーマ：** 前方互換の `#[serde(default)]` スキーマで、破損した／不完全なファイルでも安全にフォールバックします。ピルごとの `enabled` トグル、NIC 表示フィルター（`hidden_nics`、`show_virtual_nics`、`show_vpn_nics`）、センサーの別名／非表示、単位、更新間隔、設定可能な `system_monitor_command` を備えています。
- **3 層 RGBA と WCAG 2.1 テーマエンジン：**
  - 厳選された 13 種類のカラーパレット（`System Native`（システム標準）、`Teal & Amber`（ティール＆アンバー）、`Catppuccin Mocha`、`Catppuccin Latte`、`Nord Frost`、`Tokyo Night`、`Dracula`、`Gruvbox`、`Rosé Pine`、`Solarized`、`Thermal Heatmap`（サーマルヒートマップ）、`Monochrome`（モノクローム）、`Cyberpunk Neon`（サイバーパンクネオン））。
  - WCAG 2.1 コントラストの自動保護（`AA` / `AAA` 自動調整）と、RON／コンパクト JSON 形式の共有可能なテーマバンドルの決定的なエクスポート＆インポート（上限 64 KiB）。
- **組み合わせ自在なトップバー、スペースバジェットエンジン、最小限の更新プランナー：** 人間工学に基づくワンクリックのレイアウトプリセット 5 種類（`Minimalist`（ミニマル）、`Performance Pro`（パフォーマンス Pro）、`Thermal Watcher`（温度監視）、`Power Bar`（フル表示バー）、`Micro Rings Only`（マイクロリングのみ）。いずれも `<= 500 px` に収まります）、固定幅の `estimate_slot_width_px` によるズレのないスロットサイズ計算、決定的な `TopBarFitPlan`（優先度に基づく非表示化、区切りの整理、クリック可能なアイコンへの確実なフォールバックを備えた `fit_top_bar_to_budget` / `fit_top_bar_to_budget_with_cross`）、そして収容状況を考慮した `required_poll_mask_for_fit` による制御を備えています。これにより、閉じたパネルや幅不足で非表示になったピルが低速バスや NVIDIA NVML を起こすことはありません。

#### COSMIC アプレット UI とランタイム（`crates/cosmic-ext-applet-pulse`、`GPL-3.0-only`）
- **ズレのない COSMIC パネルバー：** `suggested_size(bool)` / `suggested_padding(bool)` による水平・垂直パネル対応、`PanelRenderKey` によるダーティゲーティング、キャッシュされた `tiny-skia` のスパークライン／円形リング／バー／コア別ミニバー、ホバー時のツールチップ。
- **440 px Frosted Glass Bento 概要：** ネイティブ COSMIC Frosted Glass ポップアップのぼかし（`app_popup` / `destroy_popup`）に、5 枚のインタラクティブなサマリーカード（CPU、D3 バッジ付きマルチ GPU、半円 RPM ゲージ付きファンと温度、使用中／キャッシュ／空きのメモリドーナツ + ZRAM／Swap、全幅のストレージ I/O + SMART）を配置しています。
- **7 つの詳細診断タブ：** スクロール可能な専用タブとして、**CPU**（`60s`／`5m` スパークライン、コア別マトリクス、cpufreq、上位 5 プロセス）、**GPU**（マルチ GPU セレクター、クロック、PCIe TX/RX、電力／D3 状態、オプトインの DRM `fdinfo`）、**センサー**（トップバーへのピン留めが可能なファンゲージ + グループ化された完全な `hwmon` チップツリー）、**ディスク**（デバイス別の読込／書込スパークライン、SMART 診断、手動更新、マウント）、**メモリ**（ドーナツ、ZRAM 圧縮比、Zswap、Swap デバイス、RAM 上位 5 プロセス）、**通信**（物理／仮想／VPN フィルター、NIC 別の 2 系列スパークライン、Wi-Fi メタデータ）、**電源**（AC／バッテリーの電力、残り時間、健全性／充放電回数、充電しきい値、電源プロファイルとグラフィックスモード）を備えています。
- **インライン設定＆カスタマイズスタジオ：** 5 つの統合サブタブ（`トップバー`、`カラー`、`センサー`、`アラート`、`一般`）に、操作の影響を受けないトップバーのライブプレビュー、ポップオーバーネイティブの 3 層 RGBA／HSVA／Hex／WCAG カラースタジオ、しきい値ルールエディター、RON 設定の完全なエクスポート／インポートを搭載しています。
- **追加権限不要のデスクトップアラート：** 深刻度のエスカレーションとクールダウンのヒステリシスを備えたしきい値アラート評価器が、XDG Desktop Portal（`org.freedesktop.portal.Notification`）経由で通知し、`org.freedesktop.Notifications` へ穏やかにフォールバックします。
- **Flatpak サンドボックス認識と安全なシステムモニター起動：** `OnceLock` でキャッシュされたサンドボックス検出と状況に応じたインライン通知バナー、XDG アクティベーショントークンを用いたワンクリックの `cosmic-monitor` / `flatpak-spawn --host` 起動、ゾンビを生まない `pidfd_open` + `AsyncFd` による回収を実装しています。
- **ランタイム効率：** `TOKIO_WORKER_THREADS=1`、glibc `M_ARENA_MAX=2`、ポップオーバーを閉じた際の `malloc_trim(0)` によるヒープ縮小、閉じた際の一時キャッシュ消去、`wgpu` ランタイム初期化ゼロ。
- **ローカライズ（`i18n/`）：** Project Fluent（`i18n-embed` / `rust-embed`）によるローカライズで、完全な Wave-1 LTR カタログを 11 言語分収録しています（合計 `14,289` キー。`en`、`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko` の各言語に `1,299` キー）。

#### アートワーク、パッケージング、ドキュメント
- クリーンルームで制作した 128×128 のフルカラー COSMIC スタイルのアプリケーションアイコン（`io.github.fernandox7.CosmicExtAppletPulse.svg`）と、モノクロのシンボリックパネルアイコン（`io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`）。
- 11 言語対応の AppStream `metainfo.xml`（`<summary>`、`<description>`、スクリーンショットの `<caption>`、`<requires>`/`<recommends>` のディスプレイ長、`<supports>` の操作方法、プロジェクト URL、`0.1.0` のリリースノート）、刷新した Pop!_OS COSMIC 26.04 のダーク／ライト／診断／スタジオのスクリーンショット 6 枚、最小権限で縮小可能な `.desktop` エントリ（`X-OverflowMinSize=1`、`X-HostWaylandDisplay` なし）、ネイティブ Debian `.deb` パッケージング（`cargo-deb`）、堅牢化した `pop-os/cosmic-flatpak` JSON マニフェスト + オフライン用 `cargo-sources.json`、COSMIC Orbit カタログ JSON。
- 包括的なドキュメント：`README.md`、`docs/PERFORMANCE.md`、`docs/PUBLISHING.md`、`CONTRIBUTING.md`、`SECURITY.md`、およびアップグレードした GitHub Actions CI（`ubuntu-26.04`）。

### 堅牢化（v0.1.0 リリース前監査）
- **デバイス横断の `DeviceCapabilities` エンジンと適応型ハードウェア対応：**
  - **テレメトリ（`pulse-telemetry`）：** Linux の `Zswap`/`Zswapped` メモリ解析を追加。DRM の統合／外部／`Software Display`（ソフトウェア表示：`simpledrm`、`virtio_gpu`、`vmwgfx` など）の分類、DRM のホットスポット／メモリ温度、電力上限、メモリクロック、ファン PWM。ファンの `target_rpm`／異常フィールド。ARM64／プラットフォーム／`thermal_zone` による CPU 温度のフォールバック。デュアルバッテリーの集計と公称 `voltage_min_design` による Wh 計算。`system76-power` と並行した `UPower.PowerProfiles` D-Bus シグナルの監視。NVML の一時的な電力ヘッドルーム `115%` と `lib_missing` ラッチ。LUKS／LVM／RAID 向けの `dm_name`／基盤ディスクの解決と、リモート／Flatpak マウントのフィルタリング。ネゴシエートされた Wi-Fi ビットレートの優先使用。
  - **設定とバジェット（`pulse-config`）：** `SystemSnapshot` から直接導出する syscall ゼロの `DeviceCapabilities`、`fit_top_bar_to_budget_with_visibility`（存在しないハードウェアのピルは `0 px` となり、表示中のピルを押し出すことはありません）、ケイパビリティと一時的な非表示を考慮した `required_poll_plan_for_fit_with_context`、デフォルトの `ClickBehavior::JumpToTab(TabId::Overview)` を追加。
  - **適応型 UI とアラート（`cosmic-ext-applet-pulse`）：** `Fans` タブを **`センサー`** に改名し、ヘッダーのタブ幅を再調整。**`省電力`**（`Power Saver`）プロファイルバッジを追加。**`ソフトウェア表示`**、**`Zswap`**、`>64` コアの CPU バーのバケット化、5 桁のファン RPM 用コンパクトゲージ、ファンレスのデスクトップ、センサーのない VM へのフォールバックを、概要の Bento カード、7 つの診断タブすべて、設定（`未検出` ハードウェアバッジ）で適切に処理。`AlertEvaluator` にヒステリシスのデッドバンドと静的なシステムマウントのフィルタリング（`/recovery`、`/boot`、`/efi`）を追加。
- **Flatpak マニフェストの堅牢化、オフラインのディストリビューション向けパッケージング、CI のアップグレード：**
  - `packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json` を、公式 JSON `$schema`、`cargo --offline fetch/build --locked`、`/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` へのライセンスのインストール（`LICENSE-GPL-3.0`、`LICENSE-MPL-2.0`、`NOTICE`）によって堅牢化。
  - `scripts/check-flatpak-sources.py`（`just check-flatpak-sources`）を追加し、`Cargo.lock` ↔ `cargo-sources.json` の 100% 一致（git サブクレートのルーティングを含む）、Flatpak マニフェストの最小権限／ロックに関する不変条件、COSMIC Orbit 提出スキーマを検証。
  - `justfile` を COSMIC Orbit とディストリビューション向けパッケージングのワークフローに合わせて調整（`default = build-release`、`rootdir`/`DESTDIR`/`prefix`、`just vendor`、`just build-vendored`）し、ワークスペースの `rust-version = "1.93"` とクレートのメタデータを設定。さらに GitHub Actions CI（`ubuntu-26.04`）に、11 言語の `check-i18n`、`check-flatpak-sources`、`RUSTDOCFLAGS="-D warnings" cargo doc`、ヘッドレスクレートの境界チェック、ステージングした `just install` の検証を追加。
- **P0 パネルのスペースバジェット安全性とポップアップのリサイズ保護：** `X-OverflowMinSize=1` を追加し、ポップオーバーを開いている間に親サーフェスが追い出されるのではなく、`cosmic-panel` が Pulse を縮小可能と分類してライブの `SuggestedBounds` を提供するようにしました。`pulse_config::budget`（`TopBarFitPlan`、水平／垂直の主軸に沿ったフィッティング、孤立した区切りの整理、コンパクトなアイコンへの確実なフォールバック）、安全な左右領域の上限（パネル `540/500 px`、ドック `720/640 px`）、ポップアップ表示中の単調な幅上限（`popup_safe_budget_px`）、人間工学に基づくプリセットの調整（`PowerBar` `892 -> 498 px`）、収容状況を考慮した `PollMask` の刈り込み（末尾の GPU ピルが幅不足で非表示になった際に NVML `0 kB`／`8` スレッドを確認済み）を実装しました。
- **スペースバジェット設定スタジオと UI の作り込み：** `views/settings/top_bar` を 7 つの専用サブモジュールに分割してライブの `SettingsContext::panel_fit()` に接続し、リアルタイムのスペースバジェット進捗バー、`収容可` / `幅不足により N 件非表示` / `アイコン表示に縮小` のステータスピル、パネルの向きを考慮したプリセット幅インジケーター、優先度のガイダンス、アンバー色の `非表示 — 幅不足` バッジを追加しました。ヘッダーの `一時停止`／`設定`／`閉じる` のツールチップ配置（`Position::Left`、間隔 `6 px`、遅延 `300 ms`）を修正し、ツールチップが 8 タブのバーと重ならないようにしました。`colors.rs` のポップオーバー外枠を WCAG 2.1 コントラスト保護付きで `popup_theme_ctx` に対して解決し、`10000 RPM` に対応する等幅 `60 px` のアラート表示を揃え、等分割で中央揃えのセグメントコントロールを導入し、ハイコントラスト時のサーフェス／枠線の明瞭さを強化しました。
- **共通 COSMIC UI プリミティブキットとアーキテクチャの整理：** 非ジェネリックで具象的な Frosted Glass プリミティブ（`src/widgets/primitives.rs`）を切り出し、`src/applet/` を専用のドメインリデューサー（`navigation`、`popup`、`settings`、`telemetry`）に分割しました。さらに `src/model/`、`src/widgets/charts/`、5 枚の概要カードすべて、7 つの診断タブすべてをモジュール化されたパッケージ（ファイルあたり本番コード `< 900` 行）に分割し、重複したスタイルクロージャと `core::slice::sort` による肥大化を解消しました（1 言語時のリリース基準値 `21,491,552` B / `20.50 MiB`、正味の差分 `+36.9 KiB` / `+0.18%`、`.bss` `11,476` B）。
- **アクティブタブの選択的キャッシュ無効化とアロケーションゼロのホットパス：** 量子化したアクティブタブの選択的無効化（`TabChartCaches::invalidate_for_active_tab`）を追加し、`build_panel_frame` におけるティックごとの Fluent `RwLock`／String の生成を `OnceLock` でキャッシュした文字列によって解消し、`TabUiState::record_snapshot` におけるティックごとのディスク／NIC キーの複製を排除し、`Canvas` プログラムを `ChartProgram` に統合し、コア別バーの描画をバッチ化し、`TelemetryEngine` のモード調整と、閉じた後のコア別 `coretemp` FD の解放を次の巡回を待たずに即座に行うようにしました。
- **Pop!_OS 26.04 でのライブ検証（`docs/PERFORMANCE.md`）：** P0 のオーバーフロー／向き変更の耐久テストに 100% 合格（`Top→Left→Bottom→Right→Top`、大フォントで 8 モジュール `1,511/540 px · 6 hidden`、パネルエラー `0`）、開閉 20/20 サイクルでリークゼロ（`9↔10` スレッド、SHM `464↔10,976 kB`、FD `83↔114`、閉じるごとに `~12.2 MiB` を解放）、120 秒間の閉じた状態のアイドル CPU を GPU なしで **`0.083%`**（`-23.1%`、RSS `29.16 MiB` / PSS `24.91 MiB`、`8` スレッド）、Active-D0 の RTX 5090 で **`0.108%`**（`-13.4%`、RSS `49.24 MiB`、`9` スレッド）に削減し、ポップオーバー表示時の CPU を概要（`2.53%`、`-11.8%`）、GPU（`1.08%`、`-31.6%`）、ディスク（`0.67%`、`-46.4%`）、電源（`0.58%`、`-30.1%`）、メモリ（`1.67%`、`-13.0%`）で削減しました。

### 国際化（Wave-1：11 言語）
- **新たに 10 言語の完全な LTR 翻訳（Fluent キー合計 `14,289`）：** 正規の英語（`en`）に加えて、ドイツ語（`de`）、スペイン語（`es`）、フランス語（`fr`）、ブラジルポルトガル語（`pt-BR`）、ロシア語（`ru`）、簡体字中国語（`zh-Hans`）、ポーランド語（`pl`）、イタリア語（`it`）、日本語（`ja`）、韓国語（`ko`）の完全な `1,299` キーの Fluent カタログを追加しました。商標に配慮したネイティブな用語（`Pulse`、`COSMIC™`、`Pop!_OS`、`Flatpak`、`UDisks2`、`NVIDIA`、`AMD`、`Intel`、`NVML`、`System76`）を用い、ロシア語とポーランド語には CLDR のスラブ語系 4 形式の複数形（`one`/`few`/`many`/`other`）を完全に実装しています。
- **自動 FTL バリデーター（`scripts/check-i18n.py`）：** 依存関係ゼロの Python 製 i18n 監査ツールを追加し、`just check-i18n`（`--require-all`）と `just test` に組み込みました。SPDX ヘッダー、11 の Wave-1 言語すべてにおけるキー／変数の 100% 一致、スラブ語系 CLDR 複数形ブロック、`PanelStr`（`<= 32` B）と `A11yStr`（`<= 64` B）の UTF-8 バイト上限、440 px のヘッダー／設定／ツールチップの幅バジェットを検証します。
- **多言語 Rust フォーマットとネゴシエーションのテスト（`src/localize.rs`）：** 正確に 11 言語が埋め込まれていること、`14,289` キーすべてと 24 個の複数形キーを 10 通りの数値でエラーなく Fluent レンダリングできること、スラブ語系の 3 語幹複数形のチェック、地域ロケールのネゴシエーション 12 組（`de-DE`、`es-ES`、`es-MX`、`fr-FR`、`pt-BR`、`ru-RU`、`zh-CN`/`zh-SG` → `zh-Hans`、`pl-PL`、`it-IT`、`ja-JP`、`ko-KR`、および `en-US`/`xx-YY` の英語フォールバック）すべての能動的な検証を強制しています。
- **ローカライズされたデスクトップエントリと AppStream メタ情報：** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` にローカライズされた `Comment[]` と `Keywords[]` を、`data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` にローカライズされた `<summary>`、`<description>`、スクリーンショットの `<caption>` を、11 言語すべてについて追加しました（`just check-metainfo` で検証済み。`Name=Pulse` を維持し、`X-HostWaylandDisplay` はなし）。
- **Pop!_OS 上での 440 px 多言語表示のライブ修正（`cf39170`、`176def4`）：** Pop!_OS 26.04 の `cosmic-panel` 上でドイツ語、ロシア語、簡体字中国語、日本語をライブで監査し（12/12 ビューでピクセル単位の崩れなし、ポップアップのログエラー `0`）、コンパクトな概要カードのタイトル、メモリの凡例ラベル（`de`、`ru`、`ja`、`pl`）、フッターのボタン、プリセットのタイトルを各言語で引き締め、440 px に 1 行できれいに収まるようにしました。
- **11 言語版リリースのフットプリント検証（`docs/PERFORMANCE.md`）：** 最終的なストリップ済み fat-LTO リリースバイナリは `22,417,632` B（`21.38 MiB`、1 言語の基準値比 `+904.38 KiB` / `+4.31%`）、ネイティブ `.deb` は `6,537,296` B（`6.23 MiB`、`+163.37 KiB` / `+2.63%`）で、`Cargo.lock` の依存関係の変更はゼロ。`de_DE.UTF-8` でのコールドスタート後、閉じた状態の Active-D0 アイドルをライブでスポットチェックしました（VmRSS `51.07 MiB` / PSS `46.68 MiB` / `RssAnon` `+844 kB` / SHM 差分 `0 kB` / `9` スレッド / `74` FD）。

[0.1.1]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases/tag/v0.1.0

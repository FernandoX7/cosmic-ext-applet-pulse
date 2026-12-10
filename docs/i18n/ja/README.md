<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Pulse アイコン" />

# Pulse

**COSMIC™ デスクトップ向けのハードウェアテレメトリ＆センサーモニター**

*ズレのないトップバーピル · 440 px Frosted Glass Bento ダッシュボード · 7 つの診断タブ · RTD3 セーフな NVML · 厳格な読み取り専用*

[![バージョン](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![ライセンス: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![対象: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 言語 · 14,289 キー](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#対応言語)
[![wgpu ゼロ · 厳格な読み取り専用](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#厳格な読み取り専用と最小権限の保証)
[![アイドル 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | **日本語** | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[ショーケース](#ビジュアルショーケース) · [Pulse の特長](#pulse-が選ばれる理由) · [アーキテクチャ](#アーキテクチャ) · [パフォーマンス](#検証済みのライブパフォーマンスバジェット) · [インストール](#インストールとクイックスタート) · [コントリビュート](#コントリビュートと開発)

</div>

---

**Pulse**（`cosmic-ext-applet-pulse`、アプリ ID `io.github.fernandox7.CosmicExtAppletPulse`）は、**Pop!_OS COSMIC™ 26.04+** 向けに `libcosmic` と `cosmic-config` を用いて Rust でネイティブに構築された、クリーンルーム開発・厳格な読み取り専用のハードウェアテレメトリ＆センサーモニターパネルアプレットです。

**ズレのない組み合わせ自在なトップバー**、**440 px Frosted Glass Bento 概要**、**7 つの詳細診断タブ**、**インライン設定＆カラースタジオ**、および **バスを考慮した 3 層 Linux テレメトリエンジン** を統合しています。`wgpu` を初期化したり、テレメトリ用サブプロセスを起動したり、D3cold でサスペンド中の外部 GPU を起こしたりすることなく、閉止時は極めて静かに動作する（アイドル CPU `0.083%`、RSS `29.16 MiB`、`8` スレッド）ようゼロから設計されています。

---

## ビジュアルショーケース

<table>
  <tr>
    <th width="50%">ダークテーマ — Frosted Glass Bento 概要</th>
    <th width="50%">ライトテーマ — ネイティブ COSMIC™ 適応</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="COSMIC ダークテーマにおける Pulse の Frosted Glass Bento 概要" />
      <br />
      <sub>ズレのないライブトップバーピル、24 コアのコア別 CPU グリッド、マルチ GPU カード、デュアルファン RPM ゲージ、DDR5／NVMe 温度、ZRAM 圧縮比付きセグメント型 RAM ドーナツ、および SMART ストレージ概要。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="COSMIC ライトテーマにおける Pulse の Frosted Glass Bento 概要" />
      <br />
      <sub>ネイティブの <code>app_popup</code> サーフェスを通じて、COSMIC のライト、ダーク、ハイコントラスト、アクセントカラー、および Frosted Glass コンポジターぼかし設定をリアルタイムに追従します。</sub>
    </td>
  </tr>
  <tr>
    <th>マルチ GPU 診断と RTD3 D3cold 保護</th>
    <th>センサー＆ファンの詳細診断</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Pulse のマルチ GPU 診断タブ" />
      <br />
      <sub>VRAM 内訳、消費電力／電力制限、クロック、分離された PCIe TX/RX、および起こさない PCI D3cold スリープ保護を備えた NVIDIA NVML + Intel／AMD DRM の即座の切り替え。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Pulse のセンサーとファン診断タブ" />
      <br />
      <sub>ワンクリックのトップバーへのピン留め操作を備えた半円ファン RPM ゲージと、ファン、CPU コア、DDR5 DIMM、NVMe ドライブ、Wi-Fi を網羅するグループ化された完全な Linux <code>hwmon</code> ツリー。</sub>
    </td>
  </tr>
  <tr>
    <th>トップバースペースバジェットスタジオ</th>
    <th>3 層 RGBA／HSVA &amp; WCAG 2.1 カラースタジオ</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Pulse のトップバースペースバジェットスタジオ" />
      <br />
      <sub>操作の影響を受けないライブトップバープレビュー、リアルタイムのピクセルバジェットメーター（<code>483 / 540 px · 収容可</code>）、向きを考慮した 5 種類のワンクリックプリセット、自動オーバーフロー非表示化を備えた優先度モジュール構成機能。</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Pulse の 3 層 RGBA および WCAG 2.1 カラースタジオ" />
      <br />
      <sub>ポップオーバーネイティブの HSVA／RGBA スライダー、<code>#RRGGBB</code>／<code>#RRGGBBAA</code> HEX エディター、ライブ WCAG 2.1 コントラストバッジ（<code>AAA 7.1:1</code>）、おすすめスウォッチ、および共有可能な RON／JSON テーマバンドル。</sub>
    </td>
  </tr>
</table>

---

## Pulse が選ばれる理由

### ズレのない組み合わせ自在なトップバーとスペースバジェット
- **ネイティブな水平＆垂直パネル対応：** `suggested_size(bool)` と `suggested_padding(bool)` を通じて、上・下・左・右すべての COSMIC パネルおよびドック上でアイコンサイズと余白を動的に調整します。
- **決定的な固定幅スロット：** `estimate_slot_width_px` が安定した水平スロットを確保するためライブ計測値で隣接アプレットが揺れることはなく、`PanelRenderKey` によるダーティゲーティングにより表示テキストやスパークラインに変化がないときは Wayland 再描画をスキップします。
- **縮小可能なオーバーフロー保護：** `X-OverflowMinSize=1` を宣言して優先順位付きの `TopBarFitPlan`（`fit_top_bar_to_budget_with_visibility`）を計算し、パネル幅が狭くなると末尾のピルから穏やかに非表示にします。同時にそのコレクターも刈り込むため、幅不足で非表示になった GPU ピルがマップする NVML は **`0 kB`** です。

### 440 px Frosted Glass Bento 概要とデバイス横断の適応
- **本物の COSMIC Frosted Glass：** 専用の `Action::Surface(app_popup / destroy_popup)` のみを通じて開くことで正真正銘の Wayland コンポジターぼかしと `radius_m` の角丸クリッピングを実現し、幅を一貫して `440 px` に広げることで 2 列の Bento グリッドやカラースタジオが見切れないようにしています。
- **実機ハードウェアへの適応（`DeviceCapabilities`）：** 追加のシステムコールを一切行わずにライブのスナップショットからハードウェア機能を自動導出し、マルチ GPU ワークステーション、ハイブリッドノート PC、ファンレスデスクトップ、ARM64 ボード、VM にわたって柔軟に適応します（`Zswap`、`省電力` プロファイル、`ソフトウェア表示`、`>64` コア CPU のバーのバケット化、5 桁ファン RPM のコンパクトゲージ、存在しないハードウェアのピルが `0 px` しか消費しない処理などを適切に扱います）。

### RTD3 セーフなマルチ GPU とサブプロセスゼロのテレメトリ
- **スリープ中の dGPU を決して起こさない：** `Nvml::init()` の *前* およびすべての照会の前に `/sys/bus/pci/devices/<bdf>/power/runtime_status` を確認し、アイドル `0%` の GPU は 3 回のアイドルサンプル後に ADR 0003 の 15 秒バックオフへスロットルし、復帰直後の電力スパイクをフィルタリングし、安全な D3cold 終了処理（`mem::forget`）を用いることで、ポーリング時にも終了時にもサスペンド中の NVIDIA GPU を決して起こしません。
- **テレメトリ用サブプロセスゼロ：** `/proc`、`/sys`、RTD3 保護下の `libnvidia-ml.so.1`、および Tokio 専用の `zbus 6` D-Bus をメモリ安全な Rust で直接読み取ります。`nvidia-smi`、`sensors`、`smartctl`、`lscpu`、`ps`、シェルフォークは一切使用しません。

### 追加権限不要のアラート、サンドボックス認識、11 言語対応
- **ポータル優先のしきい値通知：** 組み込みの CPU（使用率と温度）、GPU（使用率と温度）、RAM、Swap、ディスク使用率、バッテリー残量低下ルールに加え、カスタム `hwmon` センサー（温度／ファン）の上書きルールをヒステリシスデッドバンドとクールダウン付きで評価し、追加権限不要の `org.freedesktop.portal.Notification` 経由で通知します（ネイティブ環境では `org.freedesktop.Notifications` にフォールバック）。
- **配慮の行き届いた Flatpak 統合：** `OnceLock` でサンドボックス状態を 1 度だけキャッシュし、サンドボックス制限のかかるビュー（ホスト PID／マウント）には端正な Frosted Glass 通知を表示します。また、Wayland XDG アクティベーショントークンとゾンビゼロの `pidfd_open` + `AsyncFd` 回収を用いて `cosmic-monitor`（またはカスタムの `system_monitor_command`、Flatpak 内では `flatpak-spawn --host` 経由）を起動します。

> [!TIP]
> **概要** Bento グリッド内の任意のサマリーカードをクリックすると、対応する詳細診断タブへ直接移動できます。また、**設定 → トップバー** ではクリック時の動作やピルごとの表示を細かくカスタマイズできます。

<details>
<summary><strong>7 つの詳細診断タブをすべて見る</strong></summary>

1. **CPU：** `60秒`／`5分` で切り替え可能なエリアスパークライン、ユーザー／システム／I/O 待ちの使用率内訳、コア別バーマトリクス（`>64` コアのワークステーションは 64 本のバーへきれいに集約）に疎／ハイブリッド `coretemp` および ARM64／プラットフォーム温度フォールバックを装備、`cpufreq` ガバナー／省電力性能優先度 (EPP)／周波数、ロードアベレージ、CPU 使用率上位 5 プロセス。
2. **GPU：** マルチ GPU セレクター（NVIDIA NVML + Intel／AMD DRM）、`スリープ (D3)` RTD3 バッジ、`ソフトウェア表示` 検出（`simpledrm`、`virtio_gpu`、`vmwgfx`）、クロック、消費電力／電力制限、VRAM／GTT、ホットスポット／メモリ温度、分離された `PCIe` TX/RX スループット、およびオプトインの同一 UID DRM `/proc/<pid>/fdinfo` エンジン使用率。
3. **センサー：** 半円 RPM ゲージ（目標 RPM／異常テレメトリを含む）を備えたファン一覧ストリップ、PWM デューティ比表示、ワンクリックの **トップバーにピン留め** トグル、およびグループ化された完全な Linux `hwmon` チップツリー（`coretemp`、`acpi_fan`、`spd5118` DDR5 DIMM、`nvme`、`iwlwifi`、`acpitz`、USB-C `ucsi`、GPU `hwmon`）。
4. **ディスク（ストレージ）：** デバイス別の 2 系列 読込／書込スパークライン、LUKS／LVM／RAID の `dm_name` 基盤ディスク相関、`UDisks2` の NVMe／ATA SMART 健全性診断（ワンクリック手動更新付きの `60 秒` `TtlCache`）、およびローカルファイルシステムの容量バー（リモート／Flatpak バインドのノイズを除外）。
5. **メモリ：** 使用中／キャッシュ／空きのセグメント型 RAM ドーナツ、`60秒`／`5分` 履歴、`ZRAM` 圧縮比と RAM 節約量、Linux `Zswap`／`Zswapped` テレメトリ、ディスク Swap デバイス、およびメモリ使用量上位 5 プロセス。
6. **通信（ネットワーク）：** 物理 NIC 合計の RX/TX サマリー、仮想／コンテナおよび VPN／Tailscale フィルター、NIC 別の 2 系列スパークライン、セッション＆起動以降のバイト合計、エラー／ドロップカウンタ、および条件付きの `NetworkManager` Wi-Fi SSID・電波強度・ネゴシエートビットレートメタデータ。
7. **電源：** AC 電源状態、シングルおよびデュアルバッテリーの充放電電力、残り時間、バッテリー健全性／充放電回数（公称 `voltage_min_design` による正確な Wh 計算）、読み取り専用の充電しきい値、GPU 消費電力表示、およびライブの `system76-power`／`UPower.PowerProfiles` プロファイル（`高性能`、`バランス`、`省電力`）と切り替え可能なグラフィックスモード。

</details>

<details>
<summary><strong>5 種類のワンクリックトップバーレイアウトプリセットを見る</strong></summary>

すべてのプリセットは、COSMIC のデフォルトパネル片側上限 `<= 500 px` に余裕を持って収まるよう調整されています：

| プリセット | デフォルト幅 | 含まれるモジュール | おすすめの用途 |
| :--- | :---: | :--- | :--- |
| **ミニマル** | `123 px` | CPU % · メモリ % *（枠線なし）* | 超コンパクトなパネルや幅の狭いドック |
| **パフォーマンス Pro** *（デフォルト）* | `483 px` | CPU スパークライン + % + Pkg °C · GPU % + °C · メモリバー + % · ネットワーク ↓/↑ | ワークステーション、ゲーム、普段使い |
| **温度監視** | `427 px` | CPU % + Pkg °C · GPU °C + W · 最大ファン RPM · ストレージ 読/書 *（個別カプセル）* | 冷却、温度監視、ディスク I/O |
| **フル表示バー** | `498 px` | CPU % + °C · GPU %/D3 · メモリ % · ストレージ 読/書 · ネットワーク ↓/↑ · バッテリー % + W *（小フォント）* | フルテレメトリのノート PC とワークステーション |
| **マイクロリングのみ** | `146 px` | CPU · GPU · メモリ · バッテリーの円形リング *（デスクトップではバッテリー自動非表示）* | 高密度なアイコン風トップバー |

</details>

<details>
<summary><strong>3 層カラースタジオと厳選 13 パレットを見る</strong></summary>

**設定 → カラー** を開くと、440 px ポップオーバー内ですべての視覚レイヤーを直接カスタマイズできます：

- **第 1 層 — 厳選 13 パレット：** *システム標準（ライブアクセント）*、*ティール＆アンバー*、*Catppuccin Mocha*、*Catppuccin Latte*、*Nord Frost*、*Tokyo Night*、*Dracula*、*Gruvbox*、*Rosé Pine*、*Solarized*、*サーマルヒートマップ*、*モノクローム*、*サイバーパンクネオン*。
- **第 2 層 — モジュール別＆要素別の上書き：** 全 8 個の `ModuleId` ドメイン（**CPU**、**GPU**、**メモリ**、**温度**、**ファン**、**ストレージ**、**ネットワーク**、**バッテリー**）にわたって、9 種類の色および塗りつぶし不透明度要素を全体またはモジュールごとに個別に微調整できます。
- **第 3 層 — RGBA／HSVA／HEX スタジオと WCAG 2.1 保護：** 色相／彩度／明度／アルファのスライダー調整、`#RRGGBB`／`#RRGGBBAA` HEX コードの貼り付け、単色と 通常→警告→危険 のしきい値ランプの切り替え、自動 **WCAG 2.1 AA／AAA** コントラスト保護の有効化、および検証済み **RON** または **JSON** テーマバンドルのエクスポート／インポート（上限 `64 KiB`）が行えます。

</details>

---

## アーキテクチャ

Pulse はコンパイル時の厳格なクレート境界を強制し、ハードウェアコレクターと設定モデルが GUI ツールキットから完全に切り離されたヘッドレスでテスト可能な状態を維持します：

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
> **なぜ `wgpu` ゼロなのか？** 常駐する Wayland パネルアプレット内で Vulkan／Mesa `wgpu` を有効化すると、通常 `~150–300 MiB` の常駐ドライバ／コンテキスト RSS が増加し、外部 GPU も起こしてしまいます。Pulse は `iced_tiny_skia` ソフトウェアラスタライズで鮮明に描画することで、閉止時のメモリを `30 MiB` RSS（`24.9 MiB` PSS）未満に抑え、閉じるたびに `10.27 MiB` の HiDPI ポップアップ SHM バッファ全体を即座に解放します。

---

## 検証済みのライブパフォーマンスバジェット

以下の測定値はすべて、**System76 Bonobo WS**（Intel Core Ultra 9 275HX 24 コア、NVIDIA GeForce RTX 5090 Laptop GPU ドライバ `595.104.02`、3840×2400 @ 200% HiDPI、Linux `7.2.15`）上の Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` 内でライブ記録されました。詳細な計測手法、`/proc/<pid>/task/*/comm` スレッド一覧、`strace -c` システムコール表、20 回開閉リーク実証、および再現可能な監査コマンドは [`docs/PERFORMANCE.md`](./PERFORMANCE.md) に記録されています。

| 指標 | 目標バジェット | ライブ実測結果 | 備考 |
| :--- | :--- | :--- | :--- |
| **リリースバイナリサイズ** | コンパクト、GPU ライブラリゼロ | **`21.38 MiB`**（`22,417,632` B） | Fat LTO、ストリップ済み（11 言語 Fluent／`14,289` キーおよび `DeviceCapabilities` 込み、1 言語ベースライン比 `+4.31%`；`.deb` **`6.23 MiB`** / `6,537,296` B）；`ldd` は `libxkbcommon`、`libgcc_s`、`libm`、`libc` のみにリンク |
| **閉止時アイドルスレッド（非 GPU／RTD3）** | `<= 8` スレッド | **`8` スレッド**（最小 `8`／最大 `8`） | `TOKIO_WORKER_THREADS=1`、単一の `pulse-poller` OS スレッド；NVIDIA／CUDA ライブラリのマップ `0` 件 |
| **閉止時アイドルスレッド（active-D0 NVML）** | 正確な差分を記録 | **`9` スレッド** | dGPU がアクティブな PCI D0 に保持されている場合の NVIDIA ドライバスレッド `cuda0000b00002d` が `+1` |
| **幅不足非表示 GPU の NVML ゼロ** | 非表示 GPU は NVML をスキップ | **`0 kB` NVML／`8` スレッド** | パネル幅不足で非表示になった末尾の有効 GPU ピルは NVIDIA／CUDA `.so` ファイルを `0` 件マップ（RSS `28.44 MiB`／PSS `24.12 MiB`） |
| **閉止時アイドル RSS（非 GPU／RTD3）** | `< 30 MiB` | **`29.16 MiB`** VmRSS（PSS `24.91 MiB`） | Anon `6.06 MiB`、Shmem `360 kB`、`55` FD；glibc `M_ARENA_MAX=2` |
| **閉止時アイドル RSS（active-D0 NVML）** | 正確な差分を記録 | **`49.24 MiB`** VmRSS（PSS `44.78 MiB`） | NVIDIA ドライバ差分 `+20.09 MiB`（`RssAnon` `+16.13 MiB` + `libcuda.so`/`libnvidia-ml.so`）、Shmem `464 kB`、`74` FD |
| **閉止時アイドル CPU（120 秒）** | 1 コアの `< 0.5%` | 非 GPU **`0.083%`**／active-D0 **`0.108%`** | 閉止時ポーリング間隔 `2 s` において堅牢化前ベースライン比 **`-23.1%`**／**`-13.4%`** |
| **`strace` 定常状態の健全性** | `execve` `0`、`timerfd` ループ `0` | **テレメトリ `execve` `0`**、**`timerfd_settime` `0`** | 非 GPU で `48.19` syscalls/s（`62.7 s` 中に `pread64` `888` 回 vs. `openat` `10` 回）；NVML `ioctl` は **`32.6 s` 中わずか `2` 回**（ADR 0003 15 秒バックオフ） |
| **20 回ポップオーバー開閉リーク実証** | リーク `0` | **スレッド、SHM、FD リーク `0`**（20/20） | スレッド `9 ↔ 10 ↔ 9`、SHM `464 ↔ 10,976 ↔ 464 kB`、`+0.3 s` で即座に FD `114 → 83`（`86c0533` 上で `5/5` 検証済み）；終了ごとに `~12.2 MiB` 解放 |
| **ポップオーバー表示時 CPU（440 px @ 200% HiDPI）** | 誠実なライブ実測 | 概要 **`2.53%`**（`1 Hz`、**`-11.8%`**） | 一時停止（`0 Hz`）：`1.00%`（UI `0.25%`）；7 タブ：**`0.58%–3.00%`**（**GPU `-31.6%`**、**ディスク `-46.4%`**、**電源 `-30.1%`**）；設定：**`0.60%`** |
| **P0 オーバーフロー＆耐障害性ストレステスト** | フリーズ／クラッシュ／パニックゼロ | **すべて PASS** | 全 5 プリセット + 大フォント 8 モジュール（`1,511/540 px`）+ 設定を開いたまま `Top→Left→Bottom→Right→Top`（パネル／ポップアップエラー `0`）、さらに 25 回テーマ切替＆破損 RON リカバリ |

> [!NOTE]
> **スレッドの透明性：** Pulse 自身の D-Bus スタック（`zbus 6.6.0`）は厳格に Tokio 専用で、`async-io`／`blocking` への依存はゼロです。唯一の `async-io` + `blocking-1` スレッドペアは、上流の `libcosmic` `a11y`（`accesskit_unix@6c20249` → `zbus 5.19.0`）のみに由来します。完全なスレッド一覧は [`docs/PERFORMANCE.md`](./PERFORMANCE.md) を参照してください。

### エコシステム内での率直な比較

以下の各モニターはそれぞれ異なるデスクトップ環境や設計思想を対象としています。Pulse の位置づけをアーキテクチャ面から率直に比較します：

| 機能・特性 | **Pulse**（`cosmic-ext-applet-pulse`） | **Astra Monitor** *（GNOME）* | **軽量 COSMIC アプレット** *（例：`minimon`、`sysinfo` ベース）* |
| :--- | :--- | :--- | :--- |
| **対象デスクトップ** | Pop!_OS COSMIC™ 26.04+ ネイティブ（`libcosmic` + Wayland） | GNOME Shell（GJS／GTK／Clutter） | COSMIC™ パネル（`libcosmic`） |
| **レンダラー／GPU 初期化** | `tiny-skia` ソフトウェアレンダリング（`wgpu` 機能は無効） | GNOME Shell コンポジター（Clutter／Cogl） | 通常は標準 `libcosmic`（`wgpu`／Vulkan 初期化）または最小限のテキスト |
| **ランタイムスレッド＆ヒープ調整** | `TOKIO_WORKER_THREADS=1`、glibc `M_ARENA_MAX=2`、`malloc_trim(0)` | `gnome-shell` JS プロセス内で実行 | 通常はコア数に応じたデフォルト Tokio ランタイム |
| **テレメトリ収集** | バス考慮の 3 層 Rust（`Hot` `OwnedFd`+`pread64` / `Warm` 必要時 / `ColdPush` D-Bus） | GJS + `libgtop` + 定期的な CLI／sysfs プローブ | 通常は `sysinfo` クレートのスナップショット |
| **テレメトリ用サブプロセスゼロ** | はい — シェル／CLI ツールは完全にゼロ | 部分的（一部バックエンドで `nvidia-smi`／`sensors` などの補助ツールを使用） | 通常ははい（`sysinfo` 経由） |
| **NVIDIA RTD3 D3cold 保護** | 初期化前の PCI `runtime_status` ゲート + ADR 0003 15 秒アイドルバックオフ + 安全な D3cold ドロップ | 設定可能なポーリング／外部ツール | 未対応またはポーリング時に dGPU を起こすことが多い |
| **詳細診断とセンサー** | 440 px Frosted Glass Bento 概要 + 7 タブ（完全な `hwmon`、SMART、ZRAM／Zswap、電源を含む） | 豊富な GNOME ポップアップメニュー＆グラフ | コンパクトなトップバー／軽量ポップアップ概要 |
| **テーマとアクセシビリティ** | インライン 3 層 RGBA／WCAG 2.1 カラースタジオ、13 パレット、RON／JSON バンドル、`a11y` | 豊富な GNOME スタイル設定 | 基本的な COSMIC テーマ／アクセントを継承 |
| **権限の姿勢** | 厳格な読み取り専用、`sudo`／Polkit ゼロ、`X-HostWaylandDisplay` ゼロ、Flatpak `--device=dri` | GNOME Shell 拡張機能（インプロセス） | アプレットにより異なる |

---

## インストールとクイックスタート

### 1. COSMIC Store／Flatpak（サンドボックスインストール）

[`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak) で公開されたら、**COSMIC Store** で **Pulse** を検索するか、COSMIC Flatpak リモートを追加してターミナルからインストールします：

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Flatpak サンドボックス内では、Linux の PID およびマウント名前空間の隔離により、ホストの `/proc/<pid>` プロセス一覧とホストのマウントへの参照が制限されます。Pulse はサンドボックスを厳格に最小権限に保ち（`--device=dri` のみ、`--filesystem=host` や `--filesystem=/sys/*` は一切付与しません）、それらのビューには控えめなワンクリックの **システムモニターを開く** ヘルパーを表示します。Pulse 本体の中でサンドボックス制限なしにホストのプロセスとマウントを完全に確認したい場合は、以下のネイティブ `.deb` パッケージをインストールしてください。

### 2. ネイティブ `.deb` パッケージ（完全なホストテレメトリ）

[GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases) から最新の `.deb` と `SHA256SUMS` をダウンロードし、チェックサムを検証してからインストールします：

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

またはソースからローカルで `.deb` をビルドします（[`cargo-deb`](https://github.com/kornelski/cargo-deb) が必要）：

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. ソースからのビルドとオフラインのディストリビューション向けパッケージング

Stable Rust `>= 1.93`（`edition = "2024"`）、[`just`](https://github.com/casey/just)、および Pop!_OS のネイティブビルドヘッダーをインストールします：

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

リポジトリをクローンし、fat-LTO リリースバイナリをビルド（`just`）して、`~/.local`（デフォルト）または任意のプレフィックスへインストールします：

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

**ディストリビューションパッケージ作成者向け（`rootdir` / `DESTDIR` およびオフラインベンダリング）：**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### COSMIC パネル／ドックへの Pulse の追加

1. **COSMIC 設定** → **デスクトップ** → **パネル**（または **ドック**）を開きます。
2. **パネルアプレットを設定** → **アプレットを追加** をクリックします。
3. **Pulse** を選択し、パネル上の好みの領域（**先頭**、**中央**、または **末尾**）に配置します。

---

## 対応言語

Pulse は [`i18n-embed`](https://crates.io/crates/i18n-embed) と [Project Fluent](https://projectfluent.org/) によって埋め込まれた **完全な Wave-1 LTR 11 言語**（**検証済み Fluent キー合計 `14,289`；各言語 `1,299` キー**）に加え、11 言語対応の `.desktop`・AppStream `metainfo.xml` メタデータおよび [`docs/i18n/`](..) 配下の翻訳ドキュメントを備えています：

| ロケール | 言語 | UI カタログ | ドキュメント |
| :--- | :--- | :--- | :--- |
| `en` | 英語 *（正規フォールバック）* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | ドイツ語（*Deutsch*） | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | スペイン語（*Español*） | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | フランス語（*Français*） | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | イタリア語（*Italiano*） | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | 日本語（*日本語*） | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](./README.md) |
| `ko` | 韓国語（*한국어*） | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | ポーランド語（*Polski*） | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | ポルトガル語 — ブラジル（*Português (Brasil)*） | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | ロシア語（*Русский*） | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | 簡体字中国語（*简体中文*） | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **COSMIC デスクトップの自動ロケールネゴシエーション：** 地域デスクトップタグを適切にマッピングし（`zh-CN` / `zh-SG` → `zh-Hans`、`es-ES` / `es-MX` → `es`、`de-DE` → `de`、`fr-FR` → `fr`、`pt-BR`、`ru-RU` → `ru`、`pl-PL` → `pl`、`it-IT` → `it`、`ja-JP` → `ja`、`ko-KR` → `ko`）、アクティブなロケールと英語フォールバックのみをメモリにロードします（`de_DE.UTF-8` でライブ実測 `RssAnon` `+844 kB`）。
- **厳格な CI 検証（`just check-i18n`）：** 全 11 言語にわたる 100% のキー／変数一致、スラブ語系 4 形式 CLDR 複数形（`ru`、`pl`）、`PanelStr`（`<= 32` B）および `A11yStr`（`<= 64` B）の UTF-8 バイト上限、商標保持、および `440 px` ポップオーバーの幅バジェットを強制します。

---

## 厳格な読み取り専用と最小権限の保証

Pulse は検証可能で CI により強制されるセキュリティ境界を軸に設計されています：

- **厳格な読み取り専用テレメトリ：** `/proc`、`/sys`、RTD3 保護下の `libnvidia-ml.so.1`、および読み取り専用 D-Bus エンドポイントのみを読み取ります。`/sys` やハードウェア制御ノードへ書き込むことは決してありません。
- **権限昇格ゼロ：** `root`、`sudo`、`CAP_SYS_RAWIO`、または Polkit 認証を一切要求しません。
- **テレメトリ用サブプロセスゼロ：** シェル、`nvidia-smi`、`sensors`、`smartctl`、`lscpu`、`ps` を一切呼び出しません。
- **`X-HostWaylandDisplay` ゼロ：** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` には `X-HostWaylandDisplay` を一切記載していません。
- **最小限の Flatpak サンドボックス：** `--device=dri` のみを使用し（`--device=all`、`--filesystem=/sys/*`、`--filesystem=host` は決して使いません）、`--share=network` は `/proc/net/dev` のホスト NIC 参照のみに限定し（外向きソケットゼロ）、アラートは追加権限不要の `org.freedesktop.portal.Notification` 経由で配信します。

Flatpak `finish-args` の完全な監査表、脅威モデル、および非公開の脆弱性報告 SLA については [`SECURITY.md`](./SECURITY.md) を参照してください。

---

## コントリビュートと開発

コントリビュートを歓迎します！すべてのプルリクエストは、Pulse のクリーンルーム独自性ルール、SPDX ヘッダー、アーキテクチャ不変条件、および **Developer Certificate of Origin（`git commit -s`）** に従う必要があります。

### クイックスタート検証コマンド

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### ワークスペースのクレート境界

| クレート | ライセンス | 範囲と許可される依存関係 |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | ヘッドレス 3 層 Linux テレメトリエンジン（`Hot` / `Warm` / `ColdPush`、8 ハードウェアドメイン、`RingBuffer`）。`libcosmic`、`iced`、`wgpu`、`sysinfo`、`regex`、`async-io`、`blocking` は **ゼロ**。 |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | バージョン管理された `cosmic-config` v1（RON）スキーマ、3 層 RGBA／WCAG テーマ、`DeviceCapabilities`、および `TopBarFitPlan`/`PollPlan`。`cosmic-config`（`macro`）、`serde`、`ron`、`pulse-telemetry` に **のみ** 依存。 |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | COSMIC パネルアプレットバイナリ：`pulse-poller`、ズレのないトップバー、440 px Frosted Glass Bento 概要、7 タブ、設定＆カラースタジオ、Portal アラート、11 言語 Fluent UI。 |

### センサーコレクターまたは翻訳の追加

- **新しいハードウェアセンサー／コレクター：** `crates/pulse-telemetry` に純粋でユニットテスト済みの読み取り専用パーサーを実装し（適切な `Hot` / `Warm` / `ColdPush` 層を選択してサブプロセス・書き込みゼロを検証）、必要に応じて `pulse_config::DeviceCapabilities` でケイパビリティフラグを公開し、`fl!()` キーで UI ビューに接続して、`cargo run --release -p pulse-telemetry --all-features --example dump` でライブベンチマークを行ってください。
- **新しい翻訳または翻訳の改善：** `i18n/<locale>/cosmic_ext_applet_pulse.ftl` の Fluent カタログ（または `docs/i18n/<locale>/` のドキュメントミラー）を編集し、ブランド／商標表記はそのまま保持したうえで `just check-i18n && just test` を実行してください。

### ドキュメント一覧

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — 開発セットアップ、クレート境界、不変条件、ローカライズガイド、DCO ポリシー
- [`SECURITY.md`](./SECURITY.md) — 脅威モデル、Flatpak `finish-args` 完全監査、脆弱性報告
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Pop!_OS 26.04 ライブベンチマーク、スレッド一覧、`strace` 監査、20 回開閉リーク実証
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — リリース＆配布チェックリスト（GitHub、`pop-os/cosmic-flatpak`、COSMIC Orbit）
- [`CHANGELOG.md`](./CHANGELOG.md) — 完全なリリース履歴

---

## ライセンスと商標帰属

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** は **GNU General Public License v3.0 only（`GPL-3.0-only`）** の下でライセンスされています — [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0) を参照してください。
- **`crates/pulse-telemetry`** および **`crates/pulse-config`** は **Mozilla Public License 2.0（`MPL-2.0`）** の下でライセンスされています — [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0) を参照してください。

COSMIC™ は System76, Inc. の商標です。Pulse（`cosmic-ext-applet-pulse`）は独立したコミュニティプロジェクトであり、System76, Inc. と提携しているものではなく、同社による承認や推奨を受けたものでもありません。詳細は [`NOTICE`](../../../NOTICE) を参照してください。

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse（`cosmic-ext-applet-pulse`）— パフォーマンス＆リリース堅牢化監査

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <strong>日本語</strong> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

このドキュメントは、Pop!_OS COSMIC 26.04 の実稼働環境における **Pulse v0.1.0**（`cosmic-ext-applet-pulse`）のパフォーマンス、システムコール、メモリ／スレッドリーク、および耐障害性に関するライブ監査結果を記録したものです。以下の数値はすべて `cosmic-panel` 内の実機ハードウェア上で実測されたものであり、推測や外挿は一切含まれていません。

---

## 1. テスト用ハードウェア、OS、ビルド環境

| 項目 | 検証済み構成 |
| :--- | :--- |
| **システム** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX（24 コア／24 スレッド） |
| **iGPU** | Intel Arrow Lake-S Graphics（`0000:00:02.0`、`i915`） |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU（`0000:02:00.0`、ドライバ `595.104.02`、PCI ランタイム PM `active` / `control=on`） |
| **メモリ** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM（`zram0`） |
| **ディスプレイ** | Sharp `LQ180D1JW01`（`eDP-2`、`3840×2400 @ 120.000 Hz`、**200% HiDPI スケール**） |
| **OS とカーネル** | Pop!_OS 26.04 LTS（`resolute`）、Linux `7.2.15-76070215-generic`（`HZ=100` `USER_HZ`） |
| **パネル** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **ツールチェーン** | `rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **GUI／ランタイム固定版** | `libcosmic 1.0.0` & `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc`（`tiny-skia` ソフトウェアレンダラー、`wgpu` ゼロ）、`tokio 1.54.1`（`TOKIO_WORKER_THREADS=1`）、`zbus 6.6.0`（Tokio 専用）、`nvml-wrapper 0.13.0`、`accesskit_unix 0.18.0` @ `6c20249` |
| **アロケータ／ランタイム保護** | 起動時 `mallopt(M_ARENA_MAX, 2)`、ポップオーバー終了時 `malloc_trim(0)`、`TOKIO_WORKER_THREADS=1` |

### リリースバイナリ監査（`cargo build --release -p cosmic-ext-applet-pulse`）

ワークスペースの `[profile.release]` でビルド：`opt-level = 3`、`lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = "symbols"`（x86_64 上の `clang + mold`）。

| 指標 | 堅牢化前ベースライン（`99d013f`） | 最終リリース（`86c0533`） | 差分 |
| :--- | :--- | :--- | :--- |
| **ディスク上サイズ（ストリップ済み、Fluent i18n 込み）** | `21,453,792` B（`20.46 MiB`、1,268 キー） | **`21,491,552` B（`20.50 MiB`、1,276 キー）** | `+37,760 B`（`+0.18%`） |
| **ELF `text`（`size`、`.rodata` 含む）** | `20,894,010` B | **`20,931,097` B** | `+37,087 B`（`+0.18%`） |
| **ELF `data`（`size`）** | `555,736` B | **`556,472` B** | `+736 B`（`+0.13%`） |
| **ELF `bss`（`size`）** | `11,108` B | **`11,476` B** | `+368 B`（`+3.3%`） |
| **バイナリ形式（`file`）** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | 同一 |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **ネイティブ `.deb`（`cargo-deb`）** | — | **`6,370,004` B（`6.07 MiB`）**、`Depends: libc6, libxkbcommon0` | 検証済み（`dpkg-deb -I/-c`） |
| **動的共有ライブラリ（`ldd`）** | `libxkbcommon.so.0`、`libgcc_s.so.1`、`libm.so.6`、`libc.so.6` | **`libxkbcommon.so.0`、`libgcc_s.so.1`、`libm.so.6`、`libc.so.6`**（`libvulkan` **ゼロ**、`libEGL`/`libGL` **ゼロ**、ハードリンクされた `libnvidia-ml` **ゼロ**） | 新規依存ゼロ |

> **バイナリフットプリント注記：** 完全なパネルスペースバジェットエンジン（`pulse_config::budget`）、トップバースペースバジェットスタジオ UI（`非表示 — 幅不足` バッジ、ライブバジェットメーター、プリセット幅カード）、量子化された選択的 `TabChartCaches` 無効化、即時の `PackageOnly` コア別 FD 解放（`86c0533`）、および 8 個の新規 Fluent キーを追加したにもかかわらず、共通スタイルプリミティブ（`widgets/primitives.rs`）、統合された `ChartProgram` ディスパッチ、および `.sort_unstable_by` により、リリース版の純増を **`+36.9 KiB`（`+0.18%`）** に抑えました。以下の完全なライブアイドル／`strace`／20 回開閉／ポップオーバー表示時の実測値は `5e87307` で記録され、閉じた直後の即座の `114 → 83` FD 減少については `86c0533` 上の 5 回のライブサイクルで直接スポットチェックしました。その後の 11 言語 Wave-1 国際化および `DeviceCapabilities` 導入後のリリースフットプリント（バイナリ `22,417,632` B / `21.38 MiB`、`.deb` `6,537,296` B / `6.23 MiB`、検証済み `14,289` キー／各言語 `1,299` キー）と `de_DE.UTF-8` での閉じた状態のライブアイドル監査については、[セクション 9](#9-11-言語の国際化と-devicecapabilities-のリリースフットプリント) を参照してください。

---

## 2. エグゼクティブサマリー — 目標バジェットとライブ実測結果（`5e87307`）

| 監査カテゴリ | 目標バジェット | ライブ実測結果（`5e87307`） | 判定 |
| :--- | :--- | :--- | :---: |
| **閉じた状態のアイドルスレッド数（非 GPU／RTD3）** | `<= 8` スレッド（`TOKIO_WORKER_THREADS=1`） | **`8` スレッド**（120 秒間で最小 `8`／最大 `8`） | PASS |
| **閉じた状態のアイドルスレッド数（active-D0 NVML）** | active-D0 の正確な差分を記録 | **`9` スレッド**（NVIDIA ドライバスレッド `cuda0000b00002d` が `+1`） | PASS |
| **閉じた状態のアイドル RSS（非 GPU／RTD3）** | `< 30 MiB`（`< 30.7 MB`） | **`29.16 MiB`**（VmRSS `29,856 kB`；**PSS `24.91 MiB`**；Anon `6.06 MiB`；Shmem `360 kB`；FD `55`） | PASS |
| **閉じた状態のアイドル RSS（active-D0 NVML）** | active-D0 の正確な差分を記録 | **`49.24 MiB`**（VmRSS `50,424 kB`；PSS `44.78 MiB`；NVIDIA ドライバ差分 `+20.09 MiB`；Shmem `464 kB`；FD `74`） | PASS |
| **幅不足で非表示の GPU による NVML ゼロ実証** | 有効だが幅不足で非表示の GPU ピルは NVML を `0 kB` ロード | **NVIDIA／CUDA `.so` マッピング `0` 件（`0 kB`）**、**`8` スレッド**、RSS `28.44 MiB`（PSS `24.12 MiB`）、FD `42` | PASS |
| **閉じた状態のアイドル CPU（120 秒、非 GPU）** | 1 コアの `< 0.5%` | 1 コアの **`0.0833%`**（`120.001 s` で `10` ティック — ベースライン `0.1083%` 比 **`-23.1%`**） | PASS |
| **閉じた状態のアイドル CPU（120 秒、active-D0 NVML）** | 1 コアの `< 0.5%` | 1 コアの **`0.1083%`**（`120.001 s` で `13` ティック — ベースライン `0.1250%` 比 **`-13.4%`**） | PASS |
| **`zbus 6` スレッドポリシー** | `zbus 6` の `async-io` / `blocking` スレッドゼロ | **`Cargo.lock` + `strace` で検証済み**：`zbus 6.6.0` は厳格に Tokio 専用。唯一の `async-io` + `blocking-1` ペアは上流 `libcosmic` `a11y`（`accesskit_unix@6c20249` → `zbus 5.19.0`）に由来 | PASS |
| **テレメトリ用サブプロセスの `execve` 呼び出し** | `strace` 内でテレメトリ用サブプロセス `0` | 定常状態のケース A（`62.67 s`）およびケース B（`32.64 s`）で **`0`**（ライフタイム全体でテレメトリ用サブプロセス `0`） | PASS |
| **高頻度 `timerfd` 再描画ループ** | 10〜30 ms の `timerfd` ループゼロ | 定常状態のケース A（`62.67 s`）およびケース B（`32.64 s`）で `timerfd_settime` 呼び出し **`0`** | PASS |
| **20 回ポップオーバー開閉リーク実証** | スレッド／SHM／FD リーク `0`；即時の FD 解放と `malloc_trim(0)` | **20/20 検証済み（`5e87307`）+ 5/5 即時 FD スポットチェック（`86c0533`）**：スレッド `9 ↔ 10 ↔ 9`、SHM `464 ↔ 10,976 ↔ 464 kB`、**`+0.3 s` で即座に FD `114 → 83`**（過渡的な `107` スナップショット `0` 回）、終了ごとに `~12.2 MiB` 解放 | PASS |
| **ポップオーバー表示時 CPU（440 px @ 200% HiDPI）** | 全ビューにわたる誠実なライブ実測 | 概要 **`2.53%`**（`2.87%` 比 `-11.8%`）、一時停止中 **`1.00%`**（UI `0.25%`）、7 タブ全体で **`0.58%–3.00%`**（**GPU `-31.6%`**、**ディスク `-46.4%`**、**電源 `-30.1%`**、**メモリ `-13.0%`**）、設定 **`0.60%`** | PASS |
| **P0 パネルオーバーフロー＆向き変更耐久テスト** | `cosmic-panel` のフリーズ、クラッシュ、ポップアップエラーゼロ | **100% PASS**：全 5 プリセット + 大フォント 8 モジュール（`1,511/540 px · 6 hidden`）+ 設定を開いたまま `Top→Left→Bottom→Right→Top`；パネル PID `3710690` 不変、ポップアップログエラー `0` | PASS |
| **負荷試験：高速テーマ切替／向き変更／破損 RON** | クラッシュゼロ、パニックゼロ、スレッド／FD リークゼロ | **すべて PASS**：COSMIC テーマ切替 25 回、パネル向き変更 8 回、コールドスタート＆ホットリロードでの破損 RON リカバリ | PASS |

---

## 3. パネル閉止時の 120 秒アイドル監査

ライブの `cosmic-panel` 内で、合成マウス／キーボード操作を一切行わず、デフォルトの閉止時ポーリング間隔 `2000 ms`（`closed_poll_ms = 2000`）で 2 つのクリーンな 120 秒アイドル計測ウィンドウを記録しました：

- **ケース A（非 GPU トップバー）：** `PerformancePro` で CPU（スパークライン + パッケージ温度）、メモリ（% + バー）、ネットワークの各ピルを有効化。GPU ピルを除外することで `PollMask` から `GPU_NVML` が除かれ、`libnvidia-ml.so.1` は一切 `dlopen` されません。アクティブな外部 NVIDIA GPU を持たないシステム、または dGPU が PCI D3cold でサスペンド中のハイブリッドノート PC を表します。
- **ケース B（Active-D0 NVIDIA GPU）：** Bonobo WS 上で RTX 5090 Laptop GPU がアクティブな PCI D0（`runtime_status = active`）に保持された状態での、初期設定そのままの `PulseConfig::default()`（`PerformancePro`：CPU + GPU + メモリ + ネットワーク）。

### メモリ、スレッド、FD、および 120 秒 CPU の比較（`5e87307`）

| 指標 | ケース A：非 GPU（`PID 3885161`） | ケース B：Active-D0 NVML（`PID 3886162`） | Active-D0 NVML 差分 | 堅牢化前ベースライン（ケース A／ケース B） |
| :--- | :---: | :---: | :---: | :---: |
| **監査時間** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120 秒アイドル CPU（1 コア）** | **`0.0833%`**（`10` ティック：`5u` + `5s`） | **`0.1083%`**（`13` ティック：`6u` + `7s`） | `+0.0250%` | `0.1083%`（**`-23.1%`**） / `0.1250%`（**`-13.4%`**） |
| **メインスレッドのコンテキストスイッチ／秒** | `2.22 /s`（自発 `250`、非自発 `17`） | `2.22 /s`（自発 `257`、非自発 `9`） | `0.00 /s` | *（旧ベースラインは全スレッド合計：`10.86` / `11.22 /s`）* |
| **VmRSS（開始 → 終了）** | `29,756 → 29,856 kB`（**`29.16 MiB`**） | `50,300 → 50,424 kB`（**`49.24 MiB`**） | **`+20,568 kB`（`+20.09 MiB`）** | `27.38 MiB` / `47.45 MiB` |
| **PSS（Proportional Set Size）** | `25,512 kB`（**`24.91 MiB`**） | `45,856 kB`（**`44.78 MiB`**） | `+20,344 kB`（`+19.87 MiB`） | `23.10 MiB` / `43.05 MiB` |
| **RssAnon（プライベートヒープ／`.bss`）** | `6,208 kB`（`6.06 MiB`） | `22,728 kB`（`22.20 MiB`） | **`+16,520 kB`（`+16.13 MiB`）** | `5,344 kB` / `21,728 kB` |
| **RssFile（共有コード／`.so`）** | `23,288 kB`（`22.74 MiB`） | `27,232 kB`（`26.59 MiB`） | `+3,944 kB`（`+3.85 MiB`） | `22,316 kB` / `26,376 kB` |
| **RssShmem（`softbuffer` Wayland SHM）** | **`360 kB`**（`0.35 MiB`） | **`464 kB`**（`0.45 MiB`） | `+104 kB`（GPU ピル幅増分） | `376 kB`（`-16 kB`） / `488 kB`（`-24 kB`） |
| **スレッド数（最小／最大／終了時）** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`**（`cuda0000b00002d`） | `8` / `9` |
| **オープン FD 数（最小／最大／終了時）** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`**（`/dev/nvidia*` + DRM） | `55` / `74` |
| **マップ済み NVIDIA／CUDA `.so`（`smaps`）** | `0 kB`（マッピング `0` 件） | ファイル RSS `5,628 kB`（`11` マッピング：`libcuda.so.595.104.02`、`libnvidia-ml.so.595.104.02`、`/dev/nvidiactl`）+ `RssAnon` `~16.1 MiB` | ドライバの正確なコスト | 同一 |

### 幅不足で非表示の GPU による NVML ゼロ実証（`PID 3884294`）

パネル閉止中に **有効化されている** 末尾の GPU ピルがパネル幅不足で非表示になった際、`pulse_config::TopBarConfig::required_poll_plan_for_fit` が `PollMask::GPU_NVML` を確実に除外することを検証するため、`大` フォントの 5 モジュール構成（`CPU | メモリ | ネットワーク | ストレージ | GPU`：`CPU` と `メモリ` がパネル上限 `540 px` を消費し、有効な `GPU` ピルが幅不足で非表示になる構成）で Pulse を新規起動しました：

| 指標 | 実測結果（`PID 3884294`、閉止時 6 ティック経過後の安定値） | 判定 |
| :--- | :--- | :---: |
| **`/proc/<pid>/smaps` の NVIDIA／CUDA／NVML マッピング** | **マッピング `0` 件（仮想サイズ `0 kB`、RSS `0 kB`）** | **PASS — NVML `dlopen` ゼロ** |
| **スレッド数** | **`8`**（`cuda0000b00002d` ワーカースレッドの生成ゼロ） | **PASS** |
| **VmRSS／PSS／RssShmem／オープン FD** | `28.44 MiB`（`29,124 kB`） / `24.12 MiB`（`24,699 kB`） / `400 kB` / `42` FD | **PASS** |

> **Active-D0 NVML が約 20 MiB の RSS を追加する理由：** Pulse 自身が GPU バッファを一切確保していなくても、NVIDIA の `libnvidia-ml.so.595.104.02` は `libcuda.so.595.104.02` を読み込み、共有コード `5.50 MiB` とプライベートドライバの `.bss`／ヒープ `~16 MiB` をマップして、`cuda0000b00002d` イベントスレッドを 1 本起動します。GPU ピルが無効化されている場合、パネル幅不足で非表示になっている場合、またはすべての NVIDIA GPU が PCI D3cold でランタイムサスペンドしている場合（`rtd3_sleep_guard = true`）、Pulse は `Nvml::init()` を完全にスキップするため、NVIDIA ライブラリは一切マップされず、閉止時のアイドル状態は **`8` スレッド／`28.4–29.2 MiB` RSS（`24.1–24.9 MiB` PSS）** に保たれます。
>
> **i18n 導入前ベースラインとの率直な RSS 比較：** i18n 導入前のベースライン（ケース A `27.38 MiB`／ケース B `47.45 MiB`）と比べ、コールドスタート後の閉止時 RSS は埋め込みの 1,276 キー Fluent ローカライズバンドルおよびスペースバジェット／選択的キャッシュ状態により `~1.8 MiB`（`RssAnon` `+0.86 MiB` + `RssFile` `+0.95 MiB`）増加しましたが、**120 秒閉止時アイドル CPU は `-23.1%`（ケース A）および `-13.4%`（ケース B）削減** され、閉止時の Wayland SHM も **`-16` 〜 `-24 kB` 減少** しました。

---

## 4. `/proc/<pid>/task/*/comm` 全スレッド内訳

`/proc/<pid>/task/*/comm`、`/proc/<pid>/task/*/wchan`、`strace -f` の `clone3`／`prctl(PR_SET_NAME)` 起動トレース、および `Cargo.lock` 依存グラフによって検証しました：

| # | スレッド `comm` | `wchan`（アイドル時） | ケース A（120 秒 CPU） | ケース B（120 秒 CPU） | 正確な由来と役割 |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%`（`8` ティック） | `0.075%`（`9` ティック） | メインの `winit`/`iced`/`tiny-skia` UI＆Wayland イベントループ |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | 単一の Tokio ランタイムワーカー（`TOKIO_WORKER_THREADS=1`）；`cosmic-config` ウォッチャーと遅延初期化 Cold 層 `zbus 6.6.0` を実行 |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | `libcosmic` / `sctk` `calloop` Wayland `cosmic_panel_applet` プロトコルスレッド（`strace` で `cosmic_panel_applet` レジストリイベントの受信を確認済み） |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | `iced_winit` / `window_clipboard` により起動される `smithay-clipboard 0.8.0` Wayland データデバイススレッド |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%`（`2` ティック） | `0.042%`（`5` ティック） | Pulse 唯一の専用 OS テレメトリスレッド（ポーリング間隔の間は `mpsc::recv_timeout` でクリーンにスリープ；追加のタイマースレッドはゼロ） |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | 上流 `accesskit_unix 0.18.0`（`wash2/accesskit#6c20249`）の AT-SPI2 アダプタスレッド（`org.a11y.Status.ScreenReaderEnabled` を監視） |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | #6（`accesskit_unix@6c20249` → `atspi` → `zbus 5`）のみによって起動される上流 `zbus 5.19.0` ブロッキングプールスレッド |
| 8 | `async-io` | `ep_poll` | `0.000%`（`0` ティック） | `0.000%`（`0` ティック） | #6（`accesskit_unix@6c20249` → `atspi` → `zbus 5`）のみによって起動される上流 `zbus 5.19.0` `async-io` リアクタスレッド |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *（存在しない）* | `0.000%`（`0` ティック） | **Active-D0 NVIDIA のみ：** PCI バス `0000:02` 用の `libcuda.so.595.104.02` 内部ドライバイベントスレッド |
| 10 | `tokio-rt-worker` *（一時的、ポップオーバー表示中のみ）* | `ep_poll` | *（存在しない）* | *（存在しない）* | **ポップオーバー表示中のみ：** `libcosmic` の `activation_token_subscription` Wayland ハンドラスレッド（Tokio からの `std::thread::spawn` により `tokio-rt-worker` の `comm` を継承）；ポップオーバーを閉じるたびに `token_tx = None` でクリーンに終了 |

### `zbus 6` Tokio 専用の検証（`Cargo.lock`）

`Cargo.lock` を直接確認したところ、Pulse 自身の D-Bus スタックには `async-io` または `blocking` への依存が **一切ない** ことが裏付けられました：
- `pulse-telemetry 0.1.0`、`cosmic-ext-applet-pulse 0.1.0`、`cosmic-config 1.0.0`、`libcosmic 1.0.0`、`ashpd 0.14.3` → **`zbus 6.6.0`**（`zbus_macros` と `zbus_utils` のみに依存し、Pulse の単一 Tokio ワーカー上のみで動作）。
- `accesskit_unix 0.18.0`（`wash2/accesskit#6c20249`）、`atspi-common 0.13.0`、`atspi-proxies 0.13.0` → **`zbus 5.19.0`**（`async-io` + `blocking` に依存）。スレッド #6〜#8 の唯一の発生源はこの上流 `libcosmic` `a11y` 依存関係です。

### 永続 Hot 層 `OwnedFd` の検証（ケース A、`55` FD）

ケース A の実行中に `/proc/3885161/fd` を確認したところ、低速な `hwmon` バス（`spd5118`、`nvme`、`acpi_fan`、`iwlwifi`）上の永続 FD は **ゼロ** であることが裏付けられました：
- Hot 層 `/proc` & `/sys` 永続 `OwnedFd`：`/proc/stat`、`/proc/meminfo`、`/proc/loadavg`、`/proc/swaps`、`/proc/<pid>/net/dev`、`/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input`（`CoretempMode::PackageOnly` — 単一のパッケージセンサーのみ）、`/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}`、および NIC ごとの `{operstate,carrier}` ノード。
- ランタイム FD：`eventfd` `10`、`eventpoll` `8`、`socket` `4`、`timerfd` `4`（すべて非作動）、`pipe` `3`、SHM／memfd `5`。

---

## 5. `strace` 定常状態システムコール監査

Pop!_OS では `kernel.yama.ptrace_scope = 1` が設定されているため、トレースなしの 120 秒 CPU 計測とは別の専用計測として、`cosmic-panel` 内で `cosmic-ext-applet-pulse` の直接の親プロセスとして `strace -f -ttt -T` を起動しました（`sudo` なしで 100% YAMA 準拠、継承される `WAYLAND_SOCKET` FD を維持）。真の定常閉止時パネル動作を分離するため、起動・初期化の最初の `15.0 s` を除外しています。

### ケース A — 非 GPU 閉止時アイドル（`62.67 s` 定常ウィンドウ：`t = 15.0 s .. 77.67 s`）

- **総システムコール数：** `62.67 s` で `3,020` 回 = 全 8 スレッド合計 **`48.19 syscalls/sec`**（堅牢化前ベースライン `48.45/s` 比）
- **定常状態での `execve` / `execveat`：** **`0`**（ライフタイム全体でテレメトリ用サブプロセスゼロ；起動時のみの `execve` は上流 `winit-wayland`/`sctk-adwaita` のフォント／ポータル参照 `dbus-send`、`gsettings`、`fc-match` のみ）
- **定常状態での `timerfd_settime`：** **`0`**
- **定常状態での NVML `ioctl`：** **`0`**（`/dev/nvidia*` FD のオープン `0` 件）

| システムコール | 呼び出し回数（`62.67 s`） | 回数／秒 | 役割 |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Hot 層の永続 `OwnedFd` テレメトリ読み取り |
| `futex` | 724 | 11.55 | `pulse-poller` の `mpsc::recv_timeout(2s)` スリープ + ミューテックス受け渡し |
| `read` | 313 | 4.99 | Eventfd／パイプのウェイクアップ（`EAGAIN` ノンブロッキングドレイン） |
| `epoll_ctl` | 251 | 4.01 | `calloop` / `winit` イベントループの設定 |
| `epoll_pwait` | 251 | 4.01 | メイン UI + `sctk` + `smithay-clipboard` のアイドル待機 |
| `write` | 196 | 3.13 | Eventfd ウェイク通知 |
| `epoll_wait` | 140 | 2.23 | Tokio ワーカー + `accesskit_unix` のアイドル待機 |
| `recvmsg` | 126 | 2.01 | Wayland ソケット読み取り |
| `brk` | 60 | 0.96 | 軽微な glibc ヒープ調整（`M_ARENA_MAX=2`） |
| `sendmsg` | 31 | 0.49 | **厳密な 2.0 秒周期の閉止パネル Wayland フレームコミット（`62.67 s` で `31` 回）** |
| `madvise` | 18 | 0.29 | ヒープページの回収 |
| `openat` | 10 | 0.16 | **Warm 層の `/sys/class/net/<nic>/speed`（`6.0 s` ごとに 1 回）** |
| `close` | 10 | 0.16 | Warm 層 NIC 速度確認に対応するクローズ |
| `mprotect` | 2 | 0.03 | アロケータのページ保護更新 |

### ケース B — Active-D0 NVML 閉止時アイドル（`32.64 s` 定常ウィンドウ：`t = 15.0 s .. 47.64 s`）

- **総システムコール数：** `32.64 s` で `1,849` 回 = 全 9 スレッド合計 **`56.64 syscalls/sec`**（`pread64` `602`、`openat`/`close` `21`、`sendmsg` `16` = `0.49 /s`）
- **定常状態での `execve`：** **`0`** | **定常状態での `timerfd_settime`：** **`0`**
- **NVML `ioctl` 間隔（ADR 0003 実証）：** **`32.64 s` で `2` 回（`0.061 /s`）** — GPU 使用率 `0%` のサンプルが `3` 回連続した後、**ADR 0003 の 15 秒アイドルバックオフ** が active-D0 NVML クエリを `2 s` ごとから `15 s` に 1 回へとスロットルし、カーネルの PCI ランタイム PM が妨げられずに D3cold へ移行できることを実証しました。

---

## 6. 20 回ポップオーバー開閉リーク実証

### 検証手順

初期設定のクリーンな `5e87307` Pulse インスタンス（`PID 3886162`、active-D0 RTX 5090 有効）に対し、`/dev/uinput`（標準シート ACL 下の `python3-evdev` 仮想絶対ポインター、`root`/`sudo` ゼロ）を用いて `cosmic-comp` → `cosmic-panel` へ本物の Wayland ポインタークリックを送信し、続いて最終版 `86c0533`（`PID 3917621`）上で 5 サイクルの即時 FD スポットチェックを実施しました：
1. カーソルを中立座標へ移動し、トップパネル上の Pulse の CPU ピルをクリックして `440 px` Frosted Glass Bento ポップオーバーを開く。
2. 開いた状態を機械的に検証し（`RssShmem > 4,000 kB` かつ `Threads >= 10`）、表示状態（`+1.5 s`）をサンプリングして `/proc/<pid>/{status,smaps_rollup,fd}` を記録する。
3. ポップオーバーヘッダーの閉じる（`×`）ボタンをクリックして閉じる。
4. 閉じた状態を機械的に検証し（`RssShmem < 1,000 kB` かつ `Threads == 9`）、閉じた直後（`malloc_trim(0)`、Wayland スレッド終了、FD 解放を確認する `+0.3 s`）と閉止後の安定状態（`+1.5 s`）をサンプリングして `/proc/<pid>/{status,smaps_rollup,fd}` を記録する。
5. これを **20 サイクル連続** で繰り返し（開 `20/20` 検証済み、閉 `20/20` 検証済み）、最後に閉じた状態で `+5.0 s` 静置する。

### リーク実証テーブル（`PID 3886162`、堅牢化後 `5e87307`）

| チェックポイント | VmRSS | RssAnon | RssShmem | PSS | スレッド | オープン FD（+0.3 s → +1.5 s） | 備考 |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **ベースライン（開閉 0 回、閉止）** | `50,424 kB`（`49.24 MiB`） | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | ポップオーバー起動前のコールド閉止状態 |
| **サイクル 1 — 表示中** | `64,592 kB`（`63.08 MiB`） | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | トークンスレッド `+1`、2× HiDPI SHM `+10.27 MiB`、遅延 `zbus 6` + `AllCores` FD |
| **サイクル 1 — 閉止後** | `52,300 kB`（`51.07 MiB`） | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `malloc_trim(0)` + SHM 解放により `-12,292 kB` 回収；初回のみの遅延 `zbus 6`／Warm 層 FD `+9` |
| **サイクル 5 — 表示中** | `64,808 kB`（`63.29 MiB`） | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | 同一の `10` スレッド、SHM `10,976 kB`、FD `114` |
| **サイクル 5 — 閉止後** | `52,600 kB`（`51.37 MiB`） | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | サイクル 1 比でスレッド／SHM／FD の差分 `0` |
| **サイクル 10 — 表示中** | `64,908 kB`（`63.39 MiB`） | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | 同一の `10` スレッド、SHM `10,976 kB`、FD `114` |
| **サイクル 10 — 閉止後** | `52,728 kB`（`51.49 MiB`） | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | 減速する RSS プラトー（5 サイクルで `+128 kB`） |
| **サイクル 15 — 表示中** | `64,928 kB`（`63.41 MiB`） | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | 同一の `10` スレッド、SHM `10,976 kB`、FD `114` |
| **サイクル 15 — 閉止後** | `52,760 kB`（`51.52 MiB`） | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | サイクル 10〜15 でわずか `+32 kB` |
| **サイクル 20 — 表示中** | `65,024 kB`（`63.50 MiB`） | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | 同一の `10` スレッド、SHM `10,976 kB`、FD `114` |
| **サイクル 20 — 閉止後** | `52,852 kB`（`51.61 MiB`） | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **全 20 サイクルでスレッドリーク `0`、SHM リーク `0 kB`、FD リーク `0`** |
| **20 回後静置（+5 s）** | **`52,852 kB`（`51.61 MiB`）** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 サイクル検証済み；サイクル 1→20 合計 `+552 kB`（ベースライン `+640 kB` より `-88 kB` 引き締め）** |

### リーク分析
- **スレッドリークゼロ（20/20 サイクルで `9 → 10 → 9`）：** `PulseApplet::subscription` が `self.nav.popup` で `activation_token_subscription` をゲートし、`finish_popup_close()` で `self.token_tx = None` をドロップすることにより、閉じるたびに `libcosmic` の Wayland アクティベーショントークンハンドラスレッドがクリーンに終了することを証明しています。
- **Wayland SHM リークゼロ（20/20 サイクルで `464 → 10,976 → 464 kB`）：** `destroy_popup` のたびに、`10.27 MiB` の `softbuffer` ポップアップバッファ割り当て全体が解放されます。
- **閉止直後の即時 FD 調整（`+0.3 s` で即座に `114 → 83`、`86c0533` で検証済み）：** `5e87307` では Wayland サーフェス FD が即座に解放され（`+0.3 s` で `114 → 107`）、`CpuCollector` が次の巡回で 24 本のコア別 `coretemp` FD を閉じていました（`+1.5 s` までに `107 → 83`）。`86c0533`（`CpuCollector::set_coretemp_mode(PackageOnly)` が次のポーリングを待たずに即座に `close_core_fds()` を呼び出す変更）の後、`PID 3917621` 上の 5 サイクルライブスポットチェックにより、**`5/5` サイクルすべてで `+0.3 s` 時点に即座に FD `114 → 83`** となることを確認しました（過渡的な `107` スナップショット `0` 回、スレッド `9 ↔ 10 ↔ 9`、SHM `464 ↔ 10,976 ↔ 464 kB`、`cosmic-panel` PID `3710690` 不変、ポップアップログエラー `0`）。温度以外のタブ（GPU、ディスク、メモリ、通信、電源、設定）へ切り替えた場合も即座に FD が `114 → 90` へ減少します。
- **`malloc_trim(0)` による漸近的 RSS プラトー：** 閉じるたびに閉止時 RSS は即座に **`~12.2 MiB`** 低下します。サイクル 1 閉止時（`52,300 kB`）からサイクル 20 閉止時（`52,852 kB`）までの残留差分 `+552 kB` は、履歴リングバッファと `cosmic-text` グリフキャッシュが安定するにつれてきれいに減速します（サイクル 1〜5 で `+300 kB` → 5〜10 で `+128 kB` → 10〜15 で `+32 kB` → 15〜20 で `+92 kB`）。

---

## 7. 耐障害性ストレステスト

### 7.1 高速 COSMIC テーマ切替
ライブパネル `PID 3509237` 上で、デスクトップのテーマ設定（`com.system76.CosmicTheme.{Mode,Dark,Light}`）を **ライト**、**ダーク**、**ハイコントラスト（`is_high_contrast = true`）**、**Frosted Glass オフ／オン（`frosted_applets = false/true`、`frosted = Low/High`）**、および **カスタムアクセント（`#FF9F1CFF` アンバー／`#2EC4B6FF` エメラルド）** の間で高速に切り替えました（2 回の検証ランで合計 25 回の遷移、間隔 `0.7–0.8 s`）：
- **クラッシュ／再起動回数：** `0`（全 25 回の遷移を通じて `same_pid = true`）
- **スレッド／FD／SHM の安定性：** すべての切替を通じて `9` スレッド、`74` FD、SHM `488 kB` で微動だにせず安定
- **RSS 推移：** ベースライン `48,916 kB` → 復元後 `49,016 kB`（25 回の完全なテーマ再読み込み全体で合計 `+100 kB`）

### 7.2 水平 ↔ 垂直パネル向き切替
`PID 3509237` 上で、`com.system76.CosmicPanel.Panel/v1/anchor` をライブで `Top → Left → Bottom → Right → Top` と 2 周（`8` 回の遷移、各 `1.5 s` 待機）切り替えました：
- **クラッシュ／レイアウト固着回数：** `0`（全 8 回の遷移を通じて `same_pid = true`）
- **リソースの安定性：** すべての水平・垂直の向きにわたって、VmRSS `48,972 kB`、RssAnon `21,944 kB`、RssShmem `488 kB`、`9` スレッド、`74` FD で完全に同一。

### 7.3 破損および不完全な RON 設定のリカバリ
1. **コールドスタート破損テスト：** Pulse を停止し、`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/` に壊れた RON ファイルを書き込みました：
   - `top_bar`：構造体の途中で切れたデータ（`(items: [Cpu((show_icon: true, label: Some("BROKEN`）
   - `theme`：不正な構文（`{{{ NOT VALID RON ::: @@@ 12345 ]]]`）
   - `closed_poll_ms`：型の不一致（`"not_a_u64_interval"`）
   - `units`：**有効な** 部分キー（`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`）
   - **結果：** Pulse はクリーンにコールドスタートし（`PID 3540951`）、破損したキーには `PerformancePro` のデフォルトへフォールバックしつつ **有効な `units` は保持**（ライブパネル上で `°F` と `Kbps` が描画されることを目視確認）し、10 秒間のチェックを問題なく稼働しました（CPU `0.10%`、RSS `48,752 kB`、`9` スレッド、`74` FD、`journalctl` にパニックゼロ）。
2. **ライブホットリロード破損テスト：** `PID 3540951` の稼働中に、無効な `alerts`（`CORRUPT_HOT_WRITE(((`）とオーバーフローする `open_poll_ms`（`42949672959999999999999999`）を `v1/` へ直接書き込みました。
   - **結果：** クラッシュゼロ（`same_pid = true`）、`9` スレッドと `74` FD を維持、RSS `48,884 kB`、`journalctl` にパニックゼロ。

### 7.4 P0 パネルオーバーフロー＆向き変更フリーズ耐久テスト（`5e87307`）
`X-OverflowMinSize=1` をインストールし `cosmic-panel` PID `3710690` が稼働している状態で、Pulse の **設定 → トップバー** ポップオーバーを開き、以下の全手順を通じて開いたまま維持しました：
1. **ワンクリックプリセット全 5 種類**（*ミニマル*、*パフォーマンス Pro*、*温度監視*、*フル表示バー*、*マイクロリングのみ*）をライブで順番にクリック。
2. **`大` フォントの 8 モジュール負荷レイアウト**（`1,511 / 540 px · 幅不足により 6 件非表示`）を適用し、トップバーの能動的な非表示化（`540 px` の上限内に収まる `2/8` ピルがきれいに描画されること）と、設定内のアンバー色の `非表示 — 幅不足` モジュールバッジを目視確認。
3. 設定を開いたまま、**4 方向のライブパネル向き循環**（`Top → Left → Bottom → Right → Top`）を実施。
4. 耐久テスト後の応答性確認：パネル時計が正常に刻まれ（`03:48:59 → 03:49:01`）、Pulse をクリックするとポップオーバーが正常に開閉しました（SHM `4,304 ↔ 14,816 kB`）。
- **結果：100% PASS。** `cosmic-panel` PID `3710690` は一度も変わらず、`journalctl --user` における `No parent surface found for popup` および `surface missing from known popups` のメッセージはともに **`0`** 件で、フリーズやアプレットのクラッシュは一切発生しませんでした。

---

## 8. ポップオーバー表示時の CPU と `libcosmic` `Autosize` 分析（`5e87307`）

`PID 3886162` 上でライブ計測（論理幅 `440 px` = 200% HiDPI スケールで物理幅 `880 px`、Frosted Glass 有効、active-D0 RTX 5090、`open_poll_ms = 1000`）。ホバー由来のノイズを排除するためカーソルを `(40, 1200)` の中立位置に固定し、堅牢化前の `99d013f` ベースラインと直接比較しました：

| ポップオーバービュー | 計測時間 | 堅牢化後 CPU（`5e87307`） | 堅牢化前ベースライン | 差分 | メイン UI／`pulse-poller` | VmRSS（`PSS`） | RssShmem | スレッド／FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **概要（ライブ 1 Hz）** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB`（`53.47`） | `10,976 kB` | `10 / 114` |
| **概要（一時停止 0 Hz）** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB`（`53.40`） | `10,976 kB` | `10 / 114` |
| **CPU タブ（1 Hz）** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB`（`54.38`） | `10,976 kB` | `10 / 114` |
| **GPU タブ（1 Hz）** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB`（`54.37`） | `10,976 kB` | **`10 / 90`** |
| **センサー／ファンタブ（1 Hz）** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB`（`55.72`） | `10,976 kB` | `10 / 114` |
| **ディスクタブ（1 Hz）** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB`（`54.94`） | `10,976 kB` | **`10 / 90`** |
| **メモリタブ（1 Hz）** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB`（`54.87`） | `10,976 kB` | **`10 / 90`** |
| **通信タブ（1 Hz）** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB`（`55.17`） | `10,976 kB` | **`10 / 90`** |
| **電源タブ（1 Hz）** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB`（`55.00`） | `10,976 kB` | **`10 / 90`** |
| **設定スタジオ** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB`（`56.29`） | `10,976 kB` | **`10 / 90`** |
| **タブ閉止後（+3 s）** | — | — | — | — | — | **`54.26 MiB`（`48.96`）** | **`464 kB`** | **`9 / 83`** |

### ポップオーバー表示時 CPU と `libcosmic` `Autosize` の率直な分析
1. **詳細タブおよび概要にわたる選択的キャッシュの大幅な効果：** 1 Hz ティックごとの無条件な `clear_all()` を量子化したアクティブタブの `TabChartCaches` 無効化に置き換え、`OverviewChartCaches` を `TabId::Overview` のみに限定し、コア別グリッドの塗りつぶしをバッチ化し、平坦なスパークライン区間を統合したことで、ライブ CPU を **ディスクで `-46.4%`（`1.25% → 0.67%`）**、**GPU で `-31.6%`（`1.58% → 1.08%`）**、**電源で `-30.1%`（`0.83% → 0.58%`）**、**メモリで `-13.0%`（`1.92% → 1.67%`）**、**概要で `-11.8%`（`2.87% → 2.53%`、UI スレッド `-22.5%`）**、**センサーで `-6.8%`（`2.50% → 2.33%`）** 削減しました。また、ライブのスペースバジェットビジュアライザーを追加したにもかかわらず、**設定スタジオは `0.60%` のまま横ばい** を維持しています。
2. **アイドル時の `Autosize` 暴走再描画ループゼロ：** `libcosmic@3479b2fd` では `popup_container()` がポップオーバーを `Autosize`（`src/widget/autosize.rs`）でラップしており、`iced/winit/src/lib.rs:1423–1467` がアクティブウィンドウの更新パスのたびに `Event::Wayland(RequestResize)` を挿入して `requested_size.cast::<u32>()` と物理サーフェス寸法を比較します。概要のライブテレメトリを一時停止するとメイン UI スレッドは `2.07%` から **`0.25%`**（`12.0 s` で 3 ティック）まで低下し、Pulse の固定 `440 px` レイアウト（`POPUP_TARGET_WIDTH`）が configure／resize のフィードバックループを引き起こさないことが確認されました。
3. **残る `~2.1%` のライブ概要 UI コストの内訳：** パネルアプレット内で Vulkan／Mesa の GPU コンテキスト RSS が `~150–300 MiB` 増えるのを避けるため、Pulse は意図的に `wgpu` を無効にしています。そのため、`1 Hz` のテレメトリ更新のたびに論理 `440×~750`（200% HiDPI で物理 `880×~1500`）の半透明 Frosted Glass Bento ダッシュボードを `iced_tiny_skia` で CPU ラスタライズし、1 回の `Autosize` レイアウトパスを実行して `softbuffer` SHM で転送します。`libcosmic` はユーザーが実際に確認している間だけポップオーバーを維持するため、ポップオーバーを閉じた瞬間にデスクトップ全体への負荷は **`0.083%–0.108%`** に戻ります。
4. **アクティブタブのリソース制御がエンドツーエンドで機能：** 概要／CPU／センサー（`114` FD）から GPU、ディスク、メモリ、通信、電源、または設定へ切り替えると、24 本の `coretemp` `AllCores` FD が即座に解放され（`114 → 90` FD）、`/proc/[pid]/stat`（`TOP_PROCS`）をスキャンしないタブでは `pulse-poller` が `0.08%` まで低下します。

---

## 9. 11 言語の国際化と `DeviceCapabilities` のリリースフットプリント

1 言語ベースライン（`86c0533`）の後、Pulse は **`Cargo.lock` の依存関係変更ゼロ**（Flatpak `cargo-sources.json` に変更なし）のまま、v0.1.0 の最終 2 マイルストーンを完了しました：

1. **Wave-1 11 言語ローカライズ（`cf39170` / `176def4`）：** 完全な LTR Fluent カタログ 10 言語分（`de`、`es`、`fr`、`pt-BR`、`ru`、`zh-Hans`、`pl`、`it`、`ja`、`ko`；埋め込み合計 `14,036` キー／各言語 `1,276` キーの時点マイルストーン）、ローカライズ済み `.desktop` メタデータ、および 440 px ライブ表示監査の微調整を追加。
2. **デバイス横断 `DeviceCapabilities` 堅牢化と 11 言語 AppStream メタ情報（`5505ec6`..`1e0aec7`）：** syscall ゼロの `DeviceCapabilities` モデリング、可視性を考慮したトップバーバジェット計算（`fit_top_bar_to_budget_with_visibility`）、Zswap／デュアルバッテリー／DRM／ARM64 コレクターの堅牢化、`センサー` タブへの改名、`省電力`（`Power Saver`）および `ソフトウェア表示`（`Software Display`）の適応状態、11 言語対応 `metainfo.xml`、および各言語あたり純増 `+23` の Fluent キー（**検証済み合計 `14,289` キー；各言語 `1,299` キー**）を追加。

### リリースバイナリおよび `.deb` フットプリントの推移

| 指標 | 1 言語ベースライン（`86c0533`） | Wave-1 11 言語（`1,276` キー／言語） | 最終 v0.1.0（`1,299` キー／言語、`1e0aec7`） | 1 言語ベースライン比の差分 |
| :--- | :---: | :---: | :---: | :---: |
| **ストリップ済みバイナリ（`target/release/cosmic-ext-applet-pulse`）** | `21,491,552` B（`20.50 MiB`） | `22,297,312` B（`21.26 MiB`） | **`22,417,632` B（`21.38 MiB`）** | **`+926,080` B（`+904.38 KiB`、`+4.31%`）** |
| **ELF `text`（`size`、`.rodata` 含む）** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B（`+4.42%`） |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B（`0xf4e2c9`） / `.rodata = 3,856,540` B（`0x3ad89c`）** | 埋め込み FTL カタログは `.rodata` に配置 |
| **ELF `data` / `bss`（`size`）** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **バイナリ SHA-256** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | 検証済み（`just build-release`） |
| **ネイティブ `.deb`（`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`）** | `6,370,004` B（`6.07 MiB`） | `6,489,756` B（`6.19 MiB`） | **`6,537,296` B（`6.23 MiB`）** | **`+167,292` B（`+163.37 KiB`、`+2.63%`）** |
| **動的共有ライブラリ（`ldd`）** | `libxkbcommon.so.0`、`libgcc_s.so.1`、`libm.so.6`、`libc.so.6` | 同一 | **同一（`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`）** | 新規依存ゼロ |

> **`DeviceCapabilities` 導入後の増分コスト：** Wave-1 の 11 言語ビルド（バイナリ `22,297,312` B／`.deb` `6,489,756` B）と比較して、デバイス横断 `DeviceCapabilities` エンジン、堅牢化コレクター、適応型 UI 状態、11 言語にわたる `+253` Fluent キー（`14,036 → 14,289`）、および 11 言語 AppStream `metainfo.xml` の追加による増分は、ストリップ済みリリースバイナリでわずか **`+120,320` B（`+117.50 KiB`、`+0.54%`）**、圧縮 `.deb` パッケージで **`+47,540` B（`+46.43 KiB`、`+0.73%`）** にとどまりました。

### 非英語ロケールでの閉止時ライブアイドルスポットチェック（`de_DE.UTF-8`、コールドスタート、25 秒完全閉止）

同じ Bonobo WS 上の `cosmic-panel` 内でライブ計測（`PID 1881378`、`LANGUAGE=LANG=de_DE.UTF-8`、Active-D0 RTX 5090 を含むデフォルト `PerformancePro` 設定、`25 s` 完全閉止）：

| 指標 | ライブ `de_DE.UTF-8`（`PID 1881378`） | 1 言語 Active-D0 ベースライン（ケース B） | 差分 |
| :--- | :---: | :---: | :---: |
| **GPU 状態** | Active-D0 RTX 5090（`0000:02:00.0`、`active`/`on`、11 マップ） | Active-D0 RTX 5090（11 マップ） | 同一 |
| **VmRSS** | **`52,292 kB`（`51.07 MiB`）** | `50,424 kB`（`49.24 MiB`） | `+1,868 kB`（`+1.82 MiB`） |
| **PSS** | **`47,805 kB`（`46.68 MiB`）** | `45,856 kB`（`44.78 MiB`） | `+1,949 kB`（`+1.90 MiB`） |
| **RssAnon** | **`23,572 kB`（`23.02 MiB`）** | `22,728 kB`（`22.20 MiB`） | **`+844 kB`（`+0.82 MiB`）** |
| **RssFile** | `28,256 kB`（`27.59 MiB`） | `27,232 kB`（`26.59 MiB`） | `+1,024 kB`（`+1.00 MiB`） |
| **RssShmem** | **`464 kB`（`0.45 MiB`）** | `464 kB`（`0.45 MiB`） | **`0 kB`** |
| **スレッド／オープン FD** | **`9` スレッド／`74` FD** | `9` スレッド／`74` FD | **`0` / `0`** |

> **単一ロケールヒープの確認：** **`+844 kB`** という控えめな `RssAnon` 差分は、`LANGUAGE_LOADER` が埋め込まれた全 11 カタログではなく、アクティブな 1 つの非英語 Fluent バンドルと英語フォールバックだけをヒープに解析して保持していることを裏付けています。`cosmic-panel` 内での `de`、`ru`、`zh-Hans`、`ja` のライブ視覚監査（パネル PID `3710690` 不変、ポップアップログエラー `0`、`cf39170` および `176def4` 後に 12/12 ビューを検証）でも、440 px における見切れや折り返しがゼロであることを確認しました。

---

## 10. 再現可能な監査コマンド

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

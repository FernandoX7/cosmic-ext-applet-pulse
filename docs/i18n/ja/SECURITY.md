# セキュリティポリシー

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <strong>日本語</strong> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## サポート対象バージョン

| バージョン | サポート |
| :--- | :--- |
| `0.1.x` | はい |

セキュリティ修正は現行のマイナーリリース系列にバックポートされ、GitHub Releases（`.deb`）および `pop-os/cosmic-flatpak`（COSMIC Store）を通じて配布されます。

---

## セキュリティアーキテクチャと脅威モデル

Pulse は、Pop!_OS COSMIC™ デスクトップ向けの **最小権限・厳格な読み取り専用** ハードウェアテレメトリアプレットとして、ゼロから設計されています。

### 中核となるセキュリティ不変条件

1. **厳格な読み取り専用ハードウェアテレメトリ（書き込みゼロ・権限昇格ゼロ）：**
   - Pulse が読み取るのは、非特権の標準 Linux カーネル疑似ファイルシステム（`/proc/*`、`/sys/class/*`、`/sys/devices/*`、`/sys/bus/pci/devices/*`）、動的にロードする `libnvidia-ml.so.1`（GPU がすでに PCI D0 でアクティブな場合のみ。D3cold の GPU を起こすことはありません）、および読み取り専用の D-Bus プロパティ／シグナルだけです。
   - Pulse は `root`、`sudo`、Polkit 認証、`CAP_SYS_RAWIO`、あるいは `/sys` やハードウェア制御ノードへの書き込みアクセスを **一切** 要求しません（ファンカーブの変更、電圧調整、オーバークロック、電源プロファイルの書き込みは行いません）。

2. **テレメトリ用サブプロセスゼロ：**
   - Pulse はテレメトリ収集のためにシェルや外部 CLI ツール（`nvidia-smi`、`sensors`、`smartctl`、`ip`、`iw`、`df`、`ps`、`lscpu`）を **一切** 起動しません。すべての解析は、メモリ安全な Rust によってカーネルファイル、FD（`pread64`）、NVML C バインディング、Tokio 専用の `zbus 6` D-Bus 呼び出しを直接用いて実装されています。

3. **範囲が限定され、サニタイズされたユーザー起点のシステムモニター起動：**
   - Pulse が外部プロセスを起動する唯一の経路は、ポップオーバーのフッターにある **システムモニターを開く** ボタンをユーザーがクリックした場合です（デフォルト：`cosmic-monitor`、`system_monitor_command` でユーザーが設定可能）。
   - コマンド文字列に NUL 文字や改行が含まれている場合は拒否され、シェルを介さずに `execve` で直接実行されます（ASCII 空白で分割して argv にします）。
   - Flatpak 内では、XDG Wayland アクティベーショントークン（`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`）を引き継いだうえで `flatpak-spawn --host` を使って起動します。子プロセスは Linux の `pidfd_open` と Tokio の `AsyncFd`（`epoll`）によって非同期に回収されるため、ゾンビプロセスも追加の OS スレッドも発生しません。

4. **最小権限のデスクトップエントリ（`X-HostWaylandDisplay` なし）：**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` には `X-HostWaylandDisplay` を一切記述しておらず、特権的な Wayland コンポジターディスプレイへのエスケープを防いでいます。

5. **最小限の Flatpak サンドボックス権限（CI で強制）：**
   - Flatpak マニフェスト（`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`）は厳格にオフラインでビルドされ（`CARGO_NET_OFFLINE=true`、`cargo --offline fetch/build --locked`）、ライセンス表記を `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` にインストールし、すべてのコミットで `scripts/check-flatpak-sources.py`（`just check-flatpak-sources`）により監査されます。
   - Pulse は `--device=all`、`--filesystem=host`、`--filesystem=home`、`--filesystem=/sys/*`、`--socket=x11`、`--socket=fallback-x11`、`--talk-name=org.freedesktop.Notifications`、および未使用の `--system-talk-name=org.freedesktop.UPower` を明示的に禁止しています。
   - デスクトップアラート通知はまず追加権限不要の XDG Portal インターフェース（`org.freedesktop.portal.Notification`）を使用し、ポータルのないネイティブインストール環境でのみ `org.freedesktop.Notifications` にフォールバックします。

   **Flatpak `finish-args` 完全一覧（マニフェストと 100% 一致）：**

   | フラグ | 範囲 | 厳格な読み取り専用である根拠 |
   | :--- | :--- | :--- |
   | `--share=ipc` | サンドボックス IPC | コンポジターとの Wayland 共有メモリ（`softbuffer` / SHM）によるサーフェス転送。 |
   | `--share=network` | ホストのネットワーク名前空間 | ホストの Linux ネットワーク名前空間を参照し、`/proc/net/dev` でホストの物理・仮想・VPN NIC のバイト／パケットカウンタを取得するためだけに必要です（これがないと bubblewrap がプロセスをループバックのみの名前空間に隔離します）。**Pulse は外向きソケットを一切開かず、ネットワークリクエスト、アナリティクス、更新確認も一切行いません。** |
   | `--socket=wayland` | ディスプレイ | ネイティブ COSMIC Wayland パネルと Frosted Glass ポップオーバーの描画（X11 フォールバックなし）。 |
   | `--device=dri` | GPU ノード | 読み取り専用の DRM sysfs／GPU テレメトリと Wayland バッファへのアクセス（`--device=all` は決して使いません）。 |
   | `--filesystem=xdg-config/cosmic:ro` | COSMIC 設定 | COSMIC デスクトップのライト／ダーク／ハイコントラストテーマ、アクセントカラー、パネルレイアウトを読み取り専用で追跡。 |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Pulse 設定 | Pulse 自身の `cosmic-config` v1 RON 設定の永続化だけに範囲を限定。 |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | セッション D-Bus | COSMIC デスクトップ設定とテーマのライブ連携。 |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | セッション D-Bus | COSMIC 設定デーモンのサブサービスとのライブ連携。 |
   | `--talk-name=org.freedesktop.Flatpak` | セッション D-Bus | ユーザーのクリックによる `flatpak-spawn --host` 経由の COSMIC システムモニター（`cosmic-monitor`）起動。 |
   | `--system-talk-name=org.freedesktop.UDisks2` | システム D-Bus | 読み取り専用の NVMe／ATA SMART 健全性情報とドライブ容量のフォールバック（60 秒 TTL キャッシュ）。 |
   | `--system-talk-name=com.system76.PowerDaemon` | システム D-Bus | Pop!_OS のアクティブな電源プロファイル、切り替え可能なグラフィックスモード、充電しきい値を読み取り専用で取得。 |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | システム D-Bus | 標準の電源プロファイル照会と `ActiveProfile` シグナル更新を読み取り専用で取得。 |
   | `--system-talk-name=net.hadess.PowerProfiles` | システム D-Bus | 旧来の `power-profiles-daemon` を使用するシステム向けの読み取り専用フォールバック。 |
   | `--system-talk-name=org.freedesktop.NetworkManager` | システム D-Bus | 接続中の Wi-Fi SSID、電波強度、ネゴシエートされたビットレートのメタデータを読み取り専用で取得。 |

6. **信頼できない入力に対する堅牢化：**
   - インポートされる RON／JSON テーマバンドルには、厳格な `64 KiB` のサイズ上限（`MAX_THEME_BUNDLE_BYTES`）、明示的なスキーマバージョン検証、コード実行を一切伴わない純粋で安全な解析が適用されます。
   - 破損した、または途中で切れた `cosmic-config` v1 RON ファイルは、パニックすることなく検証済みのデフォルト値へ確実にフォールバックします。
   - 依存関係のサプライチェーンは、CI 上で `cargo-deny`（`advisories`、`licenses`、`sources`）により継続的に監査されています。

### 対象範囲外／既知のプラットフォーム上の制約

- Flatpak 内では、ホストの PID 名前空間が隔離されるため、`/proc/<pid>` の調査やホストのマウントの参照はサンドボックス内に限定されます。Pulse は広範な `--filesystem=host` や `--talk-name` によるエスケープを要求する代わりに、明示的なインライン通知バナーを表示し、COSMIC システムモニターまたはネイティブ `.deb` パッケージの利用を案内します。
- ローカルのハードウェアテレメトリ値（CPU 負荷、RAM 統計、温度、NIC のバイトカウンタ、NetworkManager の読み取りアクセスが許可されている場合の Wi-Fi SSID）は、ローカルユーザーのデスクトップセッション上にのみ表示されます。Pulse はネットワーク経由のテレメトリ送信、アナリティクス、更新確認のための外部通信を一切行いません。

---

## 脆弱性の報告

**セキュリティ脆弱性を公開の GitHub Issues やプルリクエストで報告しないでください。**

脆弱性の疑いがある場合は、正規リポジトリの **GitHub Security Advisories** を使って非公開で報告してください：

- **非公開報告用 URL：** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

可能であれば、以下の情報を含めてください：

- 影響を受けるバージョン（例：`v0.1.0`）とインストール方法（Flatpak、`.deb`、またはソースビルド）。
- 脆弱性とそのセキュリティ上の影響の明確な説明（例：権限境界の回避、サンドボックスエスケープ、コマンドインジェクション、パーサーのクラッシュ／DoS、依存関係のアドバイザリ）。
- 最小限の再現手順、または概念実証となる入力（不正な形式の RON／JSON バンドルや sysfs フィクスチャなど）。

### 対応 SLA

- **受領確認：** 報告の受領から **72 時間** 以内。
- **トリアージと深刻度評価：** **7 日** 以内。
- **修正と協調的開示：** Critical／High の問題は **14〜30 日** 以内のパッチリリースを優先し、公開アドバイザリの発行前に報告者と調整します。匿名を希望されない限り、アドバイザリと `CHANGELOG.md` に謝辞を記載します。

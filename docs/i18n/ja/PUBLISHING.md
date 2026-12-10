# Pulse（`cosmic-ext-applet-pulse`）の公開手順

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <strong>日本語</strong> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

このガイドは、GitHub、COSMIC Store／`pop-os/cosmic-flatpak`、および COSMIC Orbit にわたって **Pulse** の永続的なアイデンティティを維持しながら、`v0.1.0` および今後のリリースを公開するための正規リリースチェックリストです。

## 正規アイデンティティ（変更不可）

| 項目 | 永続値 |
| :--- | :--- |
| **表示名** | `Pulse`（決して `COSMIC Pulse` にしない） |
| **概要** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **パッケージとバイナリ** | `cosmic-ext-applet-pulse` |
| **アプリ ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **正規リポジトリ** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **ライセンス** | `GPL-3.0-only`（`crates/cosmic-ext-applet-pulse`）、`MPL-2.0`（`crates/pulse-telemetry`、`crates/pulse-config`） |

> [!IMPORTANT]
> **アプリ ID の永続性：** 将来 GitHub リポジトリが別のユーザーや組織へ移管されることがあっても、`APP_ID` は **必ず** `io.github.fernandox7.CosmicExtAppletPulse` のまま維持しなければなりません。アプリ ID を変更すると、既存ユーザーの `cosmic-config` 状態（`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`）、Flatpak のアップグレード経路、AppStream の履歴、および COSMIC パネルのアプレット登録が破損します。

---

## リリース前検証

ステップ 1 を開始する前に、`main` がクリーンであり、すべての自動ゲートがローカルで合格することを確認してください：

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

`packaging/flatpak/cargo-sources.json` が再生成され、最終リリースの `Cargo.lock` と 100% 同期していることを確認します：

```bash
just flatpak-sources
just check-flatpak-sources
```

任意で、オフラインのディストリビューション向けベンダービルドを検証し、マニフェストと AppStream メタデータに対して `flatpak-builder-lint` を実行します（`"commit"` をピン留めする前に出力される Flathub 固有の想定メッセージについては、ステップ 2 の注記を参照してください）：

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

`CHANGELOG.md` と `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` のバージョン（`0.1.0`）およびリリース日（`2026-12-10`）が一致していることを確認してください。

---

## ステップ 1：`v0.1.0` のタグ付けと GitHub Release + `.deb` アーティファクトの公開

1. ローカルの `main` ブランチにマージ済みのリリースコミットがすべて含まれており、作業ツリーがクリーンであることを確認します：

   ```bash
   git checkout main
   git status
   ```

2. `v0.1.0` 用の注釈付き（または GPG／SSH 署名付き）リリースタグを作成し、`main` とタグを `https://github.com/FernandoX7/cosmic-ext-applet-pulse` へプッシュします：

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. リリース用 `.deb` パッケージをビルドし、`SHA256SUMS` を生成します：

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. `FernandoX7/cosmic-ext-applet-pulse` で `v0.1.0` の GitHub Release を公開します：
   - タイトル：`Pulse v0.1.0`
   - リリースノート：[`CHANGELOG.md`](./CHANGELOG.md) の `0.1.0` セクションをコピーし、`.deb` および Flatpak のクイックインストールコマンドを含めます。
   - `dist/` の両方のファイルを添付します：
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   または GitHub CLI を使用する場合：

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. ステップ 2 で使用するため、`v0.1.0` の正確な git コミットハッシュを記録します：

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## ステップ 2：`pop-os/cosmic-flatpak`（`master`）への Flatpak マニフェスト PR 提出

COSMIC Store は `pop-os/cosmic-flatpak` リポジトリを通じてコミュニティ製 COSMIC アプレットを配布しています。

> [!CAUTION]
> **手動 PR ポリシー（`pop-os/cosmic-flatpak`）：**
> `pop-os/cosmic-flatpak` の厳格なプルリクエストポリシーに従い、**Fernando 本人が PR の説明文を作成し、PR テンプレートのチェックリストを記入し、DCO 署名付き（`git commit -s`）コミットを手動で作成しなければなりません**。PR の説明文、コメント、コミットメッセージに LLM／AI 生成テキストを **使用しないでください**。`pop-os/cosmic-flatpak` では以下の証明が必要です：
> 1. **Developer Certificate of Origin（DCO）** への準拠（`git commit -s` による `Signed-off-by:` トレーラー）。
> 2. **System76 COSMIC™ 商標ポリシー** への準拠（表示名 `Pulse`、コミュニティ用 `cosmic-ext-` バイナリ名、適切な帰属表記）。
> 3. `.github/PULL_REQUEST_TEMPLATE.md` 内のすべてのチェックボックスの記入（未完了のチェックリストは自動的にクローズされます）。
> 4. アプリ自身のソースおよびマニフェストを除く、PR 説明文／コメントにおける LLM／AI 生成コンテンツのゼロ化。

1. `https://github.com/pop-os/cosmic-flatpak` をフォークし、`master` からブランチを作成します：

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Pulse の Flatpak マニフェストとオフライン Cargo ソースを、`pop-os/cosmic-flatpak` が期待する `app/<app-id>/` ディレクトリ構成にコピーします：

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` 内で `"tag": "v0.1.0"` と並べてステップ 1 の正確なリリースコミット SHA をピン留めし、マニフェストのソースが不変かつ再現可能になるようにします：

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   `just check-flatpak-sources` で検証されるマニフェストの堅牢化不変条件を再確認します：
   - 公式 `$schema`（`flatpak-manifest.schema.json`）、`CARGO_NET_OFFLINE: "true"`、`cargo --offline fetch --manifest-path Cargo.toml --locked --verbose`、`cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`。
   - `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` へのライセンスファイルのインストール（`LICENSE-GPL-3.0`、`LICENSE-MPL-2.0`、`NOTICE`）。
   - 最小権限の `finish-args`（`--device=dri` のみ、`--filesystem=xdg-config/cosmic:ro` + Pulse `:create`、`/proc/net/dev` によるホスト NIC 参照のみを目的とした `--share=network`、`--filesystem=/sys/*` および `--filesystem=host` なし、`--socket=x11` なし、`org.freedesktop.Notifications` なし、未使用の `org.freedesktop.UPower` なし）。

4. マニフェスト、AppStream メタ情報、および（ローカルでの `flatpak-builder` テストビルド後に）ビルドディレクトリまたはエクスポートした OSTree リポジトリに対して、`flatpak-builder-lint` をローカルで実行します：

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **`flatpak-builder-lint` における Flathub 固有の想定メッセージ：** `appstream` は終了コード `0` で完了します（camelCase のアプリ ID に対する `pedantic: 1`）。`flatpak-builder-lint` は本来 Flathub 向けのリンターであるため、`manifest` では `"tag"` と並べて `"commit"` をピン留めすることが求められ（これにより `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag` は解消されます）、COSMIC Store（`pop-os/cosmic-flatpak`）では意図的である Flathub 固有の項目が引き続き報告されます：`appid-url-not-reachable`（`cosmic-ext-applet-pulse` ではなくハイフンなしの `github.com/fernandox7/cosmicextappletpulse` を検査するため）、`finish-args-only-wayland`（COSMIC は Wayland 専用のため）、および `finish-args-flatpak-spawn-access`（ユーザーがクリックしてシステムモニターを起動するためだけの `--talk-name=org.freedesktop.Flatpak`）。

5. DCO サインオフ（`-s`）を付けてコミットし、フォークのブランチをプッシュします：

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. `pop-os/cosmic-flatpak` の **`master`** ブランチに対してプルリクエストを作成し、`.github/PULL_REQUEST_TEMPLATE.md` のすべてのチェックボックスを自分の言葉で記入して、CI ビルドチェック（`x86_64` および `aarch64` 上での `flatpak-builder`）を確認します。

---

## ステップ 3：COSMIC Orbit（`orbit.system76.com/contribute/`）へのカタログエントリ提出

1. まず `main` が GitHub へプッシュされていること（ステップ 1）と、フルカラーアイコンの raw URL が HTTP `200` で解決することを確認します：

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/) で最新のコントリビューション手順を確認します。

3. `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` をフォークし、`packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` にある Pulse のカタログエントリを `data/submissions/` 配下に追加します：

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

4. `cosmic-ext-orbit/cosmic-ext-orbit.github.io` でプルリクエストを作成し、`v0.1.0` の GitHub リリースとステップ 2 の `pop-os/cosmic-flatpak` PR へのリンクを記載します。

---

## ステップ 4：`cosmic-ext-orbit` コミュニティ組織への参加

1. Pop!_OS Mattermost の `#cosmic-utils` チャンネルで **Pulse** を紹介します：
   - チャンネル：[https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Pulse の簡潔な概要（ネイティブ `libcosmic` 26.04+ ハードウェアテレメトリ＆センサーモニター、厳格な読み取り専用、RTD3 セーフな NVML、実測の閉じた状態のアイドルバジェット）、スクリーンショット、GitHub リポジトリ URL（`https://github.com/FernandoX7/cosmic-ext-applet-pulse`）、および `pop-os/cosmic-flatpak` と COSMIC Orbit の PR へのリンクを共有します。

2. **Eduardo Flores**（[https://edfloreshz.dev/](https://edfloreshz.dev/)）に連絡し、`cosmic-ext-orbit` コミュニティ GitHub 組織へコントリビューター／メンテナーとして参加する意思を伝えます。

3. **`FernandoX7` 配下での正規ホスティングを維持する：**
   - Pulse は引き続き `https://github.com/FernandoX7/cosmic-ext-applet-pulse` を正規リポジトリとしてホストします。
   - 将来、リポジトリが `cosmic-ext-orbit` や別の GitHub 組織へ移管されることがあっても、既存ユーザーの `cosmic-config` 設定、COSMIC パネルのアプレット、および Flatpak アップデートが決して破損しないよう、`pulse-config`、`.desktop`、`metainfo.xml`、アイコン、Flatpak マニフェストのすべてにおいて **`APP_ID` は必ず `io.github.fernandox7.CosmicExtAppletPulse` のまま維持しなければなりません**。

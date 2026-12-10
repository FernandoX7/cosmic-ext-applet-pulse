# Pulse (`cosmic-ext-applet-pulse`) 게시 가이드

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <strong>한국어</strong> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

이 가이드는 GitHub, COSMIC Store / `pop-os/cosmic-flatpak`, COSMIC Orbit 전반에 걸쳐 영구 정체성을 유지하면서 **Pulse**(`v0.1.0` 및 향후 릴리스)를 게시하기 위한 기준 출시 체크리스트입니다.

## 기준 정체성 (변경 금지)

| 필드 | 영구 값 |
| :--- | :--- |
| **표시 이름** | `Pulse` (`COSMIC Pulse` 절대 금지) |
| **요약** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **패키지 및 바이너리** | `cosmic-ext-applet-pulse` |
| **앱 ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **기준 저장소** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **라이선스** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **앱 ID 영구성:** 향후 GitHub 저장소가 다른 사용자나 조직으로 이전되더라도 `APP_ID`는 **반드시** `io.github.fernandox7.CosmicExtAppletPulse`를 유지해야 합니다. 앱 ID를 변경하면 기존 사용자의 `cosmic-config` 상태(`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), Flatpak 업그레이드 경로, AppStream 기록, COSMIC 패널 애플릿 항목이 모두 깨집니다.

---

## 릴리스 전 검증

1단계를 시작하기 전에 `main` 브랜치가 깨끗하고 모든 자동화 게이트가 로컬에서 통과하는지 확인하세요.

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

`packaging/flatpak/cargo-sources.json`이 재생성되어 최종 릴리스 `Cargo.lock`과 100% 동기화되었는지 확인하세요.

```bash
just flatpak-sources
just check-flatpak-sources
```

선택적으로 오프라인 배포판 벤더 빌드를 검증하고 매니페스트 및 AppStream 메타데이터에 대해 `flatpak-builder-lint`를 실행할 수 있습니다(`"commit"`을 고정하기 전에 예상되는 Flathub 전용 `manifest` 메시지는 2단계 참고를 확인하세요).

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

`CHANGELOG.md`와 `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml`의 버전(`0.1.0`)과 릴리스 날짜(`2026-12-10`)가 일치하는지 확인하세요.

---

## 1단계: `v0.1.0` 태그 지정 및 GitHub Release + `.deb` 아티팩트 게시

1. 로컬 `main` 브랜치에 병합된 모든 릴리스 커밋이 포함되어 있고 작업 트리가 깨끗한지 확인하세요.

   ```bash
   git checkout main
   git status
   ```

2. `v0.1.0`용 주석 달린(또는 GPG/SSH 서명된) 릴리스 태그를 생성하고 `main`과 태그를 `https://github.com/FernandoX7/cosmic-ext-applet-pulse`에 푸시하세요.

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. 릴리스 `.deb` 패키지를 빌드하고 `SHA256SUMS`를 생성하세요.

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. `FernandoX7/cosmic-ext-applet-pulse`에 `v0.1.0` GitHub Release를 게시하세요.
   - 제목: `Pulse v0.1.0`
   - 릴리스 노트: [`CHANGELOG.md`](./CHANGELOG.md)의 `0.1.0` 섹션을 복사하고 `.deb` 및 Flatpak 빠른 설치 명령을 포함하세요.
   - `dist/`의 두 파일을 모두 첨부하세요.
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   또는 GitHub CLI를 사용할 수 있습니다.

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. 2단계에서 사용할 정확한 `v0.1.0` git 커밋 해시를 기록해 두세요.

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## 2단계: `pop-os/cosmic-flatpak` (`master`)에 Flatpak 매니페스트 PR 제출

COSMIC Store는 `pop-os/cosmic-flatpak` 저장소를 통해 커뮤니티 COSMIC 애플릿을 배포합니다.

> [!CAUTION]
> **수동 PR 정책 (`pop-os/cosmic-flatpak`):**
> `pop-os/cosmic-flatpak`의 엄격한 풀 리퀘스트 정책에 따라 **Fernando가 반드시 직접 수동으로 PR 설명을 작성하고, PR 템플릿 체크리스트를 완료하고, DCO 서명(`git commit -s`) 커밋을 작성해야 합니다**. PR 설명, 댓글 또는 커밋 메시지에 LLM/AI 생성 텍스트를 **사용하지 마세요**. `pop-os/cosmic-flatpak`은 다음 사항에 대한 증명을 요구합니다.
> 1. **개발자 원산지 증명서(DCO)** 준수 (`git commit -s`를 통한 `Signed-off-by:` 트레일러).
> 2. **System76 COSMIC™ 상표 정책** 준수 (표시 이름 `Pulse`, 커뮤니티 `cosmic-ext-` 바이너리 이름, 올바른 고지).
> 3. `.github/PULL_REQUEST_TEMPLATE.md`의 모든 체크박스 완료 (미완료 체크리스트는 자동으로 닫힘).
> 4. 앱 자체의 소스와 매니페스트 외에 PR 설명/댓글에 LLM/AI 생성 콘텐츠가 전혀 없음.

1. `https://github.com/pop-os/cosmic-flatpak`을 포크하고 `master`에서 브랜치를 생성하세요.

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Pulse의 Flatpak 매니페스트와 오프라인 Cargo 소스를 `pop-os/cosmic-flatpak`이 기대하는 `app/<app-id>/` 디렉터리 구조로 복사하세요.

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. 매니페스트 소스가 불변이고 재현 가능하도록 `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json`에 `"tag": "v0.1.0"`과 함께 1단계에서 얻은 정확한 릴리스 커밋 SHA를 고정하세요.

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   `just check-flatpak-sources`가 검증하는 매니페스트 강화 불변 조건을 다시 확인하세요.
   - 공식 `$schema` (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose`, `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`에 라이선스 파일 설치 (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - 최소 권한 `finish-args` (`--device=dri`만 사용, `--filesystem=xdg-config/cosmic:ro` + Pulse `:create`, `/proc/net/dev` 호스트 NIC 가시성만을 위한 `--share=network`, `--filesystem=/sys/*`나 `--filesystem=host` 없음, `--socket=x11` 없음, `org.freedesktop.Notifications` 없음, 미사용 `org.freedesktop.UPower` 없음).

4. 매니페스트, AppStream 메타정보, 그리고 (로컬 `flatpak-builder` 테스트 빌드 이후) 빌드 디렉터리 또는 내보낸 OSTree 저장소를 대상으로 로컬에서 `flatpak-builder-lint`를 실행하세요.

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **`flatpak-builder-lint`의 예상 Flathub 전용 메시지:** `appstream`은 `0`으로 종료됩니다(camelCase 앱 ID에 대한 `pedantic: 1`). `flatpak-builder-lint`는 주로 Flathub 린터이므로, `manifest`는 `"tag"`와 함께 `"commit"`을 고정하도록 요구하며(고정 시 `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`가 해소됨), COSMIC Store(`pop-os/cosmic-flatpak`)에서는 의도된 Flathub 전용 항목인 `appid-url-not-reachable`(하이픈 없는 `github.com/fernandox7/cosmicextappletpulse` 대 `cosmic-ext-applet-pulse` 검사), `finish-args-only-wayland`(COSMIC Wayland 전용), `finish-args-flatpak-spawn-access`(사용자 클릭 시스템 모니터 실행 전용 `--talk-name=org.freedesktop.Flatpak`)는 계속 보고됩니다.

5. DCO 서명(`-s`)과 함께 커밋하고 포크 브랜치를 푸시하세요.

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. `pop-os/cosmic-flatpak`의 **`master`** 브랜치를 대상으로 풀 리퀘스트를 열고, `.github/PULL_REQUEST_TEMPLATE.md`의 모든 체크박스를 직접 작성해 채운 뒤 CI 빌드 검사(`x86_64` 및 `aarch64`의 `flatpak-builder`)를 모니터링하세요.

---

## 3단계: COSMIC Orbit (`orbit.system76.com/contribute/`)에 카탈로그 항목 제출

1. 먼저 `main`이 GitHub에 푸시되었는지(1단계)와 풀컬러 원본 아이콘 URL이 HTTP `200`으로 응답하는지 확인하세요.

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/)에서 최신 기여 안내를 확인하세요.

3. `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io`를 포크하고 `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json`의 Pulse 카탈로그 항목을 `data/submissions/` 아래에 추가하세요.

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

4. `v0.1.0` GitHub 릴리스와 2단계의 `pop-os/cosmic-flatpak` PR 링크를 포함하여 `cosmic-ext-orbit/cosmic-ext-orbit.github.io`에 풀 리퀘스트를 여세요.

---

## 4단계: `cosmic-ext-orbit` 커뮤니티 조직 참여

1. Pop!_OS Mattermost `#cosmic-utils` 채널에 **Pulse**를 소개하세요.
   - 채널: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Pulse의 간단한 개요(Pop!_OS COSMIC 26.04+ 네이티브 `libcosmic` 하드웨어 텔레메트리 및 센서 모니터, 엄격한 읽기 전용, RTD3 안전 NVML, 실측 닫힘 유휴 예산), 스크린샷, GitHub 저장소 URL(`https://github.com/FernandoX7/cosmic-ext-applet-pulse`), 그리고 `pop-os/cosmic-flatpak` 및 COSMIC Orbit PR 링크를 공유하세요.

2. **Eduardo Flores**([https://edfloreshz.dev/](https://edfloreshz.dev/))에게 연락하여 `cosmic-ext-orbit` 커뮤니티 GitHub 조직에 기여자/메인테이너로 참여할 의사를 전하세요.

3. **`FernandoX7` 아래에 기준 호스팅 유지:**
   - Pulse의 기준 호스팅을 계속 `https://github.com/FernandoX7/cosmic-ext-applet-pulse`로 유지하세요.
   - 향후 저장소가 `cosmic-ext-orbit`이나 다른 GitHub 조직으로 이전되더라도 기존 사용자의 `cosmic-config` 설정, COSMIC 패널 애플릿, Flatpak 업데이트가 절대 깨지지 않도록 `pulse-config`, `.desktop`, `metainfo.xml`, 아이콘, Flatpak 매니페스트 전반에서 **`APP_ID`는 반드시 `io.github.fernandox7.CosmicExtAppletPulse`를 유지해야 합니다**.

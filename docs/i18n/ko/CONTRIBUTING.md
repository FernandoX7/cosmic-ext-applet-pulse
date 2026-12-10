# Pulse (`cosmic-ext-applet-pulse`) 기여 안내

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <strong>한국어</strong> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

COSMIC™ 데스크톱(Pop!_OS 26.04+ 전용)을 위한 엄격한 읽기 전용 하드웨어 텔레메트리 및 센서 모니터 애플릿인 **Pulse**에 기여해 주셔서 감사합니다.

---

## 사전 요구 사항

- **대상 OS / 데스크톱:** Pop!_OS COSMIC 26.04+ (Wayland 네이티브 `cosmic-panel`; GNOME, GTK 또는 X11 폴백 없음).
- **Rust 툴체인:** `rustfmt`와 `clippy`가 포함된 안정 버전 Rust `>= 1.93` (`edition = "2024"`, `resolver = "3"`).
- **시스템 빌드 라이브러리 (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **권장 개발 도구:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, `.deb` 빌드용 선택 사항)
  - `x86_64`에서 더 빠른 링크를 위한 선택 사항: `clang`과 `mold`를 설치하면 `.cargo/config.toml`에 하드코딩하지 않아도 `justfile`이 로컬에서 자동으로 감지합니다.

---

## 워크스페이스 아키텍처 및 크레이트 경계

Pulse는 텔레메트리와 구성 로직이 GUI 툴킷과 완전히 분리되도록 엄격한 크레이트 격리를 강제합니다.

| 크레이트 | 라이선스 | 책임 및 의존성 경계 |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | 8개 도메인(CPU, 메모리/ZRAM, `hwmon`, NVIDIA RTD3 게이트 NVML, Intel/AMD DRM, 저장소/SMART, 네트워크/Wi-Fi, 전원/배터리)에 걸친 헤드리스, 엄격한 읽기 전용 Linux 하드웨어 텔레메트리. `libcosmic`, `iced`, `wgpu`, `sysinfo` 또는 `regex` 의존성 **없음**. 선택적 `dbus` 기능은 Tokio 전용 `zbus 6`를 사용합니다. |
| `crates/pulse-config` | `MPL-2.0` | 버전이 지정된 `cosmic-config` v1 (RON) 스키마, 3계층 RGBA/WCAG 2.1 테마 엔진(13개 추천 팔레트 + RON/JSON 테마 번들), syscall 없는 `DeviceCapabilities` 모델, 가시성 인식 `TopBarFitPlan` 공간 예산/폴링 계획기. `cosmic-config`(`macro`), `serde`, `ron`, `pulse-telemetry`에**만** 의존합니다. GUI/`libcosmic`/`iced` 의존성 **없음**. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | 경량 COSMIC 패널 애플릿 바이너리(`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): `pulse-poller` OS 스레드, 흔들림 없는 상단 바 항목, 440 px Frosted-Glass Bento 개요, 7개 심층 진단 탭, 인라인 설정 및 색상 스튜디오, D-Bus 포털 알림, Fluent 현지화(`i18n/`). |

---

## 고정된 아키텍처 및 정책 불변 조건

아래 불변 조건 중 하나라도 위반하는 풀 리퀘스트는 거부됩니다.

1. **정확한 `libcosmic` 고정 및 `wgpu` 기능 금지:**
   - `libcosmic`과 `cosmic-config`는 `[workspace.dependencies]`에서 Pop!_OS 26.04 리비전 `3479b2fdd44c91d573628afd28888beefbb62ddc`에 고정되어 있습니다.
   - `libcosmic`은 `default-features = false`와 `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`를 사용합니다. `"wgpu"` 또는 `"no-wgpu"`는 **절대** 활성화하지 마세요.
2. **단일 스레드 Tokio 및 제한된 glibc 아레나:**
   - `main()`은 `cosmic::applet::run`을 호출하기 전에 `TOKIO_WORKER_THREADS="1"`(사용자가 명시적으로 재정의하지 않은 경우)과 `M_ARENA_MAX=2`를 설정하며, 팝오버가 닫힐 때 `malloc_trim(0)`을 호출합니다. 제한 없는 백그라운드 스레드 풀을 생성하지 마세요.
3. **Tokio 전용 `zbus 6`:**
   - `zbus`는 반드시 `default-features = false, features = ["tokio"]`를 유지해야 합니다. `async-io`나 `blocking`을 끌어들이지 마세요.
4. **엄격한 읽기 전용 텔레메트리 및 권한 상승 금지:**
   - 텔레메트리 수집을 위해 서브프로세스(`Command`, 셸, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`)를 **절대** 실행하지 마세요.
   - `sudo`, Polkit을 요청하거나 `/sys` 및 하드웨어 제어 노드에 쓰는 작업을 **절대** 수행하지 마세요(팬 곡선 쓰기, 오버클럭, 전원 프로필 변경 금지).
   - RTD3로 절전 중인 NVIDIA GPU를 **절대** 깨우지 마세요(`power/runtime_status != "active"`일 때 NVML을 건너뛰어야 하며, ADR 0003 유휴 백오프와 안전한 D3cold 해제 동작을 유지해야 합니다).
   - 느린 I2C/NVMe/ACPI `hwmon` 버스에는 영구 FD를 열지 마세요. `Hot`(`OwnedFd` + `pread`), `Warm`(필요 시 열기), `ColdPush`(D-Bus / TTL 캐시) 계층 구분을 깨끗하게 유지하세요.
5. **최소 권한 데스크톱 항목 및 Flatpak 권한:**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`에 `X-HostWaylandDisplay`를 **절대** 추가하지 마세요.
   - Flatpak 권한을 최소한으로 유지하세요(`--device=dri`만 사용하며 `--device=all`이나 `--filesystem=/sys/*`는 절대 사용하지 않습니다).
6. **상표 준수 (`NOTICE`):**
   - 표시 이름 `Pulse`(`COSMIC Pulse` 금지), 패키지/바이너리 접두사 `cosmic-ext-`, 요약 `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"`, 영구 `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`를 유지하세요.

---

## 클린룸 독창성 및 SPDX 헤더

- 모든 코드, 셰이더/캔버스, 아이콘, 문서는 **클린룸 독창 저작물**이어야 합니다. System76 저장소, GNOME 확장(예: Astra Monitor) 또는 서드파티 애플릿의 코드나 에셋을 복사하지 **마세요**.
- 모든 `.rs` 소스 파일은 해당하는 SPDX 식별자와 저작권 헤더로 **반드시** 시작해야 합니다.
  - `crates/cosmic-ext-applet-pulse/` 내부:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - `crates/pulse-telemetry/` 및 `crates/pulse-config/` 내부:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- 새로 추가하는 모든 서드파티 크레이트는 `deny.toml`의 GPL-3.0-only / MPL-2.0 호환 라이선스 허용 목록을 대상으로 `cargo deny check`를 통과해야 합니다.

---

## 현지화 기여 (`i18n/` 및 `docs/i18n/`)

### UI 현지화 (`i18n/`)

Pulse는 `i18n-embed`와 `rust-embed`를 통해 [Project Fluent](https://projectfluent.org/)를 사용하며, `i18n/<lang>/cosmic_ext_applet_pulse.ftl`에 11개의 Wave-1 LTR 번역 카탈로그(`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; 총 `14,289`개 키; 로캘당 `1,299`개 키)를 저장합니다.

UI 번역을 추가하거나 개선하려면:

1. `i18n/en/cosmic_ext_applet_pulse.ftl`을 `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl`로 복사하거나 `i18n/` 아래의 기존 카탈로그를 편집하세요.
2. Fluent 메시지 키, `{ $variable }` 자리 표시자, 상표/브랜드 토큰(`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`)을 원문 그대로 유지하면서 메시지 값을 번역하세요.
3. 짧은 패널 레이블, 탭 제목, 배지 레이블은 `PanelStr`(`<= 32` B), `A11yStr`(`<= 64` B) 및 `440 px` 팝오버 폭 예산을 충족하도록 간결하게 유지하세요.
4. `just check-i18n`과 `just test`를 실행하여 모든 FTL 카탈로그가 100% 키/변수 일치와 서식 오류 0건으로 깨끗하게 파싱되는지 확인하세요.

`crates/cosmic-ext-applet-pulse/src/`에 사용자에게 표시되는 새 UI 문자열을 추가할 때는 항상 `i18n/en/cosmic_ext_applet_pulse.ftl`에 키를 추가하고(11개 로캘 모두 동기화 유지), 영어 리터럴을 하드코딩하는 대신 `fl!()` 매크로를 통해 참조하세요.

### 문서 번역 (`docs/i18n/`)

기준 영어 문서는 저장소 루트(`README.md`, `CONTRIBUTING.md`, `SECURITY.md`)와 `docs/`(`PERFORMANCE.md`, `PUBLISHING.md`)에 위치합니다. 번역된 문서 미러는 영어 외 10개 Wave-1 로캘(`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`) 전체에 대해 `docs/i18n/<locale>/` 아래에 위치합니다.

문서 번역을 기여하거나 업데이트하려면:

1. 해당하는 기준 영어 파일을 권위 있는 원본(source of truth)으로 삼으세요.
2. 모든 코드 블록, 셸 명령, CLI 플래그, 실측 벤치마크 수치, Mermaid 다이어그램, 상표/브랜드 이름(`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`)을 원문 그대로 유지하세요.
3. `docs/i18n/<locale>/` 기준 상대 링크가 유효하도록 유지하세요(예: `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md`, 형제 로캘 `../<other-locale>/...` 언어 전환기 링크).
4. 집중된 DCO 서명 `docs(i18n): ...` 커밋으로 제출하세요.

---

## 검증 워크플로

풀 리퀘스트를 열기 전에 전체 검증 스위트를 실행하세요.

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

### 오프라인 패키징 및 스테이징 설치 검증

배포판 패키저와 릴리스 테스트를 위해 `justfile`은 오프라인 Cargo 벤더링(`.cargo/config.toml`을 건드리지 않고 `vendor/config.toml`이 포함된 `vendor.tar` 생성)과 `rootdir`, `DESTDIR`, `prefix`를 통한 스테이징 설치를 지원합니다.

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

아키텍처, 불변 조건, 레시피 또는 `.agents/` 정의를 수정할 때는 `AGENTS.md`(10 KB 미만 유지)와 `.agents/`만 업데이트하고 `.claude/`, `.codex/`, `.opencode/` 또는 `opencode.jsonc`를 직접 수동 편집하지 마세요. 수정 후에는 `just sync-agents && just verify-agents`를 실행하세요.

---

## 커밋 규칙 및 개발자 원산지 증명서(DCO)

1. **Conventional Commits:** 명확한 유형과 선택적 범위로 커밋 제목을 시작하세요.
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **DCO 서명 (필수):** 모든 커밋에는 Pulse의 라이선스(`GPL-3.0-only` / `MPL-2.0`) 아래 해당 저작물을 기여할 법적 권리가 있음을 증명하는 `Signed-off-by:` 트레일러가 포함되어야 합니다.

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. 풀 리퀘스트는 단일 관심사에 집중하고, 파서/구성/UI 상태 변경에 대한 단위 테스트를 포함하며, 유휴 스레드, RSS 또는 CPU 깨어남에 미치는 성능 영향을 문서화하세요.

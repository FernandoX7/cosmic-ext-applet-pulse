# 변경 로그

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> |
  <a href="../de/CHANGELOG.md">Deutsch</a> |
  <a href="../es/CHANGELOG.md">Español</a> |
  <a href="../fr/CHANGELOG.md">Français</a> |
  <a href="../it/CHANGELOG.md">Italiano</a> |
  <a href="../ja/CHANGELOG.md">日本語</a> |
  <strong>한국어</strong> |
  <a href="../pl/CHANGELOG.md">Polski</a> |
  <a href="../pt-BR/CHANGELOG.md">Português (Brasil)</a> |
  <a href="../ru/CHANGELOG.md">Русский</a> |
  <a href="../zh-Hans/CHANGELOG.md">简体中文</a>
</p>

**Pulse**(`cosmic-ext-applet-pulse`)의 모든 주요 변경 사항이 이 파일에 기록됩니다.

이 파일의 형식은 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)를 기반으로 하며, 이 프로젝트는 [유의적 버전(Semantic Versioning)](https://semver.org/spec/v2.0.0.html)을 따릅니다.

## [0.1.1] - 2026-12-10

### 수정됨
- **Flatpak 내부 바인드 마운트 필터링 (`crates/pulse-telemetry`):** Flatpak 환경에서 실행 시 앱별 `/var/{cache,config,data,tmp}` 및 사용자 홈 설정·테마 바인드 마운트(`/.config`, `/.var/app`, `/.local/share/{flatpak,fonts,icons,themes}`, `/.fonts`, `/.icons`, `/.themes`)를 `is_flatpak_internal_mount()`에서 제외하여 `/var/tmp` 같은 컨테이너 경로가 `storage.mounts`, 개요 저장소 카드, 저장소 탭, 상단 바 표시기, 디스크 알림에 노출되지 않도록 수정했습니다. 네이티브 호스트 마운트 및 Flatseal로 허용한 마운트는 그대로 유지됩니다.

## [0.1.0] - 2026-12-10

Pop!_OS COSMIC™ 26.04+ 데스크톱용으로 네이티브 개발된 엄격한 읽기 전용 하드웨어 텔레메트리 및 센서 모니터 애플릿 **Pulse**의 첫 공개 릴리스입니다.

### 추가됨

#### 텔레메트리 엔진 (`crates/pulse-telemetry`, `MPL-2.0`)
- **버스 인식 3계층 텔레메트리 아키텍처 (`TelemetryEngine` + `PollMask`):**
  - **Hot 계층:** `/proc/stat`, `/proc/loadavg`, `/proc/meminfo`, `/proc/swaps`, `/proc/diskstats`, `/proc/net/dev`, `coretemp` 패키지 센서, `/sys/class/power_supply/*`에 대한 1밀리초 미만 영구 `OwnedFd` + `pread64` 읽기.
  - **Warm 계층:** 느리거나 탈착 가능한 `hwmon` 버스(`spd5118` DDR5 DIMM, `nvme`, `acpi_fan`, `iwlwifi`, `acpitz`, USB-C `ucsi`), 코어별 `cpufreq`, `/proc/mounts` + `statvfs`, 상위 5개 CPU/RAM `/proc/<pid>` 프로세스, 분리된 `GPU_NVML_PCIE` 바이트 카운터에 대한 필요 시 열기 스캔.
  - **Cold / Push 계층:** `UDisks2` NVMe/ATA SMART 상태(수동 새로고침을 지원하는 60 s `TtlCache`), `com.system76.PowerDaemon` / `org.freedesktop.UPower.PowerProfiles` / `net.hadess.PowerProfiles` 전원 프로필 및 그래픽 모드, `org.freedesktop.NetworkManager` Wi-Fi SSID/신호 메타데이터를 위한 Tokio 전용 `zbus 6` 읽기 전용 D-Bus 통합.
- **RTD3 안전 NVIDIA NVML 및 멀티 GPU DRM 지원:**
  - `Nvml::init()` 이전과 모든 쿼리 전에 엄격한 PCI `power/runtime_status` 게이트를 적용하여 Pulse가 D3cold로 절전 중인 외장 GPU를 결코 깨우지 않도록 보호.
  - 3회 연속 0% GPU 샘플 후 ADR 0003 15초 유휴 백오프, 절전 해제 후 전력 스파이크 필터링, 모든 NVIDIA GPU가 절전 상태일 때 안전한 D3cold `mem::forget` 해제 동작.
  - Intel 및 AMD DRM sysfs GPU 텔레메트리(주파수, VRAM/GTT, 사용률, 내장 `hwmon`)와 선택형 동일 UID `/proc/<pid>/fdinfo` 엔진 사용률.
- **제한된 롤링 기록:** 무제한 힙 증가가 없는 고정 용량 `60s` 및 `300s` `RingBuffer` 기록.

#### 구성 및 테마 엔진 (`crates/pulse-config`, `MPL-2.0`)
- **버전이 지정된 `cosmic-config` v1 (RON) 스키마:** 손상되거나 불완전한 파일에서도 안전하게 기본값으로 대체되는 상위 호환 `#[serde(default)]` 스키마, 항목별 `enabled` 토글, NIC 표시 필터(`hidden_nics`, `show_virtual_nics`, `show_vpn_nics`), 센서 별칭/숨기기, 단위, 폴링 간격, 구성 가능한 `system_monitor_command`.
- **3계층 RGBA 및 WCAG 2.1 테마 엔진:**
  - 13개 추천 색상 팔레트(*시스템 기본*, *청록 및 호박색*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *열 화상 히트맵*, *모노크롬*, *사이버펑크 네온*).
  - 자동 WCAG 2.1 명암비 보호(`AA` / `AAA` 자동 보정) 및 결정적 RON / 간결한 JSON 공유 테마 번들 내보내기 및 가져오기(최대 64 KiB).
- **조합형 상단 바, 공간 예산 엔진 및 최소 폴링 계획기:** 5개 인체공학적 원클릭 레이아웃 프리셋(*미니멀리스트*, *퍼포먼스 프로*, *온도 감시*, *전원 바*, *마이크로 링 전용*, 모두 `<= 500 px` 충족), 고정 폭 `estimate_slot_width_px` 흔들림 없는 슬롯 크기 계산, 결정적 `TopBarFitPlan`(`fit_top_bar_to_budget` / `fit_top_bar_to_budget_with_cross` — 우선순위 기반 숨김, 구분선 정리, 클릭 가능한 아이콘 대체 보장), 그리고 닫힌 패널과 공간 부족으로 숨겨진 항목이 느린 버스나 NVIDIA NVML을 절대 깨우지 않도록 제어하는 맞춤 인식 `required_poll_mask_for_fit` 게이팅.

#### COSMIC 애플릿 UI 및 런타임 (`crates/cosmic-ext-applet-pulse`, `GPL-3.0-only`)
- **흔들림 없는 COSMIC 패널 바:** `suggested_size(bool)` / `suggested_padding(bool)`을 통한 가로·세로 패널 지원, `PanelRenderKey` 더티 게이팅, 캐시된 `tiny-skia` 스파크라인/원형 링/막대/코어별 미니 막대, 마우스 오버 툴팁.
- **440 px Frosted-Glass Bento 개요:** 5개의 대화형 요약 카드(CPU, D3 배지가 있는 멀티 GPU, 반원형 RPM 게이지가 있는 팬 및 온도, 사용 중/캐시/여유 메모리 도넛 + ZRAM/Swap, 전체 폭 저장소 I/O + SMART)를 갖춘 네이티브 COSMIC Frosted Glass 팝업 블러(`app_popup` / `destroy_popup`).
- **7개 심층 진단 탭:** **CPU**(`60s`/`5m` 스파크라인, 코어별 매트릭스, cpufreq, 상위 5개 프로세스), **GPU**(멀티 GPU 선택기, 클럭, PCIe TX/RX, 전원/D3 상태, 선택형 DRM `fdinfo`), **센서**(상단 바 고정 기능이 있는 팬 게이지 + 완전히 그룹화된 `hwmon` 칩 트리), **저장소**(장치별 R/W 스파크라인, SMART 진단, 수동 새로고침, 마운트), **메모리**(도넛, ZRAM 비율, Zswap, Swap 장치, 상위 5개 RAM), **네트워크**(물리/가상/VPN 필터, NIC별 이중 시리즈 스파크라인, Wi-Fi 메타데이터), **전원**(AC/배터리 전력, 남은 시간, 배터리 상태/충방전 횟수, 충전 임계값, 전원 프로필 및 그래픽 모드)용 전용 스크롤 탭.
- **인라인 설정 및 사용자 지정 스튜디오:** 실시간 비대화형 상단 바 미리보기, 팝오버 네이티브 3계층 RGBA/HSVA/HEX/WCAG 색상 스튜디오, 임계값 규칙 편집기, 전체 RON 구성 내보내기/가져오기를 포함한 5개 통합 하위 탭(`상단 바`, `색상`, `센서`, `알림`, `일반`).
- **권한 없는 데스크톱 알림:** 심각도 상승 및 대기 시간 히스테리시스를 갖춘 임계값 알림 평가기로, XDG 데스크톱 포털(`org.freedesktop.portal.Notification`)로 전송하고 필요 시 `org.freedesktop.Notifications`로 안전하게 대체.
- **Flatpak 샌드박스 인식 및 안전한 시스템 모니터 실행:** 문맥별 인라인 안내 배너를 표시하는 `OnceLock` 캐시 샌드박스 감지, XDG 활성화 토큰과 좀비 없는 `pidfd_open` + `AsyncFd` 회수를 활용한 원클릭 `cosmic-monitor` / `flatpak-spawn --host` 실행.
- **런타임 효율:** `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, 팝오버 닫기 시 `malloc_trim(0)` 힙 정리, 닫기 시 임시 캐시 비우기, `wgpu` 런타임 초기화 제로.
- **현지화 (`i18n/`):** 11개의 완전한 Wave-1 LTR 카탈로그(`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko` 전반에 걸쳐 총 `14,289`개 키, 로캘당 `1,299`개 키)를 포함한 Project Fluent 현지화(`i18n-embed` / `rust-embed`).

#### 아트워크, 패키징 및 문서
- 클린룸 128×128 풀컬러 COSMIC 스타일 애플리케이션 아이콘(`io.github.fernandox7.CosmicExtAppletPulse.svg`)과 단색 심볼릭 패널 아이콘(`io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`).
- 11개 로캘 AppStream `metainfo.xml`(`<summary>`, `<description>`, 스크린샷 `<caption>`, `<requires>`/`<recommends>` 디스플레이 길이, `<supports>` 컨트롤, 프로젝트 URL, `0.1.0` 릴리스 노트), 새로 촬영한 Pop!_OS COSMIC 26.04 다크/라이트/진단/스튜디오 스크린샷 6장, 최소 권한 축소 가능 `.desktop` 항목(`X-OverflowMinSize=1`, `X-HostWaylandDisplay` 없음), 네이티브 Debian `.deb` 패키징(`cargo-deb`), 강화된 `pop-os/cosmic-flatpak` JSON 매니페스트 + 오프라인 `cargo-sources.json`, COSMIC Orbit 카탈로그 JSON.
- 포괄적인 문서: `README.md`, `docs/PERFORMANCE.md`, `docs/PUBLISHING.md`, `CONTRIBUTING.md`, `SECURITY.md` 및 업그레이드된 GitHub Actions CI(`ubuntu-26.04`).

### 보안 및 성능 강화 (v0.1.0 출시 전 감사)
- **기기 간 `DeviceCapabilities` 엔진 및 적응형 하드웨어 지원:**
  - **텔레메트리 (`pulse-telemetry`):** Linux `Zswap`/`Zswapped` 메모리 파싱 추가; DRM 내장 / 외장 / `Software Display`(`simpledrm`, `virtio_gpu`, `vmwgfx` 등) 분류, DRM 핫스팟/메모리 온도, 전력 상한, 메모리 클럭, 팬 PWM 추가; 팬 `target_rpm`/오류 필드 추가; ARM64/플랫폼/`thermal_zone` CPU 온도 폴백 추가; 이중 배터리 합산 및 공칭 `voltage_min_design` Wh 계산; `system76-power`와 함께 `UPower.PowerProfiles` D-Bus 신호 감시; `115%` 일시 NVML 전력 여유 및 `lib_missing` 래치; LUKS/LVM/RAID용 `dm_name`/기반 디스크 확인 및 원격/Flatpak 마운트 필터링; 협상된 Wi-Fi 비트레이트 우선 선택.
  - **구성 및 공간 예산 (`pulse-config`):** `SystemSnapshot`에서 직접 도출되는 syscall 없는 `DeviceCapabilities`, `fit_top_bar_to_budget_with_visibility`(존재하지 않는 하드웨어 항목은 `0 px`를 차지하며 표시 중인 항목을 밀어내지 않음), 기능 및 일시 숨김 상태를 인식하는 `required_poll_plan_for_fit_with_context`, 기본값 `ClickBehavior::JumpToTab(TabId::Overview)` 추가.
  - **적응형 UI 및 알림 (`cosmic-ext-applet-pulse`):** `팬` 탭 이름을 **`센서`**로 변경하고 헤더 탭 폭 재조정; **`절전`(`Power Saver`)** 프로필 배지 추가; 개요 Bento 카드, 7개 진단 탭 전체, 설정(`감지되지 않음` 하드웨어 배지) 전반에서 **`소프트웨어 디스플레이`(`Software Display`)**, **`Zswap`**, `>64`코어 CPU 막대 버킷팅, 컴팩트 5자리 팬 RPM 게이지, 팬리스 데스크톱, VM 무센서 폴백을 자연스럽게 처리; `AlertEvaluator`에 히스테리시스 데드밴드 및 정적 시스템 마운트 필터링(`/recovery`, `/boot`, `/efi`) 추가.
- **Flatpak 매니페스트 강화, 오프라인 배포판 패키징 및 CI 업그레이드:**
  - `packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`에 공식 JSON `$schema`, `cargo --offline fetch/build --locked`, `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`로의 라이선스 설치(`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`)를 적용해 강화.
  - `Cargo.lock` ↔ `cargo-sources.json` 100% 일치(git 서브크레이트 라우팅 포함), Flatpak 매니페스트 최소 권한/잠금 불변 조건, COSMIC Orbit 제출 스키마를 검증하는 `scripts/check-flatpak-sources.py`(`just check-flatpak-sources`) 추가.
  - `justfile`을 COSMIC Orbit 및 배포판 패키징 워크플로에 맞추고(`default = build-release`, `rootdir`/`DESTDIR`/`prefix`, `just vendor`, `just build-vendored`), 워크스페이스 `rust-version = "1.93"` 및 크레이트 메타데이터를 설정했으며, 11개 로캘 `check-i18n`, `check-flatpak-sources`, `RUSTDOCFLAGS="-D warnings" cargo doc`, 헤드리스 크레이트 경계 강제, 스테이징 `just install` 검증으로 GitHub Actions CI(`ubuntu-26.04`)를 업그레이드.
- **P0 패널 공간 예산 안전성 및 팝업 크기 조정 보호:** `X-OverflowMinSize=1`을 추가하여 `cosmic-panel`이 Pulse를 축소 가능으로 분류하고 팝오버가 열려 있는 동안 부모 서피스를 축출하는 대신 실시간 `SuggestedBounds`를 제공하도록 개선; `pulse_config::budget`(`TopBarFitPlan`, 가로/세로 주축 맞춤, 고아 구분선 정리, 컴팩트 아이콘 대체 보장), 안전한 날개 상한(패널 `540/500 px`, 독 `720/640 px`), 단조 열림 팝업 폭 상한(`popup_safe_budget_px`), 인체공학적 프리셋 조정(`PowerBar` `892 -> 498 px`), 맞춤 인식 `PollMask` 정리(공간 부족으로 뒤쪽 GPU 항목이 숨겨질 때 `0 kB` NVML / `8` 스레드 검증) 구현.
- **공간 예산 설정 스튜디오 및 UI 완성도:** `views/settings/top_bar`를 실시간 `SettingsContext::panel_fit()`에 연결된 7개의 집중 하위 모듈로 분해하고 실시간 공간 예산 진행 막대, `여유` / `공간 부족으로 N개 숨김` / `아이콘 대체` 상태 배지, 방향 인식 프리셋 폭 표시기, 우선순위 안내, 호박색 `숨김 — 공간 부족` 배지 추가; 헤더의 `일시정지`/`설정`/`닫기` 툴팁 배치(`Position::Left`, `6 px` 간격, `300 ms` 지연)를 수정하여 8탭 바와의 충돌 제거; `colors.rs` 팝오버 크롬을 WCAG 2.1 명암비 보호와 함께 `popup_theme_ctx` 기준으로 정리하고, `10000 RPM`용 고정폭 `60 px` 알림 수치를 정렬하고, 균등 분할 세그먼트 컨트롤을 가운데 정렬했으며, 고대비 서피스/테두리 선명도를 강화.
- **공유 COSMIC UI 프리미티브 키트 및 아키텍처 정리:** 비제네릭 구체 Frosted-Glass 프리미티브(`src/widgets/primitives.rs`) 추출, `src/applet/`을 집중 도메인 리듀서(`navigation`, `popup`, `settings`, `telemetry`)로 분해, `src/model/`, `src/widgets/charts/`, 5개 개요 카드 전체 및 7개 진단 탭 전체를 모듈형 패키지(파일당 프로덕션 코드 `< 900`줄)로 분해하고 중복 스타일 클로저와 `core::slice::sort` 비대화를 제거(1개 로캘 릴리스 기준 `21,491,552` B / `20.50 MiB`, 순 증가 `+36.9 KiB` / `+0.18%`, `.bss` `11,476` B).
- **선택적 활성 탭 캐시 무효화 및 무할당 핫 패스:** 양자화된 활성 탭 선택적 무효화(`TabChartCaches::invalidate_for_active_tab`) 추가, `OnceLock` 캐시 문자열로 `build_panel_frame`의 틱당 Fluent `RwLock`/String 낭비 제거, `TabUiState::record_snapshot`의 틱당 디스크/NIC 키 복제 제거, `Canvas` 프로그램을 `ChartProgram`으로 통합, 코어별 막대 렌더링 일괄 처리, 다음 스윕을 기다리지 않고 `TelemetryEngine` 모드와 닫기 직후 코어별 `coretemp` FD 해제를 즉시 일치.
- **Pop!_OS 26.04 실측 검증 (`docs/PERFORMANCE.md`):** P0 오버플로/방향 스트레스 테스트 100% 통과(`Top→Left→Bottom→Right→Top`, 8개 모듈 @ 큰 글꼴 `1,511/540 px · 6개 숨김`, 패널 오류 `0`), 20/20 열기/닫기 무누수 사이클(`9↔10` 스레드, `464↔10,976 kB` SHM, `83↔114` FD, 닫기당 `~12.2 MiB` 회수), 120 s 닫힌 유휴 CPU를 비 GPU **`0.083%`**(`-23.1%`, `29.16 MiB` RSS / `24.91 MiB` PSS, `8` 스레드) 및 활성 D0 RTX 5090 **`0.108%`**(`-13.4%`, `49.24 MiB` RSS, `9` 스레드)로 절감하고, 개요(`2.53%`, `-11.8%`), GPU(`1.08%`, `-31.6%`), 저장소(`0.67%`, `-46.4%`), 전원(`0.58%`, `-30.1%`), 메모리(`1.67%`, `-13.0%`) 전반에서 열린 팝오버 CPU를 절감.

### 국제화 (Wave-1: 11개 로캘)
- **신규 완전 LTR 번역 10개 (총 Fluent 키 `14,289`개):** 기준 영어(`en`)와 함께 독일어(`de`), 스페인어(`es`), 프랑스어(`fr`), 브라질 포르투갈어(`pt-BR`), 러시아어(`ru`), 중국어 간체(`zh-Hans`), 폴란드어(`pl`), 이탈리아어(`it`), 일본어(`ja`), 한국어(`ko`)의 완전한 `1,299`키 Fluent 카탈로그를 추가했으며, 상표 안전 현지 용어(`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`)와 러시아어·폴란드어용 완전 4형식 CLDR 슬라브어 복수형(`one`/`few`/`many`/`other`)을 적용.
- **자동화된 FTL 검증기 (`scripts/check-i18n.py`):** `just check-i18n`(`--require-all`)과 `just test`에 연결된 무의존성 Python i18n 감사 도구를 추가하여 SPDX 헤더, 11개 Wave-1 로캘 전체의 100% 키/변수 일치, 슬라브어 CLDR 복수형 블록, `PanelStr`(`<= 32` B) 및 `A11yStr`(`<= 64` B) UTF-8 바이트 상한, 440 px 헤더/설정/툴팁 폭 예산을 강제.
- **다중 로캘 Rust 포맷 및 협상 테스트 (`src/localize.rs`):** 정확한 11개 로캘 임베딩, 전체 `14,289`개 키와 10개 수량에 걸친 24개 복수형 키의 오류 없는 Fluent 렌더링, 슬라브어 3어간 복수형 검사, 12개 지역 로캘 협상 쌍(`de-DE`, `es-ES`, `es-MX`, `fr-FR`, `pt-BR`, `ru-RU`, `zh-CN`/`zh-SG` → `zh-Hans`, `pl-PL`, `it-IT`, `ja-JP`, `ko-KR` 및 `en-US`/`xx-YY` 영어 대체) 능동 검증 강제.
- **현지화된 데스크톱 항목 및 AppStream 메타정보:** 11개 로캘 전체에 대해 `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`에 현지화된 `Comment[]`와 `Keywords[]`를, `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml`에 현지화된 `<summary>`, `<description>`, 스크린샷 `<caption>` 항목을 추가(`just check-metainfo`로 검증, `Name=Pulse` 및 `X-HostWaylandDisplay` 없음 유지).
- **Pop!_OS 실시간 440 px 다중 로캘 시각 수정 (`cf39170`, `176def4`):** Pop!_OS 26.04 `cosmic-panel` 내부에서 독일어, 러시아어, 중국어 간체, 일본어를 실시간 감사하여(12/12 화면 픽셀 정상, 팝업 로그 오류 `0`) 440 px 한 줄 맞춤을 위해 각 로캘의 컴팩트 개요 카드 제목, 메모리 범례 레이블(`de`, `ru`, `ja`, `pl`), 하단 바 버튼, 프리셋 제목을 다듬음.
- **검증된 11개 로캘 릴리스 풋프린트 (`docs/PERFORMANCE.md`):** 최종 스트립 fat-LTO 릴리스 바이너리 `22,417,632` B(`21.38 MiB`, 1개 로캘 기준 대비 `+904.38 KiB` / `+4.31%`), 네이티브 `.deb` `6,537,296` B(`6.23 MiB`, `+163.37 KiB` / `+2.63%`), `Cargo.lock` 의존성 변경 `0`건, 실시간 `de_DE.UTF-8` 콜드 스타트 닫힘 유휴 활성 D0 현장 점검(`51.07 MiB` VmRSS / `46.68 MiB` PSS / `+844 kB` `RssAnon` / `0 kB` SHM 차이 / `9` 스레드 / `74` FD).

[0.1.1]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases/tag/v0.1.0

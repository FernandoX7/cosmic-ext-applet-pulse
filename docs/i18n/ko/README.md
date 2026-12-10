<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Pulse 아이콘" />

# Pulse

**COSMIC™ 데스크톱을 위한 하드웨어 텔레메트리 및 센서 모니터**

*흔들림 없는 상단 바 항목 · 440 px Frosted-Glass Bento 대시보드 · 7개 진단 탭 · RTD3 안전 NVML · 엄격한 읽기 전용*

[![버전](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![라이선스: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![대상: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11개 언어 · 14,289개 키](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#지원-언어)
[![wgpu 없음 · 엄격한 읽기 전용](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#엄격한-읽기-전용-및-최소-권한-보장)
[![유휴 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | **한국어** | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[쇼케이스](#시각적-쇼케이스) · [왜 Pulse인가?](#왜-pulse인가) · [아키텍처](#아키텍처) · [성능](#검증된-실측-성능-예산) · [설치](#설치-및-빠른-시작) · [기여](#기여-및-개발)

</div>

---

**Pulse**(`cosmic-ext-applet-pulse`, 앱 ID `io.github.fernandox7.CosmicExtAppletPulse`)는 `libcosmic`과 `cosmic-config`를 사용해 **Pop!_OS COSMIC™ 26.04+** 용으로 Rust로 네이티브하게 만든, 클린룸 방식의 엄격한 읽기 전용 하드웨어 텔레메트리 및 센서 모니터 패널 애플릿입니다.

**흔들림 없는 조합형 상단 바**, **440 px Frosted-Glass Bento 개요**, **7개의 심층 진단 탭**, **인라인 설정 및 색상 스튜디오**, 그리고 **버스 인식 3계층 Linux 텔레메트리 엔진**을 하나로 묶었습니다. 처음부터 닫혀 있을 때 거의 아무 소리도 내지 않도록(`0.083%` 유휴 CPU, `29.16 MiB` RSS, `8` 스레드) 설계되었으며, `wgpu`를 초기화하거나 텔레메트리 서브프로세스를 실행하거나 D3cold로 절전 중인 외장 GPU를 깨우는 일이 결코 없습니다.

---

## 시각적 쇼케이스

<table>
  <tr>
    <th width="50%">다크 테마 — Frosted-Glass Bento 개요</th>
    <th width="50%">라이트 테마 — 네이티브 COSMIC™ 적응</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="COSMIC 다크 테마의 Pulse Frosted-Glass Bento 개요" />
      <br />
      <sub>실시간 흔들림 없는 상단 바 항목, 24코어 코어별 CPU 그리드, 멀티 GPU 카드, 듀얼 팬 RPM 게이지, DDR5/NVMe 온도, ZRAM 비율이 포함된 분할형 RAM 도넛, SMART 저장소 개요.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="COSMIC 라이트 테마의 Pulse Frosted-Glass Bento 개요" />
      <br />
      <sub>네이티브 <code>app_popup</code> 서피스를 통해 COSMIC 라이트, 다크, 고대비, 강조색, Frosted-Glass 컴포지터 블러 설정을 실시간으로 따라갑니다.</sub>
    </td>
  </tr>
  <tr>
    <th>멀티 GPU 진단 &amp; RTD3 D3cold 보호</th>
    <th>센서 &amp; 팬 심층 분석</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Pulse 멀티 GPU 진단 탭" />
      <br />
      <sub>VRAM 내역, 소비 전력/전력 제한, 클럭, 분리된 PCIe TX/RX, GPU를 깨우지 않는 PCI D3cold 절전 보호를 갖춘 NVIDIA NVML + Intel/AMD DRM 즉시 전환기.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Pulse 센서 및 팬 진단 탭" />
      <br />
      <sub>원클릭 상단 바에 고정 컨트롤이 있는 반원형 팬 RPM 게이지와 팬, CPU 코어, DDR5 DIMM, NVMe 드라이브, Wi-Fi를 아우르는 완전히 그룹화된 Linux <code>hwmon</code> 트리.</sub>
    </td>
  </tr>
  <tr>
    <th>상단 바 공간 예산 스튜디오</th>
    <th>3계층 RGBA / HSVA &amp; WCAG 2.1 색상 스튜디오</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Pulse 상단 바 공간 예산 스튜디오" />
      <br />
      <sub>비대화형 실시간 상단 바 미리보기, 실시간 픽셀 예산 미터(<code>483 / 540 px · 여유</code>), 방향을 인식하는 5개의 원클릭 프리셋, 공간 부족 시 자동으로 항목을 숨기는 우선순위 모듈 구성기.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Pulse 3계층 RGBA 및 WCAG 2.1 색상 스튜디오" />
      <br />
      <sub>팝오버 네이티브 HSVA/RGBA 슬라이더, <code>#RRGGBB</code>/<code>#RRGGBBAA</code> HEX 편집기, 실시간 WCAG 2.1 명암비 배지(<code>AAA 7.1:1</code>), 추천 색상 견본, 공유 가능한 RON/JSON 테마 번들.</sub>
    </td>
  </tr>
</table>

---

## 왜 Pulse인가?

### 흔들림 없는 조합형 상단 바 및 공간 예산 관리
- **네이티브 가로 및 세로 패널:** `suggested_size(bool)`와 `suggested_padding(bool)`을 통해 위, 아래, 왼쪽, 오른쪽 COSMIC 패널과 독 전반에서 아이콘과 간격을 동적으로 조정합니다.
- **결정적인 고정 폭 슬롯:** `estimate_slot_width_px`가 안정적인 가로 슬롯을 예약하므로 실시간 수치가 이웃 애플릿을 흔들지 않으며, `PanelRenderKey` 더티 게이트는 표시 텍스트와 스파크라인이 바뀌지 않았을 때 Wayland 다시 그리기를 건너뜁니다.
- **축소 가능한 오버플로 보호:** `X-OverflowMinSize=1`을 선언하고 우선순위 순서의 `TopBarFitPlan`(`fit_top_bar_to_budget_with_visibility`)을 계산하여, 패널 공간이 좁아지면 뒤쪽 항목부터 깔끔하게 숨기고 해당 수집기까지 정리합니다. 그 결과 공간 부족으로 숨겨진 GPU 항목은 NVML을 **`0 kB`** 만 매핑합니다.

### 440 px Frosted-Glass Bento 개요 및 기기별 적응
- **진정한 COSMIC Frosted Glass:** 실제 Wayland 컴포지터 블러와 `radius_m` 모서리 클리핑을 위해 오직 `Action::Surface(app_popup / destroy_popup)`을 통해서만 열리며, 2열 Bento 그리드와 색상 스튜디오가 잘리지 않도록 일관되게 `440 px`로 넓혀집니다.
- **실제 하드웨어에 적응 (`DeviceCapabilities`):** 추가 syscall 없이 실시간 스냅샷에서 하드웨어 기능을 자동으로 도출하여 멀티 GPU 워크스테이션, 하이브리드 노트북, 팬리스 데스크톱, ARM64 보드, VM 전반에 깔끔하게 적응합니다(`Zswap`, `절전` 프로필, `소프트웨어 디스플레이`, `>64`코어 CPU 막대 버킷팅, 5자리 팬 RPM 컴팩트 게이지, `0 px`를 차지하는 부재 하드웨어 항목까지 자연스럽게 처리).

### RTD3 안전 멀티 GPU 및 서브프로세스 없는 텔레메트리
- **절전 중인 dGPU를 절대 깨우지 않음:** `Nvml::init()` *이전*과 모든 쿼리 전에 `/sys/bus/pci/devices/<bdf>/power/runtime_status`를 확인하고, 유휴 샘플 3회 후 `0%` 유휴 GPU를 15초 ADR 0003 백오프로 조절하며, 절전 해제 직후 전력 스파이크를 걸러내고, 안전한 D3cold 해제(`mem::forget`)를 사용하므로 Pulse는 폴링이나 종료 시 절전 중인 NVIDIA GPU를 결코 깨우지 않습니다.
- **텔레메트리 서브프로세스 제로:** `/proc`, `/sys`, RTD3 게이트가 적용된 `libnvidia-ml.so.1`, Tokio 전용 `zbus 6` D-Bus를 메모리 안전한 Rust로 직접 읽습니다. `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` 또는 셸 포크는 전혀 없습니다.

### 권한 없는 알림, 샌드박스 인식 및 11개 언어
- **포털 우선 임계값 알림:** 내장 CPU(사용률 및 온도), GPU(사용률 및 온도), RAM, Swap, 디스크 용량, 배터리 부족 규칙과 사용자 지정 `hwmon` 센서 재정의(온도/팬)를 히스테리시스 데드밴드 및 대기 시간과 함께 평가하고, 추가 권한이 필요 없는 `org.freedesktop.portal.Notification`으로 전송합니다(네이티브 환경에서는 `org.freedesktop.Notifications`로 대체).
- **세심한 Flatpak 통합:** `OnceLock`으로 샌드박스 상태를 한 번만 캐시하고, 샌드박스 제한을 받는 화면(호스트 PID / 마운트)에 깔끔한 Frosted-Glass 안내를 표시하며, Wayland XDG 활성화 토큰과 좀비 없는 `pidfd_open` + `AsyncFd` 회수를 사용해 `cosmic-monitor`(또는 Flatpak에서는 `flatpak-spawn --host`를 통한 사용자 지정 `system_monitor_command`)를 실행합니다.

> [!TIP]
> **개요** Bento 그리드의 아무 요약 카드나 클릭하면 해당 심층 진단 탭으로 바로 이동합니다. 사용자 지정 클릭 동작과 항목별 표시 여부는 **설정 → 상단 바**에서 직접 구성할 수 있습니다.

<details>
<summary><strong>7개 심층 진단 탭 모두 살펴보기</strong></summary>

1. **CPU:** `60s` / `5m` 전환 가능한 영역 스파크라인, 사용자/시스템/iowait 사용률 내역, 코어별 막대 매트릭스(`>64`코어 워크스테이션은 64개 막대로 깔끔하게 버킷팅)와 희소/하이브리드 `coretemp` 및 ARM64/플랫폼 온도 대체, `cpufreq` 거버너/EPP/주파수, 평균 부하, 상위 5개 CPU 프로세스.
2. **GPU:** 멀티 GPU 전환기(NVIDIA NVML + Intel/AMD DRM), `절전 중 (D3)` RTD3 배지, `소프트웨어 디스플레이` 감지(`simpledrm`, `virtio_gpu`, `vmwgfx`), 클럭, 소비 전력/전력 제한, VRAM/GTT, 핫스팟/메모리 온도, 분리된 `PCIe` TX/RX 처리량, 선택형 동일 UID DRM `/proc/<pid>/fdinfo` 엔진 사용률.
3. **센서:** 반원형 RPM 게이지(목표 RPM/오류 텔레메트리 포함)가 있는 주요 팬 빠른 표시줄, PWM 듀티 수치, 원클릭 **상단 바에 고정** 토글, 완전히 그룹화된 Linux `hwmon` 칩 트리(`coretemp`, `acpi_fan`, `spd5118` DDR5 DIMM, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, GPU `hwmon`).
4. **저장소:** 장치별 읽기/쓰기 이중 시리즈 스파크라인, LUKS/LVM/RAID `dm_name` 기반 디스크 연관, `UDisks2` NVMe/ATA SMART 상태 진단(원클릭 수동 새로고침이 가능한 `60 s` `TtlCache`), 로컬 파일시스템 용량 막대(원격/Flatpak 바인드 노이즈 제외).
5. **메모리:** 사용됨/캐시/여유로 분할된 RAM 도넛, `60s` / `5m` 기록, `ZRAM` 압축률 및 절약량, Linux `Zswap`/`Zswapped` 텔레메트리, 디스크 Swap 장치, 상위 5개 RAM 프로세스.
6. **네트워크:** 물리 인터페이스 합산 RX/TX 요약, 가상/컨테이너 및 VPN/Tailscale 필터, NIC별 이중 시리즈 스파크라인, 세션 및 부팅 이후 바이트 합계, 오류/손실 카운터, 조건부 `NetworkManager` Wi-Fi SSID, 신호 및 협상된 비트레이트 메타데이터.
7. **전원:** AC 전원 상태, 단일 및 이중 배터리 충방전 와트, 남은 시간, 배터리 상태/충방전 횟수(공칭 `voltage_min_design` Wh 정확도), 읽기 전용 충전 임계값, GPU 소비 전력 표시, 실시간 `system76-power` / `UPower.PowerProfiles` 프로필(`고성능`, `균형`, `절전`) 및 전환 가능한 그래픽 모드.

</details>

<details>
<summary><strong>5개 원클릭 상단 바 레이아웃 프리셋 살펴보기</strong></summary>

모든 프리셋은 COSMIC의 기본 패널 날개 상한인 `<= 500 px` 안에 여유 있게 들어가도록 조정되어 있습니다.

| 프리셋 | 기본 폭 | 포함 모듈 | 추천 용도 |
| :--- | :---: | :--- | :--- |
| **미니멀리스트** | `123 px` | CPU % · 메모리 % *(테두리 없음)* | 초소형 패널 및 좁은 독 |
| **퍼포먼스 프로** *(기본값)* | `483 px` | CPU 스파크라인 + % + 패키지 °C · GPU % + °C · 메모리 막대 + % · 네트워크 ↓/↑ | 워크스테이션, 게이밍 및 일상 사용 |
| **온도 감시** | `427 px` | CPU % + 패키지 °C · GPU °C + W · 최대 팬 RPM · 저장소 R/W *(개별형)* | 냉각, 온도 및 디스크 I/O |
| **전원 바** | `498 px` | CPU % + °C · GPU %/D3 · 메모리 % · 저장소 R/W · 네트워크 ↓/↑ · 배터리 % + W *(작게)* | 전체 텔레메트리가 필요한 노트북 및 워크스테이션 |
| **마이크로 링 전용** | `146 px` | CPU · GPU · 메모리 · 배터리용 원형 링 *(데스크톱에서는 배터리 자동 숨김)* | 고밀도 아이콘 스타일 상단 바 |

</details>

<details>
<summary><strong>3계층 색상 스튜디오 &amp; 13개 추천 팔레트 모두 살펴보기</strong></summary>

**설정 → 색상**을 열면 440 px 팝오버 안에서 모든 시각적 레이어를 직접 사용자 지정할 수 있습니다.

- **1계층 — 13개 추천 팔레트:** *시스템 기본 (실시간 강조색)*, *청록 및 호박색*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *열 화상 히트맵*, *모노크롬*, *사이버펑크 네온*.
- **2계층 — 모듈별 및 요소별 재정의:** 9개의 색상 및 채우기 알파 요소를 8개 `ModuleId` 도메인(**CPU**, **GPU**, **메모리**, **온도**, **팬**, **저장소**, **네트워크**, **배터리**) 전반에서 전역 또는 모듈별로 독립적으로 미세 조정합니다.
- **3계층 — RGBA / HSVA / HEX 스튜디오 및 WCAG 2.1 보호:** 색상/채도/명도/알파 슬라이더를 조절하고, `#RRGGBB` / `#RRGGBBAA` HEX 코드를 붙여넣고, 단색과 보통→경고→위험 임계값 구간 사이를 전환하고, 자동 **WCAG 2.1 AA / AAA** 명암비 보호를 켜고, 검증된 **RON** 또는 **JSON** 테마 번들(`64 KiB` 상한)을 내보내거나 가져올 수 있습니다.

</details>

---

## 아키텍처

Pulse는 엄격한 컴파일 타임 크레이트 경계를 강제하여 하드웨어 수집기와 구성 모델이 완전히 헤드리스로, 테스트 가능하게, 그리고 GUI 툴킷과 격리된 상태로 유지되도록 합니다.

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
> **왜 `wgpu`를 쓰지 않을까요?** 오래 실행되는 Wayland 패널 애플릿 안에서 Vulkan/Mesa `wgpu`를 활성화하면 일반적으로 드라이버/컨텍스트 상주 RSS가 `~150–300 MiB` 늘어나고 외장 GPU를 깨웁니다. Pulse는 `iced_tiny_skia` 소프트웨어 래스터화로 선명하게 렌더링하여 패널이 닫힌 상태의 메모리를 `30 MiB` RSS(`24.9 MiB` PSS) 미만으로 유지하고, 닫을 때마다 `10.27 MiB` HiDPI 팝업 SHM 버퍼 전체를 즉시 해제합니다.

---

## 검증된 실측 성능 예산

아래의 모든 측정값은 **System76 Bonobo WS**(Intel Core Ultra 9 275HX 24코어, NVIDIA GeForce RTX 5090 Laptop GPU 드라이버 `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`)에서 Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` 내부에서 실시간으로 기록되었습니다. 전체 방법론, `/proc/<pid>/task/*/comm` 스레드 목록, `strace -c` syscall 표, 20× 누수 증명, 재현 가능한 감사 명령은 [`docs/PERFORMANCE.md`](./PERFORMANCE.md)에 정리되어 있습니다.

| 지표 | 목표 예산 | 실측 결과 | 비고 |
| :--- | :--- | :--- | :--- |
| **릴리스 바이너리 크기** | 컴팩트, GPU 라이브러리 없음 | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, 스트립됨(11개 Fluent 로캘 / `14,289`개 키 및 `DeviceCapabilities` 포함, 1개 로캘 기준 대비 `+4.31%`; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` 링크는 `libxkbcommon`, `libgcc_s`, `libm`, `libc`뿐 |
| **닫힌 상태 유휴 스레드 (비 GPU / RTD3)** | `<= 8` 스레드 | **`8` 스레드** (`8` 최소 / `8` 최대) | `TOKIO_WORKER_THREADS=1`, 단일 `pulse-poller` OS 스레드; NVIDIA/CUDA 라이브러리 매핑 `0`개 |
| **닫힌 상태 유휴 스레드 (활성 D0 NVML)** | 정확한 차이 문서화 | **`9` 스레드** | dGPU가 활성 PCI D0에 머무를 때 `+1` `cuda0000b00002d` NVIDIA 드라이버 스레드 |
| **공간 부족으로 숨긴 GPU의 NVML 제로** | 숨긴 GPU는 NVML 건너뜀 | **`0 kB` NVML / `8` 스레드** | 패널 공간 부족으로 숨겨진 뒤쪽 활성 GPU 항목은 NVIDIA/CUDA `.so` 파일을 `0`개 매핑(`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **닫힌 상태 유휴 RSS (비 GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD; glibc `M_ARENA_MAX=2` |
| **닫힌 상태 유휴 RSS (활성 D0 NVML)** | 정확한 차이 문서화 | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` NVIDIA 드라이버 차이(`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **닫힌 상태 유휴 CPU (120 s)** | 1코어의 `< 0.5%` | **`0.083%`** 비 GPU / **`0.108%`** 활성 D0 | `2 s` 닫힘 폴링 주기에서 강화 전 기준 대비 **`-23.1%`** / **`-13.4%`** |
| **`strace` 정상 상태 위생** | `0` `execve`, `0` `timerfd` 루프 | **`0` 텔레메트리 `execve`**, **`0` `timerfd_settime`** | 비 GPU 초당 `48.19` syscall(`62.7 s` 동안 `888` `pread64` 대 `10` `openat`); **`32.6 s` 동안 NVML `ioctl`은 `2`회**뿐(ADR 0003 15 s 백오프) |
| **20× 팝오버 열기/닫기 누수 증명** | 누수 `0` | **스레드, SHM 및 FD 누수 `0`** (20/20) | `9 ↔ 10 ↔ 9` 스레드, `464 ↔ 10,976 ↔ 464 kB` SHM, `+0.3 s`에 즉시 `114 → 83` FD(`86c0533`에서 `5/5` 검증); 닫을 때마다 `~12.2 MiB` 회수 |
| **열린 팝오버 CPU (440 px @ 200% HiDPI)** | 정직한 실측 | **`2.53%`** 개요 (`1 Hz`, **`-11.8%`**) | 일시정지(`0 Hz`): `1.00%` (UI `0.25%`); 7개 탭: **`0.58%–3.00%`** (**GPU `-31.6%`**, **저장소 `-46.4%`**, **전원 `-30.1%`**); 설정: **`0.60%`** |
| **P0 오버플로 및 복원력 스트레스 테스트** | 멈춤 / 충돌 / 패닉 없음 | **모두 PASS** | 5개 프리셋 전체 + 8개 모듈 @ 큰 글꼴(`1,511/540 px`) + 설정을 연 채 `Top→Left→Bottom→Right→Top`(패널/팝업 오류 `0`), 테마 전환 25회 및 손상된 RON 복구 |

> [!NOTE]
> **스레드 투명성:** Pulse 자체 D-Bus 스택(`zbus 6.6.0`)은 `async-io`/`blocking` 의존성이 전혀 없는 엄격한 Tokio 전용입니다. 단 하나의 `async-io` + `blocking-1` 스레드 쌍은 오로지 업스트림 `libcosmic` `a11y`(`accesskit_unix@6c20249` → `zbus 5.19.0`)에 속합니다. 전체 스레드 목록은 [`docs/PERFORMANCE.md`](./PERFORMANCE.md)를 참고하세요.

### 솔직한 생태계 비교

아래의 각 모니터는 서로 다른 데스크톱이나 설계 철학을 목표로 합니다. Pulse가 어디에 위치하는지 솔직하게 아키텍처를 비교하면 다음과 같습니다.

| 기능 | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **경량 COSMIC 애플릿** *(예: `minimon`, `sysinfo` 기반)* |
| :--- | :--- | :--- | :--- |
| **대상 데스크톱** | Pop!_OS COSMIC™ 26.04+ 네이티브 (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | COSMIC™ 패널 (`libcosmic`) |
| **렌더러 / GPU 초기화** | `tiny-skia` 소프트웨어 렌더링 (`wgpu` 기능 미사용) | GNOME Shell 컴포지터 (Clutter/Cogl) | 일반적으로 기본 `libcosmic` (`wgpu` / Vulkan 초기화) 또는 최소 텍스트 |
| **런타임 스레드 및 힙 튜닝** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | `gnome-shell` JS 프로세스 내부에서 실행 | 일반적으로 코어 수에 비례하는 기본 Tokio 런타임 |
| **텔레메트리 수집** | 버스 인식 3계층 Rust (`Hot` `OwnedFd`+`pread64` / `Warm` 필요 시 열기 / `ColdPush` D-Bus) | GJS + `libgtop` + 주기적 CLI/sysfs 조회 | 일반적으로 `sysinfo` 크레이트 스냅샷 |
| **텔레메트리 서브프로세스 제로** | 예 — 셸 / CLI 도구를 전혀 사용하지 않음 | 부분적 (일부 백엔드에서 `nvidia-smi` / `sensors` 같은 보조 도구 사용) | 대개 예 (`sysinfo` 사용) |
| **NVIDIA RTD3 D3cold 보호** | 초기화 전 PCI `runtime_status` 게이트 + ADR 0003 15 s 유휴 백오프 + 안전한 D3cold 해제 | 설정 가능한 폴링 / 외부 도구 | 종종 없거나 폴링 시 dGPU를 깨움 |
| **심층 진단 및 센서** | 440 px Frosted-Glass Bento 개요 + 7개 탭 (전체 `hwmon`, SMART, ZRAM/Zswap, 전원 포함) | 풍부한 GNOME 팝업 메뉴 및 그래프 | 컴팩트 상단 바 / 경량 팝업 요약 |
| **테마 및 접근성** | 인라인 3계층 RGBA/WCAG 2.1 색상 스튜디오, 13개 팔레트, RON/JSON 번들, `a11y` | 광범위한 GNOME 스타일 설정 | 기본 COSMIC 테마 / 강조색 상속 |
| **권한 자세** | 엄격한 읽기 전용, `sudo`/Polkit 없음, `X-HostWaylandDisplay` 없음, Flatpak `--device=dri` | GNOME Shell 확장 (프로세스 내 실행) | 애플릿마다 다름 |

---

## 설치 및 빠른 시작

### 1. COSMIC Store / Flatpak (샌드박스 설치)

[`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak)에 게시되면 **COSMIC Store**에서 **Pulse**를 검색하거나, COSMIC Flatpak 원격 저장소를 추가한 뒤 터미널에서 설치하세요.

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Flatpak 샌드박스 안에서는 Linux PID 및 마운트 네임스페이스 격리로 인해 호스트의 `/proc/<pid>` 프로세스 목록과 호스트 마운트가 제한됩니다. Pulse는 샌드박스를 엄격한 최소 권한으로 유지하며(`--device=dri`만 사용, `--filesystem=host`나 `--filesystem=/sys/*`는 전혀 없음) 해당 화면에 눈에 띄지 않는 원클릭 **시스템 모니터 열기** 도우미를 표시합니다. Pulse 안에서 샌드박스 없이 호스트 프로세스와 마운트를 모두 검사하고 싶다면 아래의 네이티브 `.deb` 패키지를 설치하세요.

### 2. 네이티브 `.deb` 패키지 (전체 호스트 텔레메트리)

[GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)에서 최신 `.deb`와 `SHA256SUMS`를 내려받아 체크섬을 확인한 뒤 설치하세요.

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

또는 소스에서 직접 `.deb`를 빌드할 수도 있습니다([`cargo-deb`](https://github.com/kornelski/cargo-deb) 필요).

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. 소스 빌드 및 오프라인 배포판 패키징

안정 버전 Rust `>= 1.93`(`edition = "2024"`), [`just`](https://github.com/casey/just), 그리고 Pop!_OS 네이티브 빌드 헤더를 설치하세요.

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

저장소를 클론하고 fat-LTO 릴리스 바이너리를 빌드(`just`)한 뒤 `~/.local`(기본값) 또는 사용자 지정 prefix에 설치합니다.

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

**배포판 패키저 (`rootdir` / `DESTDIR` 및 오프라인 벤더링):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### COSMIC 패널 / 독에 Pulse 추가하기

1. **COSMIC 설정** → **데스크톱** → **패널**(또는 **독**)을 엽니다.
2. **패널 애플릿 구성** → **애플릿 추가**를 클릭합니다.
3. **Pulse**를 선택하고 원하는 패널 영역(**시작**, **가운데** 또는 **끝**)에 배치합니다.

---

## 지원 언어

Pulse는 [`i18n-embed`](https://crates.io/crates/i18n-embed)와 [Project Fluent](https://projectfluent.org/)로 내장된 **11개의 완전한 Wave-1 LTR 로캘**(**검증된 Fluent 키 총 `14,289`개, 로캘당 `1,299`개**)과 함께 제공되며, 11개 로캘의 `.desktop` 및 AppStream `metainfo.xml` 메타데이터와 [`docs/i18n/`](../)의 번역 문서도 포함합니다.

| 로캘 | 언어 | UI 카탈로그 | 문서 |
| :--- | :--- | :--- | :--- |
| `en` | 영어 *(기준 대체 언어)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | 독일어 (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | 스페인어 (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | 프랑스어 (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | 이탈리아어 (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | 일본어 (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | 한국어 (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](./README.md) |
| `pl` | 폴란드어 (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | 포르투갈어 — 브라질 (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | 러시아어 (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | 중국어 간체 (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **COSMIC 데스크톱 로캘 자동 협상:** 지역별 데스크톱 태그를 깔끔하게 매핑하고(`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`), 메모리에는 활성 로캘과 영어 대체 언어만 불러옵니다(`de_DE.UTF-8`에서 실측한 `RssAnon` 증가량 `+844 kB`).
- **엄격한 CI 검증 (`just check-i18n`):** 11개 로캘 전체의 키/변수 100% 일치, 4형식 CLDR 슬라브어 복수형(`ru`, `pl`), `PanelStr`(`<= 32` B) 및 `A11yStr`(`<= 64` B) UTF-8 바이트 상한, 상표 보존, `440 px` 팝오버 폭 예산을 강제합니다.

---

## 엄격한 읽기 전용 및 최소 권한 보장

Pulse는 검증 가능하고 CI로 강제되는 보안 경계를 중심으로 설계되었습니다.

- **엄격한 읽기 전용 텔레메트리:** `/proc`, `/sys`, RTD3 게이트가 적용된 `libnvidia-ml.so.1`, 읽기 전용 D-Bus 엔드포인트만 읽습니다. `/sys`나 하드웨어 제어 노드에 절대 쓰지 않습니다.
- **권한 상승 제로:** `root`, `sudo`, `CAP_SYS_RAWIO` 또는 Polkit 인증을 절대 요청하지 않습니다.
- **텔레메트리 서브프로세스 제로:** 셸, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps`를 절대 호출하지 않습니다.
- **`X-HostWaylandDisplay` 없음:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`에는 `X-HostWaylandDisplay`가 전혀 없습니다.
- **최소한의 Flatpak 샌드박스:** `--device=dri`만 사용하고(`--device=all`, `--filesystem=/sys/*`, `--filesystem=host`는 절대 사용하지 않음), `--share=network`는 `/proc/net/dev` 호스트 NIC 가시성으로만 엄격히 한정하며(외부로 나가는 소켓 없음), 알림은 추가 권한이 필요 없는 `org.freedesktop.portal.Notification`으로 전송합니다.

전체 Flatpak `finish-args` 감사 표, 위협 모델, 비공개 취약점 보고 SLA는 [`SECURITY.md`](./SECURITY.md)를 참고하세요.

---

## 기여 및 개발

기여를 환영합니다! 모든 풀 리퀘스트는 Pulse의 클린룸 독창성 규칙, SPDX 헤더, 아키텍처 불변 조건, 그리고 **개발자 원산지 증명서(Developer Certificate of Origin, `git commit -s`)**를 따라야 합니다.

### 빠른 검증 명령

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### 워크스페이스 크레이트 경계

| 크레이트 | 라이선스 | 범위 및 허용 의존성 |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | 헤드리스 3계층 Linux 텔레메트리 엔진(`Hot` / `Warm` / `ColdPush`, 8개 하드웨어 도메인, `RingBuffer`). `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io`, `blocking` 의존성 **없음**. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | 버전이 지정된 `cosmic-config` v1(RON) 스키마, 3계층 RGBA/WCAG 테마, `DeviceCapabilities`, `TopBarFitPlan`/`PollPlan`. `cosmic-config`(`macro`), `serde`, `ron`, `pulse-telemetry`에**만** 의존. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | COSMIC 패널 애플릿 바이너리: `pulse-poller`, 흔들림 없는 상단 바, 440 px Frosted-Glass Bento 개요, 7개 탭, 설정 및 색상 스튜디오, 포털 알림, 11개 로캘 Fluent UI. |

### 센서 수집기 또는 번역 추가

- **새 하드웨어 센서 / 수집기:** `crates/pulse-telemetry`에 단위 테스트를 갖춘 순수 읽기 전용 파서를 구현하고(적절한 `Hot` / `Warm` / `ColdPush` 계층을 선택하고 서브프로세스/쓰기가 전혀 없음을 확인), 필요한 기능 플래그는 `pulse_config::DeviceCapabilities`로 노출하고, UI 화면은 `fl!()` 키로 연결한 뒤 `cargo run --release -p pulse-telemetry --all-features --example dump`로 실측 벤치마크를 수행하세요.
- **새 번역 또는 번역 개선:** `i18n/<locale>/cosmic_ext_applet_pulse.ftl`의 Fluent 카탈로그(또는 `docs/i18n/<locale>/`의 문서 번역본)를 편집하고, 브랜드/상표 용어는 원문 그대로 유지한 뒤 `just check-i18n && just test`를 실행하세요.

### 문서 색인

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — 개발 환경 설정, 크레이트 경계, 불변 조건, 현지화 가이드, DCO 정책
- [`SECURITY.md`](./SECURITY.md) — 위협 모델, 전체 Flatpak `finish-args` 감사, 취약점 보고
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Pop!_OS 26.04 실측 벤치마크, 스레드 목록, `strace` 감사, 20× 누수 증명
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — 릴리스 및 배포 체크리스트(GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — 전체 릴리스 기록

---

## 라이선스 및 상표 고지

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`**는 **GNU General Public License v3.0 only (`GPL-3.0-only`)**에 따라 라이선스가 부여됩니다 — [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0)을 참고하세요.
- **`crates/pulse-telemetry`**와 **`crates/pulse-config`**는 **Mozilla Public License 2.0 (`MPL-2.0`)**에 따라 라이선스가 부여됩니다 — [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0)을 참고하세요.

COSMIC™은 System76, Inc.의 상표입니다. Pulse(`cosmic-ext-applet-pulse`)는 독립적인 커뮤니티 프로젝트이며 System76, Inc.와 제휴하거나 System76, Inc.의 보증을 받지 않았습니다. [`NOTICE`](../../../NOTICE)를 참고하세요.

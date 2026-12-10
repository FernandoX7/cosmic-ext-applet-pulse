<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — 성능 및 릴리스 강화 감사

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <strong>한국어</strong> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

이 문서는 **Pulse v0.1.0**(`cosmic-ext-applet-pulse`)에 대한 Pop!_OS COSMIC 26.04 실시간 프로덕션 성능, syscall, 메모리/스레드 누수 및 복원력 감사 결과를 기록합니다. 아래의 모든 수치는 `cosmic-panel` 내부의 실제 하드웨어에서 실증적으로 측정되었으며, 추정되거나 외삽된 값은 하나도 없습니다.

---

## 1. 테스트 하드웨어, OS 및 빌드 환경

| 구성 요소 | 검증된 값 |
| :--- | :--- |
| **시스템** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24코어 / 24스레드) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, 드라이버 `595.104.02`, PCI 런타임 PM `active` / `control=on`) |
| **메모리** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM (`zram0`) |
| **디스플레이** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **200% HiDPI 배율**) |
| **OS 및 커널** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **패널** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **툴체인** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **GUI / 런타임 고정 버전** | `libcosmic 1.0.0` 및 `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (`tiny-skia` 소프트웨어 렌더러, `wgpu` 없음), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (Tokio 전용), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **할당자 / 런타임 보호** | 시작 시 `mallopt(M_ARENA_MAX, 2)`, 팝오버 닫기 시 `malloc_trim(0)`, `TOKIO_WORKER_THREADS=1` |

### 릴리스 바이너리 감사 (`cargo build --release -p cosmic-ext-applet-pulse`)

워크스페이스 `[profile.release]` 설정으로 빌드되었습니다: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (x86_64에서 `clang + mold` 사용).

| 지표 | 강화 전 기준 (`99d013f`) | 최종 릴리스 (`86c0533`) | 차이 |
| :--- | :--- | :--- | :--- |
| **디스크 크기 (스트립됨, Fluent i18n 포함)** | `21,453,792` B (`20.46 MiB`, 1,268개 키) | **`21,491,552` B (`20.50 MiB`, 1,276개 키)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, `.rodata` 포함)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **바이너리 형식 (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | 동일 |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **네이티브 `.deb` (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | 검증됨 (`dpkg-deb -I/-c`) |
| **동적 공유 라이브러리 (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (`libvulkan` **없음**, `libEGL`/`libGL` **없음**, 하드 링크된 `libnvidia-ml` **없음**) | 새 의존성 없음 |

> **바이너리 풋프린트 참고:** 전체 패널 공간 예산 엔진(`pulse_config::budget`), 상단 바 공간 예산 스튜디오 UI(`숨김 — 공간 부족` 배지, 실시간 예산 미터, 프리셋 폭 카드), 양자화된 선택적 `TabChartCaches` 무효화, 즉시 `PackageOnly` 코어별 FD 해제(`86c0533`), 그리고 8개의 새 Fluent 키가 추가되었음에도 공유 스타일 프리미티브(`widgets/primitives.rs`), 통합 `ChartProgram` 디스패치, `.sort_unstable_by` 덕분에 순 릴리스 증가는 **`+36.9 KiB` (`+0.18%`)** 로 억제되었습니다. 아래의 전체 실시간 유휴/`strace`/20×/열린 팝오버 측정값은 `5e87307`에서 기록되었으며, 닫기 직후 즉시 `114 → 83` FD 감소는 `86c0533`에서 5회 실시간 사이클에 걸쳐 직접 현장 점검했습니다. 이후 진행된 Wave-1 11개 로캘 국제화 및 `DeviceCapabilities` 적용 후 릴리스 풋프린트(`22,417,632` B / `21.38 MiB` 바이너리, `6,537,296` B / `6.23 MiB` `.deb`, 검증된 키 `14,289`개 / 로캘당 `1,299`개)와 실시간 `de_DE.UTF-8` 닫힘 유휴 감사는 [9절](#9-11개-로캘-국제화-및-devicecapabilities-릴리스-풋프린트)을 참고하세요.

---

## 2. 요약 — 목표 예산 대 실측 결과 (`5e87307`)

| 감사 항목 | 목표 예산 | 실측 결과 (`5e87307`) | 상태 |
| :--- | :--- | :--- | :---: |
| **닫힌 유휴 스레드 (비 GPU / RTD3)** | `<= 8` 스레드 (`TOKIO_WORKER_THREADS=1`) | **`8` 스레드** (120초 동안 최소 `8` / 최대 `8`) | PASS |
| **닫힌 유휴 스레드 (활성 D0 NVML)** | 정확한 활성 D0 차이 문서화 | **`9` 스레드** (`+1` `cuda0000b00002d` NVIDIA 드라이버 스레드) | PASS |
| **닫힌 유휴 RSS (비 GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FD) | PASS |
| **닫힌 유휴 RSS (활성 D0 NVML)** | 정확한 활성 D0 차이 문서화 | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` NVIDIA 드라이버 차이; `464 kB` Shmem; `74` FD) | PASS |
| **공간 부족으로 숨긴 GPU의 NVML 제로 증명** | 활성 상태에서 숨긴 GPU 항목은 NVML `0 kB` 로드 | **NVIDIA/CUDA `.so` 매핑 `0`개 (`0 kB`)**, **`8` 스레드**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FD | PASS |
| **닫힌 유휴 CPU (120 s, 비 GPU)** | 1코어의 `< 0.5%` | 1코어의 **`0.0833%`** (`120.001 s` 동안 `10` 틱 — 기준 `0.1083%` 대비 **`-23.1%`**) | PASS |
| **닫힌 유휴 CPU (120 s, 활성 D0 NVML)** | 1코어의 `< 0.5%` | 1코어의 **`0.1083%`** (`120.001 s` 동안 `13` 틱 — 기준 `0.1250%` 대비 **`-13.4%`**) | PASS |
| **`zbus 6` 스레드 정책** | `zbus 6` `async-io` / `blocking` 스레드 `0`개 | **`Cargo.lock` + `strace`로 검증됨**: `zbus 6.6.0`은 엄격한 Tokio 전용이며, 유일한 `async-io` + `blocking-1` 쌍은 업스트림 `libcosmic` `a11y`(`accesskit_unix@6c20249` → `zbus 5.19.0`) 소속 | PASS |
| **텔레메트리 서브프로세스 `execve` 호출** | `strace`에서 텔레메트리 서브프로세스 `0`건 | 사례 A `62.67 s` 및 사례 B `32.64 s` 정상 상태에서 **`0`** (전체 수명 동안 텔레메트리 서브프로세스 `0`건) | PASS |
| **고빈도 `timerfd` 다시 그리기 루프** | 10–30 ms `timerfd` 루프 `0`건 | 사례 A `62.67 s` 및 사례 B `32.64 s` 정상 상태에서 `timerfd_settime` 호출 **`0`** | PASS |
| **20× 팝오버 열기/닫기 누수 증명** | 스레드/SHM/FD 누수 `0`; 즉시 FD 감소 및 `malloc_trim(0)` | **20/20 검증 (`5e87307`) + 5/5 즉시 FD 현장 점검 (`86c0533`)**: `9 ↔ 10 ↔ 9` 스레드, `464 ↔ 10,976 ↔ 464 kB` SHM, **`+0.3 s`에 즉시 `114 → 83` FD** (중간 `107` 스냅샷 `0`회), 닫기당 `~12.2 MiB` 회수 | PASS |
| **열린 팝오버 CPU (440 px @ 200% HiDPI)** | 모든 화면에 걸친 솔직한 실측 | **`2.53%`** 개요 (`2.87%` 대비 `-11.8%`), **`1.00%`** 일시정지 (UI `0.25%`), 7개 탭 **`0.58%–3.00%`** (**GPU `-31.6%`**, **저장소 `-46.4%`**, **전원 `-30.1%`**, **메모리 `-13.0%`**), **`0.60%`** 설정 | PASS |
| **P0 패널 오버플로 및 방향 스트레스 테스트** | `cosmic-panel` 멈춤, 충돌 또는 팝업 오류 없음 | **100% PASS**: 5개 프리셋 전체 + 8개 모듈 @ 큰 글꼴 (`1,511/540 px · 6개 숨김`) + 설정을 연 채 `Top→Left→Bottom→Right→Top`; 패널 PID `3710690` 불변, 팝업 로그 오류 `0` | PASS |
| **스트레스: 빠른 테마 / 방향 / 손상된 RON** | 충돌, 패닉, 스레드/FD 누수 없음 | **모두 PASS**: COSMIC 테마 전환 25회, 패널 방향 전환 8회, 콜드 스타트 및 핫 리로드 손상 RON 복구 | PASS |

---

## 3. 닫힌 패널 120초 유휴 감사

실시간 `cosmic-panel` 내부에서 기본 닫힘 폴링 주기 `2000 ms`(`closed_poll_ms = 2000`)로 인위적인 마우스/키보드 입력 없이 두 개의 깔끔한 120초 유휴 구간을 기록했습니다.

- **사례 A (비 GPU 상단 바):** CPU(스파크라인 + 패키지 온도), 메모리(% + 막대), 네트워크 항목이 활성화된 `PerformancePro` 구성으로, GPU 항목을 제외하여 `PollMask`가 `GPU_NVML`을 빼고 `libnvidia-ml.so.1`이 `dlopen`되지 않도록 했습니다. 활성 외장 NVIDIA GPU가 없는 시스템이나 dGPU가 PCI D3cold로 절전 중인 하이브리드 노트북을 대표합니다.
- **사례 B (활성 D0 NVIDIA GPU):** RTX 5090 Laptop GPU가 활성 PCI D0(`runtime_status = active`)에 머무는 Bonobo WS에서의 기본 출고 설정 `PulseConfig::default()`(`PerformancePro`: CPU + GPU + 메모리 + 네트워크).

### 메모리, 스레드, FD 및 120초 CPU 비교 (`5e87307`)

| 지표 | 사례 A: 비 GPU (`PID 3885161`) | 사례 B: 활성 D0 NVML (`PID 3886162`) | 활성 D0 NVML 차이 | 강화 전 기준 (사례 A / 사례 B) |
| :--- | :---: | :---: | :---: | :---: |
| **감사 기간** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120초 유휴 CPU (1코어)** | **`0.0833%`** (`10` 틱: `5u` + `5s`) | **`0.1083%`** (`13` 틱: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **메인 스레드 컨텍스트 스위치 / 초** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(이전 기준은 모든 스레드 합계: `10.86` / `11.22 /s`)* |
| **VmRSS (시작 → 종료)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (비례 상주 크기)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (개인 힙 / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (공유 코드 / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (더 넓은 GPU 항목) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **스레드 (최소 / 최대 / 종료)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **열린 파일 디스크립터 (최소 / 최대 / 종료)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **매핑된 NVIDIA/CUDA `.so` (`smaps`)** | `0 kB` (`0` 매핑) | `5,628 kB` 파일 RSS (`11` 매핑: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | 정확한 드라이버 비용 | 동일 |

### 공간 부족으로 숨긴 GPU의 NVML 제로 증명 (`PID 3884294`)

패널이 닫혀 있는 동안 **활성화된** 뒤쪽 GPU 항목이 패널 공간 부족으로 숨겨질 때 `pulse_config::TopBarConfig::required_poll_plan_for_fit`이 `PollMask::GPU_NVML`을 제외하는지 검증하기 위해, 5개 모듈 `Large` 글꼴 레이아웃(`CPU | Memory | Network | Storage | GPU`, 여기서 `CPU`와 `Memory`가 `540 px` 패널 상한을 채우고 활성화된 `GPU` 항목은 공간 부족으로 숨겨짐)으로 Pulse를 새로 실행했습니다.

| 지표 | 실측 결과 (`PID 3884294`, 닫힌 상태 6틱 안정화 후) | 판정 |
| :--- | :--- | :---: |
| **`/proc/<pid>/smaps` NVIDIA / CUDA / NVML 매핑** | **매핑 `0`개 (가상 크기 `0 kB`, RSS `0 kB`)** | **PASS — NVML `dlopen` 없음** |
| **스레드** | **`8`** (`cuda0000b00002d` 워커 스레드 생성 안 됨) | **PASS** |
| **VmRSS / PSS / RssShmem / 열린 FD** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FD | **PASS** |

> **활성 D0 NVML이 약 20 MiB RSS를 추가하는 이유:** Pulse 자체는 GPU 버퍼를 전혀 할당하지 않지만, NVIDIA의 `libnvidia-ml.so.595.104.02`가 `libcuda.so.595.104.02`를 끌어들이며, 이 라이브러리가 `5.50 MiB`의 공유 코드와 `~16 MiB`의 드라이버 개인 `.bss`/힙을 매핑하고 `cuda0000b00002d` 이벤트 스레드 1개를 생성합니다. GPU 항목이 비활성화되었거나 패널 공간 부족으로 숨겨졌거나 모든 NVIDIA GPU가 PCI D3cold로 런타임 절전 중(`rtd3_sleep_guard = true`)이면 Pulse는 `Nvml::init()`을 완전히 건너뛰므로 NVIDIA 라이브러리가 전혀 매핑되지 않고 닫힌 유휴 상태는 **`8` 스레드 / `28.4–29.2 MiB` RSS (`24.1–24.9 MiB` PSS)** 를 유지합니다.
>
> **i18n 도입 전 기준 대비 솔직한 RSS 참고:** i18n 도입 전 기준(`27.38 MiB` 사례 A / `47.45 MiB` 사례 B)과 비교하면 콜드 스타트 닫힘 RSS는 내장된 1,276키 Fluent 현지화 번들과 공간 예산/선택 캐시 상태 때문에 약 `1.8 MiB`(`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) 증가했으나, **120초 닫힌 유휴 CPU는 `-23.1%`(사례 A)와 `-13.4%`(사례 B) 감소**했고 닫힌 Wayland SHM도 **`-16`~`-24 kB`** 감소했습니다.

---

## 4. 전체 `/proc/<pid>/task/*/comm` 스레드 내역

`/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, `strace -f`의 `clone3`/`prctl(PR_SET_NAME)` 시작 추적, 그리고 `Cargo.lock` 의존성 그래프를 통해 검증되었습니다.

| # | 스레드 `comm` | `wchan` (유휴) | 사례 A (120초 CPU) | 사례 B (120초 CPU) | 정확한 출처 및 역할 |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` 틱) | `0.075%` (`9` 틱) | 메인 `winit`/`iced`/`tiny-skia` UI 및 Wayland 이벤트 루프 |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | 단일 Tokio 런타임 워커 (`TOKIO_WORKER_THREADS=1`); `cosmic-config` 감시기 및 지연 Cold 계층 `zbus 6.6.0` 실행 |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | `libcosmic` / `sctk` `calloop` Wayland `cosmic_panel_applet` 프로토콜 스레드 (`strace`에서 `cosmic_panel_applet` 레지스트리 이벤트 수신 확인) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | `iced_winit` / `window_clipboard`가 생성하는 `smithay-clipboard 0.8.0` Wayland 데이터 장치 스레드 |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` 틱) | `0.042%` (`5` 틱) | Pulse의 유일한 전용 OS 텔레메트리 스레드 (`mpsc::recv_timeout`으로 폴링 사이에 깔끔하게 대기; 추가 타이머 스레드 없음) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | `org.a11y.Status.ScreenReaderEnabled`를 감시하는 업스트림 `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) AT-SPI2 어댑터 스레드 |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | #6(`accesskit_unix@6c20249` → `atspi` → `zbus 5`)에 의해서만 생성되는 업스트림 `zbus 5.19.0` 블로킹 풀 스레드 |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` 틱) | `0.000%` (`0` 틱) | #6(`accesskit_unix@6c20249` → `atspi` → `zbus 5`)에 의해서만 생성되는 업스트림 `zbus 5.19.0` `async-io` 리액터 스레드 |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(없음)* | `0.000%` (`0` 틱) | **활성 D0 NVIDIA 전용:** PCI 버스 `0000:02`용 `libcuda.so.595.104.02` 내부 드라이버 이벤트 스레드 |
| 10 | `tokio-rt-worker` *(임시, 팝오버 열림 시에만)* | `ep_poll` | *(없음)* | *(없음)* | **팝오버 열림 시에만:** `libcosmic` `activation_token_subscription` Wayland 핸들러 스레드(Tokio에서 `std::thread::spawn`으로 `tokio-rt-worker` `comm` 상속); 팝오버가 닫힐 때마다 `token_tx = None`으로 깔끔하게 종료 |

### `zbus 6` Tokio 전용 검증 (`Cargo.lock`)

`Cargo.lock`을 직접 검사한 결과 Pulse 자체 D-Bus 스택에는 `async-io`나 `blocking` 의존성이 **전혀 없음**을 확인했습니다.
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (`zbus_macros`, `zbus_utils`에만 의존; Pulse의 단일 Tokio 워커에서만 실행).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (`async-io` + `blocking`에 의존). 이 업스트림 `libcosmic` `a11y` 의존성이 #6–#8 스레드의 유일한 출처입니다.

### 영구 Hot 계층 `OwnedFd` 검증 (사례 A, `55` FD)

사례 A 실행 중 `/proc/3885161/fd`를 검사한 결과 느린 `hwmon` 버스(`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`)에 영구 FD가 **단 하나도 없음**을 확인했습니다.
- Hot 계층 `/proc` 및 `/sys` 영구 `OwnedFd`: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — 단일 패키지 센서만), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}`, NIC별 `{operstate,carrier}` 노드.
- 런타임 FD: `eventfd` `10`개, `eventpoll` `8`개, `socket` `4`개, `timerfd` `4`개(모두 비활성), `pipe` `3`개, SHM/memfd `5`개.

---

## 5. `strace` 정상 상태 Syscall 감사

Pop!_OS는 `kernel.yama.ptrace_scope = 1`이 기본이므로, 추적 없는 120초 CPU 측정과 분리된 전용 실행에서 `cosmic-panel` 내부의 `cosmic-ext-applet-pulse` 직계 부모로 `strace -f -ttt -T`를 실행했습니다(`sudo` 없이 100% YAMA 준수, 상속된 `WAYLAND_SOCKET` FD 보존). 순수한 정상 상태 닫힘 패널 활동만 분리하기 위해 시작/초기화 구간의 처음 `15.0 s`는 제외했습니다.

### 사례 A — 비 GPU 닫힘 유휴 (`62.67 s` 정상 상태 구간: `t = 15.0 s .. 77.67 s`)

- **총 syscall:** `62.67 s` 동안 `3,020`회 = 8개 스레드 전체에서 **`48.19 syscalls/sec`** (강화 전 기준 `48.45/s` 대비)
- **정상 상태 `execve` / `execveat`:** **`0`** (전체 수명 동안 텔레메트리 서브프로세스 `0`건; 시작 시 발생한 유일한 `execve`는 업스트림 `winit-wayland`/`sctk-adwaita`의 글꼴/포털 조회인 `dbus-send`, `gsettings`, `fc-match`)
- **정상 상태 `timerfd_settime`:** **`0`**
- **정상 상태 NVML `ioctl`:** **`0`** (열린 `/dev/nvidia*` FD `0`개)

| Syscall | 호출 횟수 (`62.67 s`) | 초당 호출 | 역할 |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Hot 계층 영구 `OwnedFd` 텔레메트리 읽기 |
| `futex` | 724 | 11.55 | `pulse-poller`의 `mpsc::recv_timeout(2s)` 대기 + 뮤텍스 인계 |
| `read` | 313 | 4.99 | Eventfd/파이프 깨어남 (`EAGAIN` 논블로킹 비우기) |
| `epoll_ctl` | 251 | 4.01 | `calloop` / `winit` 이벤트 루프 등록 |
| `epoll_pwait` | 251 | 4.01 | 메인 UI + `sctk` + `smithay-clipboard` 유휴 대기 |
| `write` | 196 | 3.13 | Eventfd 깨어남 알림 |
| `epoll_wait` | 140 | 2.23 | Tokio 워커 + `accesskit_unix` 유휴 대기 |
| `recvmsg` | 126 | 2.01 | Wayland 소켓 읽기 |
| `brk` | 60 | 0.96 | 소규모 glibc 힙 조정 (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **정확한 2.0 s 닫힌 패널 Wayland 프레임 커밋 (`62.67 s` 동안 `31`회)** |
| `madvise` | 18 | 0.29 | 힙 페이지 회수 |
| `openat` | 10 | 0.16 | **Warm 계층 `/sys/class/net/<nic>/speed`를 `6.0 s`마다 1회 읽기** |
| `close` | 10 | 0.16 | Warm 계층 NIC 속도 확인에 대응하는 닫기 |
| `mprotect` | 2 | 0.03 | 할당자 페이지 보호 속성 갱신 |

### 사례 B — 활성 D0 NVML 닫힘 유휴 (`32.64 s` 정상 상태 구간: `t = 15.0 s .. 47.64 s`)

- **총 syscall:** `32.64 s` 동안 `1,849`회 = 9개 스레드 전체에서 **`56.64 syscalls/sec`** (`pread64` `602`회, `openat`/`close` `21`회, `sendmsg` `16`회 = `0.49 /s`)
- **정상 상태 `execve`:** **`0`** | **정상 상태 `timerfd_settime`:** **`0`**
- **NVML `ioctl` 주기 (ADR 0003 증명):** **`32.64 s` 동안 `2`회 (`0.061 /s`)** — GPU 사용률 `0%` 샘플이 `3`회 연속된 후 **ADR 0003 15초 유휴 백오프**가 활성 D0 NVML 쿼리를 `2 s`마다에서 `15 s`마다 1회로 낮추어 커널 PCI 런타임 PM이 방해받지 않고 D3cold에 진입할 수 있음을 실증적으로 확인했습니다.

---

## 6. 20× 팝오버 열기/닫기 누수 증명

### 방법론

기본 구성으로 새로 시작한 `5e87307` Pulse 인스턴스(`PID 3886162`, 활성 D0 RTX 5090 활성화)에서 `/dev/uinput`(표준 시트 ACL 아래의 `python3-evdev` 가상 절대 포인터, root/`sudo` 없음)을 사용해 `cosmic-comp` → `cosmic-panel`로 실제 Wayland 포인터 클릭을 전송해 실시간 구동했으며, 이어서 최종 `86c0533`(`PID 3917621`)에서 5사이클 즉시 FD 현장 점검을 수행했습니다.
1. 커서를 중립 좌표로 이동한 뒤 상단 패널의 Pulse CPU 항목을 클릭하여 `440 px` Frosted-Glass Bento 팝오버를 엽니다.
2. 열림 상태를 자동으로 검증(`RssShmem > 4,000 kB` 및 `Threads >= 10`)하고, 열림 상태(`+1.5 s`)를 샘플링하여 `/proc/<pid>/{status,smaps_rollup,fd}`를 기록합니다.
3. 팝오버 헤더의 닫기(`×`) 버튼을 클릭하여 닫습니다.
4. 닫힘 상태를 자동으로 검증(`RssShmem < 1,000 kB` 및 `Threads == 9`)하고, 닫기 직후(`+0.3 s` — `malloc_trim(0)`, Wayland 스레드 종료, FD 감소 확인)와 닫기 안정화 후(`+1.5 s`)를 샘플링하여 `/proc/<pid>/{status,smaps_rollup,fd}`를 기록합니다.
5. **20회 연속 사이클**(`20/20` 열기 검증, `20/20` 닫기 검증)을 반복한 뒤 닫힌 상태로 `+5.0 s` 안정화합니다.

### 누수 증명 표 (`PID 3886162`, 강화 후 `5e87307`)

| 체크포인트 | VmRSS | RssAnon | RssShmem | PSS | 스레드 | 열린 FD (+0.3 s → +1.5 s) | 비고 |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **기준 (열기 0회, 닫힘)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | 첫 팝오버 열기 전 콜드 닫힘 상태 |
| **사이클 1 — 열림** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` 토큰 스레드, `+10.27 MiB` 2× HiDPI SHM, 지연 `zbus 6` + `AllCores` FD |
| **사이클 1 — 닫힘** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `malloc_trim(0)` + SHM 해제로 `-12,292 kB` 회수; 1회성 지연 `zbus 6` / Warm 계층 FD `+9` |
| **사이클 5 — 열림** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | 동일한 `10` 스레드, `10,976 kB` SHM, `114` FD |
| **사이클 5 — 닫힘** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | 사이클 1 대비 스레드/SHM/FD 차이 `0` |
| **사이클 10 — 열림** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | 동일한 `10` 스레드, `10,976 kB` SHM, `114` FD |
| **사이클 10 — 닫힘** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | 감속하는 RSS 평탄화 (5사이클 동안 `+128 kB`) |
| **사이클 15 — 열림** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | 동일한 `10` 스레드, `10,976 kB` SHM, `114` FD |
| **사이클 15 — 닫힘** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | 사이클 10–15 동안 단 `+32 kB` |
| **사이클 20 — 열림** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | 동일한 `10` 스레드, `10,976 kB` SHM, `114` FD |
| **사이클 20 — 닫힘** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **20사이클 전체에서 스레드 누수 `0`, SHM 누수 `0 kB`, FD 누수 `0`** |
| **20× 이후 안정화 (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 사이클 검증됨; 사이클 1→20 총 `+552 kB` (기준 `+640 kB`보다 `-88 kB` 더 조밀)** |

### 누수 분석
- **스레드 누수 제로 (20/20 사이클에서 `9 → 10 → 9`):** `PulseApplet::subscription`이 `self.nav.popup` 기준으로 `activation_token_subscription`을 게이팅하고 `finish_popup_close()`에서 `self.token_tx = None`을 해제함으로써, 닫힐 때마다 `libcosmic`의 Wayland 활성화 토큰 핸들러 스레드가 깔끔하게 종료됨을 입증합니다.
- **Wayland SHM 누수 제로 (20/20 사이클에서 `464 → 10,976 → 464 kB`):** 모든 `destroy_popup`마다 `10.27 MiB` `softbuffer` 팝업 버퍼 할당 전체가 반환됩니다.
- **닫기 직후 즉시 FD 정리 (`+0.3 s`에 즉시 `114 → 83`, `86c0533`에서 검증):** `5e87307`에서는 Wayland 서피스 FD가 즉시 내려가고(`+0.3 s`에 `114 → 107`) `CpuCollector`가 다음 스윕에서 24개의 코어별 `coretemp` FD를 닫았습니다(`+1.5 s`까지 `107 → 83`). `86c0533`(`CpuCollector::set_coretemp_mode(PackageOnly)`가 다음 폴링을 기다리지 않고 즉시 `close_core_fds()`를 호출) 적용 후 `PID 3917621`에서 실시한 5사이클 실시간 현장 점검에서는 **`5/5` 사이클 모두 `+0.3 s`에 즉시 `114 → 83` FD** 를 확인했습니다(중간 `107` 스냅샷 `0`회, `9 ↔ 10 ↔ 9` 스레드, `464 ↔ 10,976 ↔ 464 kB` SHM, `cosmic-panel` PID `3710690` 불변, 팝업 로그 오류 `0`). 비온도 탭(GPU, 저장소, 메모리, 네트워크, 전원, 설정)으로 전환해도 즉시 `114 → 90` FD로 떨어집니다.
- **`malloc_trim(0)`을 통한 점근적 RSS 평탄화:** 닫을 때마다 닫힌 RSS가 즉시 **`~12.2 MiB`** 떨어집니다. 사이클 1 닫힘(`52,300 kB`)에서 사이클 20 닫힘(`52,852 kB`)까지의 잔여 `+552 kB` 차이는 기록 링 버퍼와 `cosmic-text` 글리프 캐시가 안정화되면서 깔끔하게 감속합니다(사이클 1–5 `+300 kB` → 5–10 `+128 kB` → 10–15 `+32 kB` → 15–20 `+92 kB`).

---

## 7. 복원력 스트레스 테스트

### 7.1 빠른 COSMIC 테마 전환
실시간 패널 `PID 3509237`에서 데스크톱 테마 구성(`com.system76.CosmicTheme.{Mode,Dark,Light}`)을 **라이트**, **다크**, **고대비(`is_high_contrast = true`)**, **Frosted Glass 끔/켬(`frosted_applets = false/true`, `frosted = Low/High`)**, **사용자 지정 강조색(`#FF9F1CFF` 호박색 / `#2EC4B6FF` 에메랄드)** 사이에서 빠르게 전환했습니다(2회 검증 실행에 걸쳐 총 25회 전환, `0.7–0.8 s` 간격).
- **충돌 / 재시작 횟수:** `0` (25회 전환 전체에서 `same_pid = true`)
- **스레드 / FD / SHM 안정성:** 모든 전환 내내 흔들림 없이 `9` 스레드, `74` FD, `488 kB` SHM 유지
- **RSS 범위:** 기준 `48,916 kB` → 복원 후 `49,016 kB` (25회 전체 테마 다시 로드에 걸쳐 총 `+100 kB`)

### 7.2 가로 ↔ 세로 패널 방향 전환
`PID 3509237`에서 `com.system76.CosmicPanel.Panel/v1/anchor`를 `Top → Left → Bottom → Right → Top` 순서로 2바퀴 완전히 순환했습니다(총 `8`회 전환, 각 `1.5 s` 유지).
- **충돌 / 레이아웃 꼬임 횟수:** `0` (8회 전환 전체에서 `same_pid = true`)
- **리소스 안정성:** 모든 가로 및 세로 방향에서 동일한 `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` 스레드, `74` FD 유지.

### 7.3 손상 및 불완전 RON 구성 복구
1. **콜드 스타트 손상 테스트:** Pulse를 중지한 뒤 `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`에 손상된 RON 파일을 기록했습니다.
   - `top_bar`: 구조체 중간이 잘린 파일 (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: 잘못된 구문 (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: 타입 불일치 (`"not_a_u64_interval"`)
   - `units`: **유효한** 부분 키 (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **결과:** Pulse가 깔끔하게 콜드 스타트(`PID 3540951`)하여 손상된 키는 `PerformancePro` 기본값으로 대체하면서도 **유효한 `units`는 보존**했으며(실시간 패널에서 `°F`와 `Kbps` 표시를 육안 확인), 10초 점검 동안 안정적으로 실행되었습니다(`0.10%` CPU, `48,752 kB` RSS, `9` 스레드, `74` FD, `journalctl` 패닉 `0`).
2. **실시간 핫 리로드 손상 테스트:** `PID 3540951` 실행 중에 잘못된 `alerts`(`CORRUPT_HOT_WRITE(((`)와 오버플로하는 `open_poll_ms`(`42949672959999999999999999`)를 `v1/`에 직접 기록했습니다.
   - **결과:** 충돌 `0`(`same_pid = true`), 일정한 `9` 스레드 및 `74` FD, `48,884 kB` RSS, `journalctl` 패닉 `0`.

### 7.4 P0 패널 오버플로 및 방향 멈춤 스트레스 테스트 (`5e87307`)
`X-OverflowMinSize=1`이 설치되고 `cosmic-panel` PID `3710690`이 실행 중인 상태에서 Pulse의 **설정 → 상단 바** 팝오버를 열고 다음 전 과정 동안 계속 열어 두었습니다.
1. **5개 원클릭 프리셋**(*미니멀리스트*, *퍼포먼스 프로*, *온도 감시*, *전원 바*, *마이크로 링 전용*)을 순서대로 실시간 클릭.
2. **8개 모듈 `Large` 글꼴 스트레스 레이아웃** (`1,511 / 540 px · 공간 부족으로 6개 숨김`)을 적용하여, 상단 바의 능동적 숨김 동작(`540 px` 상한 안에 `2/8` 항목이 깔끔하게 렌더링됨)과 설정 내부의 호박색 `숨김 — 공간 부족` 모듈 배지를 육안 확인.
3. 설정을 열어 둔 채로 **4방향 실시간 패널 순환** (`Top → Left → Bottom → Right → Top`).
4. 스트레스 테스트 후 응답성 점검: 패널 시계가 정상적으로 흘렀고(`03:48:59 → 03:49:01`) Pulse를 클릭하면 팝오버가 깔끔하게 열리고 닫혔습니다(`4,304 ↔ 14,816 kB` SHM).
- **결과: 100% PASS.** `cosmic-panel` PID `3710690`은 한 번도 바뀌지 않았고, `journalctl --user`에 `No parent surface found for popup`이 **`0`** 건, `surface missing from known popups`가 **`0`** 건 기록되었으며, 멈춤이나 애플릿 충돌은 전혀 발생하지 않았습니다.

---

## 8. 열린 팝오버 CPU 및 `libcosmic` `Autosize` 분석 (`5e87307`)

호버 노이즈를 없애기 위해 커서를 `(40, 1200)` 중립 위치에 둔 채 `PID 3886162`(논리 폭 `440 px` = 200% HiDPI 배율에서 물리 `880 px`, Frosted Glass 활성, 활성 D0 RTX 5090, `open_poll_ms = 1000`)에서 실시간 측정하여 강화 전 `99d013f` 기준과 직접 비교했습니다.

| 팝오버 화면 | 구간 | 강화 후 CPU (`5e87307`) | 강화 전 기준 | 차이 | 메인 UI / `pulse-poller` | VmRSS (`PSS`) | RssShmem | 스레드 / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **개요 (실시간 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **개요 (일시정지 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **CPU 탭 (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **GPU 탭 (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **센서 / 팬 탭 (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **저장소 탭 (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **메모리 탭 (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **네트워크 탭 (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **전원 탭 (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **설정 스튜디오** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **탭 종료 후 닫힘 (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### 열린 팝오버 CPU 및 `libcosmic` `Autosize`에 대한 솔직한 분석
1. **상세 탭과 개요 전반의 실질적인 선택적 캐시 이득:** 매 1 Hz 틱마다 무조건 `clear_all()`하던 방식을 양자화된 활성 탭 `TabChartCaches` 무효화로 바꾸고, `OverviewChartCaches`를 `TabId::Overview`로 제한하고, 코어별 그리드 채우기를 일괄 처리하고, 평탄한 스파크라인 구간을 병합한 결과 실시간 CPU가 **저장소에서 `-46.4%` (`1.25% → 0.67%`)**, **GPU에서 `-31.6%` (`1.58% → 1.08%`)**, **전원에서 `-30.1%` (`0.83% → 0.58%`)**, **메모리에서 `-13.0%` (`1.92% → 1.67%`)**, **개요에서 `-11.8%` (`2.87% → 2.53%`, UI 스레드 `-22.5%`)**, **센서에서 `-6.8%` (`2.50% → 2.33%`)** 절감되었으며, 실시간 공간 예산 시각화 도구를 추가했음에도 **설정 스튜디오는 `0.60%`로 완전히 동일하게 유지**되었습니다.
2. **유휴 시 `Autosize` 폭주 다시 그리기 루프 없음:** `libcosmic@3479b2fd`에서는 `popup_container()`가 팝오버를 `Autosize`(`src/widget/autosize.rs`)로 감싸며, `iced/winit/src/lib.rs:1423–1467`이 활성 창 업데이트 패스마다 `Event::Wayland(RequestResize)`를 주입해 `requested_size.cast::<u32>()`를 물리 서피스 크기와 비교합니다. 실시간 개요 텔레메트리를 일시정지하면 메인 UI 스레드가 `2.07%`에서 **`0.25%`**(`12.0 s` 동안 3틱)로 떨어져, Pulse의 고정 `440 px` 레이아웃(`POPUP_TARGET_WIDTH`)이 구성/크기 조정 피드백 루프를 절대 유발하지 않음을 확인했습니다.
3. **남은 `~2.1%` 실시간 개요 UI 비용의 원인:** Pulse가 패널 애플릿 내부에서 `~150–300 MiB`의 Vulkan/Mesa GPU 컨텍스트 RSS를 피하기 위해 의도적으로 `wgpu`를 비활성화했으므로, 매 `1 Hz` 텔레메트리 업데이트마다 논리 `440×~750`(200% HiDPI에서 물리 `880×~1500`) 반투명 Frosted-Glass Bento 대시보드를 `iced_tiny_skia`로 CPU에서 래스터화하고 `Autosize` 레이아웃 패스를 1회 수행한 뒤 `softbuffer` SHM으로 전송합니다. `libcosmic`은 사용자가 직접 보고 있는 동안에만 팝오버를 유지하므로, 팝오버를 닫는 순간 전체 데스크톱 부하는 즉시 **`0.083%–0.108%`** 로 돌아옵니다.
4. **활성 탭 리소스 게이팅의 종단 간 동작:** 개요/CPU/센서(`114` FD)에서 GPU, 저장소, 메모리, 네트워크, 전원 또는 설정으로 전환하면 24개의 `coretemp` `AllCores` FD가 즉시 해제되어 `114 → 90` FD로 줄어들며, `/proc/[pid]/stat`(`TOP_PROCS`)를 스캔하지 않는 탭에서는 `pulse-poller`가 `0.08%`까지 떨어집니다.

---

## 9. 11개 로캘 국제화 및 `DeviceCapabilities` 릴리스 풋프린트

1개 로캘 기준(`86c0533`) 이후 Pulse는 **`Cargo.lock` 의존성 변경 0건**(Flatpak `cargo-sources.json` 변경 없음)으로 마지막 두 v0.1.0 마일스톤을 완료했습니다.

1. **Wave-1 11개 로캘 현지화 (`cf39170` / `176def4`):** 10개의 완전한 LTR Fluent 카탈로그(`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; 당시 마일스톤 기준 총 내장 키 `14,036`개 / 로캘당 `1,276`개), 현지화된 `.desktop` 메타데이터, 실시간 440 px 시각 감사 다듬기를 추가했습니다.
2. **기기 간 `DeviceCapabilities` 강화 및 11개 로캘 AppStream 메타정보 (`5505ec6`..`1e0aec7`):** syscall 없는 `DeviceCapabilities` 모델링, 가시성 인식 상단 바 예산 계산(`fit_top_bar_to_budget_with_visibility`), Zswap/이중 배터리/DRM/ARM64 수집기 강화, `센서` 탭 이름 변경, `절전`(`Power Saver`) 및 `소프트웨어 디스플레이`(`Software Display`) 적응형 상태, 11개 로캘 `metainfo.xml`, 로캘당 순 `+23`개 Fluent 키(**검증된 총 키 `14,289`개; 로캘당 `1,299`개**)를 추가했습니다.

### 릴리스 바이너리 및 `.deb` 풋프린트 추이

| 지표 | 1개 로캘 기준 (`86c0533`) | Wave-1 11개 로캘 (로캘당 `1,276`키) | 최종 v0.1.0 (로캘당 `1,299`키, `1e0aec7`) | 1개 로캘 기준 대비 차이 |
| :--- | :---: | :---: | :---: | :---: |
| **스트립 바이너리 (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, `.rodata` 포함)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | 내장 FTL 카탈로그는 `.rodata`에 위치 |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **바이너리 SHA-256** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | 검증됨 (`just build-release`) |
| **네이티브 `.deb` (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **동적 공유 라이브러리 (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | 동일 | **동일 (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | 새 의존성 없음 |

> **`DeviceCapabilities` 적용 후 증분 비용:** Wave-1 11개 로캘 빌드(`22,297,312` B 바이너리 / `6,489,756` B `.deb`)와 비교했을 때, 기기 간 `DeviceCapabilities` 엔진, 강화된 수집기, 적응형 UI 상태, 11개 로캘에 걸친 `+253`개 Fluent 키(`14,036 → 14,289`), 11개 로캘 AppStream `metainfo.xml`이 추가한 크기는 스트립 릴리스 바이너리에 단 **`+120,320` B (`+117.50 KiB`, `+0.54%`)**, 압축 `.deb` 패키지에 단 **`+47,540` B (`+46.43 KiB`, `+0.73%`)** 뿐입니다.

### 비영어 실시간 닫힘 유휴 현장 점검 (`de_DE.UTF-8`, 콜드 스타트, 25초 완전 닫힘)

동일한 Bonobo WS의 `cosmic-panel` 내부에서 실시간 측정했습니다(`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, 활성 D0 RTX 5090이 포함된 기본 `PerformancePro` 구성, `25 s` 완전 닫힘).

| 지표 | 실시간 `de_DE.UTF-8` (`PID 1881378`) | 1개 로캘 활성 D0 기준 (사례 B) | 차이 |
| :--- | :---: | :---: | :---: |
| **GPU 상태** | 활성 D0 RTX 5090 (`0000:02:00.0`, `active`/`on`, 11개 매핑) | 활성 D0 RTX 5090 (11개 매핑) | 동일 |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **스레드 / 열린 FD** | **`9` 스레드 / `74` FD** | `9` 스레드 / `74` FD | **`0` / `0`** |

> **단일 로캘 힙 로드 확인:** 소폭의 **`+844 kB`** `RssAnon` 증가는 `LANGUAGE_LOADER`가 내장된 11개 카탈로그 전체가 아니라 활성 비영어 Fluent 번들 1개와 영어 대체 번들만 힙에 파싱함을 확인해 줍니다. `cosmic-panel` 내부에서 `de`, `ru`, `zh-Hans`, `ja`에 대해 수행한 실시간 시각 감사(패널 PID `3710690` 불변, 팝업 로그 오류 `0`, `cf39170` 및 `176def4` 이후 12/12 화면 검증)에서 440 px 잘림이나 원치 않는 줄바꿈이 전혀 없음을 확인했습니다.

---

## 10. 재현 가능한 감사 명령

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

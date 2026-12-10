# 보안 정책

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <strong>한국어</strong> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## 지원 버전

| 버전 | 지원 여부 |
| :--- | :--- |
| `0.1.x` | 예 |

보안 수정 사항은 현재 마이너 릴리스 라인에 백포트되어 GitHub Releases(`.deb`)와 `pop-os/cosmic-flatpak`(COSMIC Store)을 통해 배포됩니다.

---

## 보안 아키텍처 및 위협 모델

Pulse는 처음부터 Pop!_OS COSMIC™ 데스크톱을 위한 **최소 권한, 엄격한 읽기 전용** 하드웨어 텔레메트리 애플릿으로 설계되었습니다.

### 핵심 보안 불변 조건

1. **엄격한 읽기 전용 하드웨어 텔레메트리 (쓰기 금지, 권한 상승 금지):**
   - Pulse는 표준 비권한 Linux 커널 의사 파일시스템(`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), 동적으로 로드되는 `libnvidia-ml.so.1`(GPU가 이미 PCI D0 활성 상태일 때만 사용, D3cold GPU는 절대 깨우지 않음), 그리고 읽기 전용 D-Bus 속성/신호만 읽습니다.
   - Pulse는 `root`, `sudo`, Polkit 인증, `CAP_SYS_RAWIO` 또는 `/sys`나 하드웨어 제어 노드에 대한 쓰기 권한을 **절대** 요청하지 않습니다(팬 곡선 제어, 전압 튜닝, 오버클럭, 전원 프로필 쓰기 없음).

2. **텔레메트리 서브프로세스 제로:**
   - Pulse는 텔레메트리를 수집하기 위해 셸이나 외부 CLI 유틸리티(`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`)를 **절대** 실행하지 않습니다. 모든 파싱은 메모리 안전한 Rust에서 커널 파일, FD(`pread64`), NVML C 바인딩, Tokio 전용 `zbus 6` D-Bus 호출을 통해 직접 구현됩니다.

3. **제한되고 검증된 사용자 요청 기반 시스템 모니터 실행:**
   - Pulse에서 유일하게 외부 프로세스를 실행하는 경로는 팝오버 하단 바에서 사용자가 직접 클릭하는 **시스템 모니터 열기** 버튼입니다(기본값: `cosmic-monitor`, `system_monitor_command`로 사용자 구성 가능).
   - 명령 문자열에 NUL이나 줄바꿈 문자가 포함되어 있으면 거부되며, 셸을 거치지 않고 ASCII 공백으로 argv를 분리해 `execve`로 직접 실행됩니다.
   - Flatpak 내부에서는 XDG Wayland 활성화 토큰(`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`)을 전달하여 `flatpak-spawn --host`로 실행하며, 자식 프로세스는 Linux `pidfd_open` + Tokio `AsyncFd`(`epoll`)로 비동기 회수되어 좀비 프로세스와 추가 OS 스레드가 전혀 생기지 않습니다.

4. **최소 권한 데스크톱 항목 (`X-HostWaylandDisplay` 없음):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`은 `X-HostWaylandDisplay`를 완전히 생략하여 권한 있는 Wayland 컴포지터 디스플레이 탈출을 방지합니다.

5. **최소 Flatpak 샌드박스 권한 (CI로 강제):**
   - Flatpak 매니페스트(`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`)는 엄격히 오프라인으로 빌드되며(`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`에 라이선스 고지를 설치하고, 모든 커밋마다 `scripts/check-flatpak-sources.py`(`just check-flatpak-sources`)로 감사됩니다.
   - Pulse는 `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` 및 미사용 `--system-talk-name=org.freedesktop.UPower`를 명시적으로 금지합니다.
   - 데스크톱 경고 알림은 추가 권한이 없는 XDG 포털 인터페이스(`org.freedesktop.portal.Notification`)를 우선 사용하며, 포털이 없는 네이티브 설치 환경에서만 `org.freedesktop.Notifications`로 대체합니다.

   **전체 Flatpak `finish-args` 목록 (매니페스트와 100% 일치):**

   | 플래그 | 범위 | 엄격한 읽기 전용 근거 |
   | :--- | :--- | :--- |
   | `--share=ipc` | 샌드박스 IPC | 컴포지터와의 Wayland 공유 메모리(`softbuffer` / SHM) 서피스 전송. |
   | `--share=network` | 호스트 네트워크 네임스페이스 | `/proc/net/dev`가 호스트의 물리, 가상 및 VPN NIC 바이트/패킷 카운터를 노출할 수 있도록 Linux 호스트 네트워크 네임스페이스 가시성을 확보하는 용도로만 필요합니다(이 플래그가 없으면 bubblewrap이 프로세스를 루프백 전용 네임스페이스로 격리함). **Pulse는 외부로 나가는 소켓을 전혀 열지 않으며 네트워크 요청, 분석 또는 업데이트 확인을 일절 수행하지 않습니다.** |
   | `--socket=wayland` | 디스플레이 | 네이티브 COSMIC Wayland 패널 및 Frosted-Glass 팝오버 렌더링 (X11 폴백 없음). |
   | `--device=dri` | GPU 노드 | 읽기 전용 DRM sysfs/GPU 텔레메트리 및 Wayland 버퍼 접근 (`--device=all` 절대 사용 안 함). |
   | `--filesystem=xdg-config/cosmic:ro` | COSMIC 구성 | COSMIC 데스크톱 라이트/다크/고대비 테마, 강조색, 패널 레이아웃을 읽기 전용으로 추적. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Pulse 구성 | Pulse 자체의 `cosmic-config` v1 RON 설정 저장으로 엄격히 제한된 지속성 경로. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | 세션 D-Bus | 실시간 COSMIC 데스크톱 설정 및 테마 통합. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | 세션 D-Bus | 실시간 COSMIC 설정 데몬 하위 서비스. |
   | `--talk-name=org.freedesktop.Flatpak` | 세션 D-Bus | 사용자 클릭 시 `flatpak-spawn --host`로 COSMIC 시스템 모니터(`cosmic-monitor`) 실행. |
   | `--system-talk-name=org.freedesktop.UDisks2` | 시스템 D-Bus | 읽기 전용 NVMe/ATA SMART 상태 및 드라이브 용량 대체 조회 (60 s TTL 캐시). |
   | `--system-talk-name=com.system76.PowerDaemon` | 시스템 D-Bus | 읽기 전용 Pop!_OS 활성 전원 프로필, 전환 가능 그래픽 모드 및 충전 임계값 조회. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | 시스템 D-Bus | 읽기 전용 표준 전원 프로필 쿼리 및 `ActiveProfile` 신호 업데이트. |
   | `--system-talk-name=net.hadess.PowerProfiles` | 시스템 D-Bus | 레거시 `power-profiles-daemon`을 실행하는 시스템을 위한 읽기 전용 폴백. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | 시스템 D-Bus | 읽기 전용 활성 Wi-Fi SSID, 신호 세기 및 협상된 비트레이트 메타데이터 조회. |

6. **신뢰할 수 없는 입력 강화:**
   - 가져오는 RON/JSON 테마 번들은 엄격한 `64 KiB` 크기 제한(`MAX_THEME_BUNDLE_BYTES`), 명시적 스키마 버전 검증, 코드 실행이 전혀 없는 순수 안전 파싱을 강제합니다.
   - 손상되거나 잘린 `cosmic-config` v1 RON 파일은 패닉 없이 검증된 기본값으로 깔끔하게 대체됩니다.
   - 의존성 공급망은 CI에서 `cargo-deny`(`advisories`, `licenses`, `sources`)로 지속적으로 감사됩니다.

### 범위 외 / 알려진 플랫폼 경계

- Flatpak 내부에서는 호스트 PID 네임스페이스 격리로 인해 `/proc/<pid>` 검사와 호스트 마운트 가시성이 샌드박스 내부로 제한됩니다. Pulse는 광범위한 `--filesystem=host`나 `--talk-name` 탈출 권한을 요청하는 대신 명시적인 인라인 안내 배너를 표시하고 사용자에게 COSMIC 시스템 모니터나 네이티브 `.deb` 패키지를 안내합니다.
- 로컬 하드웨어 텔레메트리 값(CPU 부하, RAM 통계, 온도, NIC 바이트 카운터, NetworkManager 읽기 권한이 부여된 경우 Wi-Fi SSID)은 로컬 사용자의 데스크톱 세션에만 표시됩니다. Pulse는 네트워크 텔레메트리, 분석 또는 업데이트 외부 전송 요청을 전혀 수행하지 않습니다.

---

## 취약점 보고

**보안 취약점은 공개 GitHub Issues나 풀 리퀘스트를 통해 보고하지 마세요.**

의심되는 취약점은 기준 저장소의 **GitHub Security Advisories**를 사용해 비공개로 보고해 주세요.

- **비공개 보고 URL:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

가능하면 다음 정보를 함께 포함해 주세요.

- 영향을 받는 버전(예: `v0.1.0`) 및 설치 방법(Flatpak, `.deb` 또는 소스 빌드).
- 취약점과 보안 영향에 대한 명확한 설명(예: 권한 경계 우회, 샌드박스 탈출, 명령 주입, 파서 충돌/DoS, 의존성 보안 권고).
- 최소 재현 단계 또는 개념 증명 입력(예: 잘못된 형식의 RON/JSON 번들이나 sysfs 픽스처).

### 응답 SLA

- **접수 확인:** 보고 접수 후 **72시간** 이내.
- **분류 및 심각도 평가:** **7일** 이내.
- **수정 및 조율된 공개:** 치명적(Critical)/높음(High) 문제는 **14–30일** 이내 패치 릴리스를 최우선으로 진행하며, 공개 권고 게시 전에 보고자와 일정을 조율합니다. 익명을 요청하지 않는 한 보안 권고와 `CHANGELOG.md`에 기여자 크레딧을 표기합니다.

# Security Policy

<p align="center">
  <strong>English</strong> |
  <a href="docs/i18n/de/SECURITY.md">Deutsch</a> |
  <a href="docs/i18n/es/SECURITY.md">Español</a> |
  <a href="docs/i18n/fr/SECURITY.md">Français</a> |
  <a href="docs/i18n/it/SECURITY.md">Italiano</a> |
  <a href="docs/i18n/ja/SECURITY.md">日本語</a> |
  <a href="docs/i18n/ko/SECURITY.md">한국어</a> |
  <a href="docs/i18n/pl/SECURITY.md">Polski</a> |
  <a href="docs/i18n/pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="docs/i18n/ru/SECURITY.md">Русский</a> |
  <a href="docs/i18n/zh-Hans/SECURITY.md">简体中文</a>
</p>

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `0.1.x` | Yes |

Security fixes are backported to the current minor release line and shipped via GitHub Releases (`.deb`) and `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Security Architecture & Threat Model

Pulse is designed from the ground up as a **least-privilege, strictly read-only** hardware telemetry applet for the Pop!_OS COSMIC™ desktop.

### Core Security Invariants

1. **Strictly Read-Only Hardware Telemetry (Zero Writes, Zero Escalation):**
   - Pulse reads standard unprivileged Linux kernel pseudo-filesystems (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), dynamic `libnvidia-ml.so.1` (only when a GPU is already active in PCI D0, never waking D3cold GPUs), and read-only D-Bus properties/signals.
   - Pulse **never** requests `root`, `sudo`, Polkit authentication, `CAP_SYS_RAWIO`, or write access to `/sys` or hardware control nodes (no fan curves, voltage tuning, overclocking, or power-profile writes).

2. **Zero Telemetry Subprocesses:**
   - Pulse **never** spawns shells or external CLI utilities (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) to gather telemetry. All parsing is implemented in memory-safe Rust directly over kernel files, FDs (`pread64`), NVML C bindings, and Tokio-only `zbus 6` D-Bus calls.

3. **Bounded, Sanitized User-Initiated System Monitor Launch:**
   - The sole external process launch in Pulse is the user-clicked **Open System Monitor** button in the popover footer (default: `cosmic-monitor`, user-configurable via `system_monitor_command`).
   - Command strings are rejected if they contain NUL or newline characters and are executed directly via `execve` (splitting ASCII whitespace into argv without invoking a shell).
   - Inside Flatpak, launch uses `flatpak-spawn --host` with XDG Wayland activation token propagation (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), and child processes are reaped asynchronously via Linux `pidfd_open` + Tokio `AsyncFd` (`epoll`) with zero zombie processes and zero extra OS threads.

4. **Least-Privilege Desktop Entry (Zero `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omits `X-HostWaylandDisplay` completely, preventing privileged Wayland compositor display escape.

5. **Minimal Flatpak Sandbox Permissions (CI-Enforced):**
   - The Flatpak manifest (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) builds strictly offline (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), installs license notices into `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/`, and is audited on every commit by `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - Pulse explicitly forbids `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications`, and unused `--system-talk-name=org.freedesktop.UPower`.
   - Desktop alert notifications use the zero-permission XDG Portal interface (`org.freedesktop.portal.Notification`) first, falling back to `org.freedesktop.Notifications` only on native installs without a portal.

   **Complete Flatpak `finish-args` Inventory (100% Parity with Manifest):**

   | Flag | Scope | Strictly Read-Only Justification |
   | :--- | :--- | :--- |
   | `--share=ipc` | Sandbox IPC | Wayland shared-memory (`softbuffer` / SHM) surface transport with the compositor. |
   | `--share=network` | Host Net Namespace | Required strictly for Linux host network namespace visibility so `/proc/net/dev` exposes host physical, virtual, and VPN NIC byte/packet counters (without it, bubblewrap isolates the process to a loopback-only namespace). **Pulse opens zero outbound sockets and performs zero network requests, analytics, or update checks.** |
   | `--socket=wayland` | Display | Native COSMIC Wayland panel and Frosted-Glass popover rendering (zero X11 fallback). |
   | `--device=dri` | GPU Node | Read-only DRM sysfs/GPU telemetry and Wayland buffer access (never `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | COSMIC Config | Read-only tracking of COSMIC desktop light/dark/high-contrast theme, accent, and panel layout. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Pulse Config | Scoped persistence strictly for Pulse's own `cosmic-config` v1 RON settings. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | Session D-Bus | Live COSMIC desktop settings and theme integration. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | Session D-Bus | Live COSMIC settings daemon sub-services. |
   | `--talk-name=org.freedesktop.Flatpak` | Session D-Bus | User-clicked `flatpak-spawn --host` launch of COSMIC System Monitor (`cosmic-monitor`). |
   | `--system-talk-name=org.freedesktop.UDisks2` | System D-Bus | Read-only NVMe/ATA SMART health and drive capacity fallback (60 s TTL cache). |
   | `--system-talk-name=com.system76.PowerDaemon` | System D-Bus | Read-only Pop!_OS active power profile, switchable graphics mode, and charge thresholds. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | System D-Bus | Read-only standard power profile queries and `ActiveProfile` signal updates. |
   | `--system-talk-name=net.hadess.PowerProfiles` | System D-Bus | Read-only fallback for systems running legacy `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | System D-Bus | Read-only active Wi-Fi SSID, signal strength, and negotiated bitrate metadata. |

6. **Untrusted Input Hardening:**
   - Imported RON/JSON theme bundles enforce a strict `64 KiB` size cap (`MAX_THEME_BUNDLE_BYTES`), explicit schema version validation, and pure safe parsing with zero code execution.
   - Corrupt or truncated `cosmic-config` v1 RON files fall back cleanly to validated defaults without panicking.
   - Dependency supply chain is continuously audited in CI with `cargo-deny` (`advisories`, `licenses`, `sources`).

### Out-of-Scope / Known Platform Boundaries

- Inside Flatpak, host PID namespace isolation limits `/proc/<pid>` inspection and host mount visibility to the sandbox; Pulse surfaces an explicit inline notice banner and directs users to COSMIC System Monitor or the native `.deb` package rather than requesting broad `--filesystem=host` or `--talk-name` escapes.
- Local hardware telemetry values (CPU load, RAM stats, temperatures, NIC byte counters, Wi-Fi SSID when granted NetworkManager read access) are displayed only on the local user's desktop session; Pulse performs zero network telemetry, analytics, or update phone-home requests.

---

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub Issues or pull requests.**

Report suspected vulnerabilities privately using **GitHub Security Advisories** on the canonical repository:

- **Private Report URL:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Please include, if possible:

- Affected version (e.g. `v0.1.0`) and installation method (Flatpak, `.deb`, or source build).
- Clear description of the vulnerability and security impact (e.g. privilege boundary bypass, sandbox escape, command injection, parser crash/DoS, dependency advisory).
- Minimal reproduction steps or proof-of-concept input (such as a malformed RON/JSON bundle or sysfs fixture).

### Response SLA

- **Acknowledgement:** Within **72 hours** of report receipt.
- **Triage & Severity Assessment:** Within **7 days**.
- **Fix & Coordinated Disclosure:** Critical/High issues are prioritized for a patch release within **14–30 days**, coordinated with the reporter prior to public advisory publication. Credit will be given in the advisory and `CHANGELOG.md` unless anonymity is requested.

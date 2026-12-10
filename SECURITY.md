# Security Policy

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

5. **Minimal Flatpak Sandbox Permissions:**
   - The Flatpak manifest (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) requests only `--share=ipc`, `--share=network`, `--socket=wayland`, and `--device=dri` — **never** `--device=all` and **never** `--filesystem=/sys/*` or `--filesystem=host`.
   - COSMIC configuration access is strictly scoped: `--filesystem=xdg-config/cosmic:ro` for reading desktop theme/panel config and `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` for persisting Pulse's own settings.
   - Desktop alert notifications use the zero-permission XDG Portal interface (`org.freedesktop.portal.Notification`) first (no `--talk-name=org.freedesktop.Notifications` hole in Flatpak), falling back to `org.freedesktop.Notifications` on native installs without a portal.
   - Session D-Bus access is limited to `com.system76.CosmicSettingsDaemon`, `com.system76.CosmicSettingsDaemon.*`, and `org.freedesktop.Flatpak` (for user-clicked `flatpak-spawn --host` System Monitor launch). Read-only system D-Bus access is restricted to `org.freedesktop.UDisks2`, `com.system76.PowerDaemon`, `org.freedesktop.UPower.PowerProfiles`, `net.hadess.PowerProfiles`, and `org.freedesktop.NetworkManager` (zero unused `org.freedesktop.UPower`).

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

# Sicherheitsrichtlinie

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <strong>Deutsch</strong> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Unterstützte Versionen

| Version | Unterstützt |
| :--- | :--- |
| `0.1.x` | Ja |

Sicherheitskorrekturen werden in die aktuelle Minor-Release-Linie zurückportiert und über GitHub Releases (`.deb`) sowie `pop-os/cosmic-flatpak` (COSMIC Store) ausgeliefert.

---

## Sicherheitsarchitektur & Bedrohungsmodell

Pulse ist von Grund auf als **minimal privilegiertes, ausschließlich lesendes** Hardware-Telemetrie-Applet für den Pop!_OS COSMIC™-Desktop konzipiert.

### Zentrale Sicherheitsinvarianten

1. **Ausschließlich lesende Hardware-Telemetrie (keine Schreibvorgänge, keine Rechteausweitung):**
   - Pulse liest ausschließlich unprivilegierte Standard-Pseudo-Dateisysteme des Linux-Kernels (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), dynamisch geladene `libnvidia-ml.so.1` (nur wenn eine GPU bereits aktiv in PCI D0 ist; D3cold-GPUs werden niemals aufgeweckt) sowie lesende D-Bus-Eigenschaften und -Signale.
   - Pulse fordert **niemals** `root`, `sudo`, Polkit-Authentifizierung, `CAP_SYS_RAWIO` oder Schreibzugriff auf `/sys` oder Hardware-Steuerungsknoten an (keine Lüfterkurven, keine Spannungsanpassung, kein Übertakten und kein Ändern von Energieprofilen).

2. **Keine Telemetrie-Unterprozesse:**
   - Pulse startet **niemals** Shells oder externe CLI-Programme (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) zur Telemetrie-Erfassung. Sämtliches Parsing erfolgt in speichersicherem Rust direkt über Kernel-Dateien, FDs (`pread64`), NVML-C-Bindings und Tokio-exklusive `zbus 6`-D-Bus-Aufrufe.

3. **Begrenzter, bereinigter Systemmonitor-Start auf Benutzerwunsch:**
   - Der einzige externe Prozessstart in Pulse erfolgt über die vom Benutzer angeklickte Schaltfläche **Systemmonitor öffnen** in der Popup-Fußzeile (Standard: `cosmic-monitor`, benutzerkonfigurierbar über `system_monitor_command`).
   - Befehlszeichenketten werden abgewiesen, wenn sie NUL- oder Zeilenumbruchzeichen enthalten, und direkt per `execve` ausgeführt (Aufteilung anhand von ASCII-Leerzeichen in `argv`, ohne eine Shell aufzurufen).
   - Innerhalb von Flatpak nutzt der Start `flatpak-spawn --host` mit Weitergabe von XDG-Wayland-Aktivierungstokens (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), und Kindprozesse werden asynchron über Linux `pidfd_open` + Tokio `AsyncFd` (`epoll`) ohne Zombie-Prozesse und ohne zusätzliche OS-Threads abgeräumt.

4. **Minimal privilegierte Desktop-Datei (kein `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` verzichtet vollständig auf `X-HostWaylandDisplay`, wodurch ein privilegierter Ausbruch auf das Wayland-Compositor-Display verhindert wird.

5. **Minimale Flatpak-Sandbox-Berechtigungen (durch CI erzwungen):**
   - Das Flatpak-Manifest (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) baut streng offline (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), installiert Lizenzhinweise unter `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` und wird bei jedem Commit durch `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`) geprüft.
   - Pulse verbietet ausdrücklich `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` sowie ungenutztes `--system-talk-name=org.freedesktop.UPower`.
   - Desktop-Warnbenachrichtigungen nutzen zuerst die berechtigungsfreie XDG-Portal-Schnittstelle (`org.freedesktop.portal.Notification`) und greifen nur bei nativen Installationen ohne Portal auf `org.freedesktop.Notifications` zurück.

   **Vollständige Übersicht aller Flatpak-`finish-args` (100 % Parität mit dem Manifest):**

   | Flag | Geltungsbereich | Begründung (ausschließlich lesend) |
   | :--- | :--- | :--- |
   | `--share=ipc` | Sandbox-IPC | Wayland-Shared-Memory-Oberflächentransport (`softbuffer` / SHM) mit dem Compositor. |
   | `--share=network` | Host-Netz-Namensraum | Ausschließlich für die Sichtbarkeit des Linux-Host-Netzwerknamensraums erforderlich, damit `/proc/net/dev` die Byte- und Paketzähler physischer, virtueller und VPN-NICs des Hosts bereitstellt (andernfalls isoliert bubblewrap den Prozess in einen reinen Loopback-Namensraum). **Pulse öffnet keine ausgehenden Sockets und führt weder Netzwerkanfragen noch Analysen oder Update-Prüfungen durch.** |
   | `--socket=wayland` | Anzeige | Natives COSMIC-Wayland-Panel- und Frosted-Glass-Popup-Rendering (kein X11-Fallback). |
   | `--device=dri` | GPU-Geräteknoten | Lesende DRM-sysfs-/GPU-Telemetrie und Wayland-Pufferzugriff (niemals `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | COSMIC-Konfiguration | Lesendes Verfolgen von COSMIC-Desktop-Hell-/Dunkel-/Hoher-Kontrast-Design, Akzentfarbe und Panellayout. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Pulse-Konfiguration | Eingegrenzte Speicherung ausschließlich für die eigenen `cosmic-config`-v1-RON-Einstellungen von Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | Sitzungs-D-Bus | Live-Integration der COSMIC-Desktop-Einstellungen und Designs. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | Sitzungs-D-Bus | Unterdienste des Live-COSMIC-Einstellungsdaemons. |
   | `--talk-name=org.freedesktop.Flatpak` | Sitzungs-D-Bus | Vom Benutzer ausgelöster `flatpak-spawn --host`-Start des COSMIC-Systemmonitors (`cosmic-monitor`). |
   | `--system-talk-name=org.freedesktop.UDisks2` | System-D-Bus | Lesende NVMe-/ATA-SMART-Zustandsdiagnose und Laufwerkskapazitäts-Fallback (60 s TTL-Cache). |
   | `--system-talk-name=com.system76.PowerDaemon` | System-D-Bus | Lesende Abfrage von aktivem Pop!_OS-Energieprofil, umschaltbarem Grafikmodus und Ladeschwellen. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | System-D-Bus | Lesende Standard-Energieprofil-Abfragen und `ActiveProfile`-Signalaktualisierungen. |
   | `--system-talk-name=net.hadess.PowerProfiles` | System-D-Bus | Lesender Fallback für Systeme mit älterem `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | System-D-Bus | Lesende Metadaten zu aktiver WLAN-SSID, Signalstärke und ausgehandelter Bitrate. |

6. **Härtung gegen nicht vertrauenswürdige Eingaben:**
   - Importierte RON-/JSON-Designpakete erzwingen eine strikte Größenobergrenze von `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), explizite Schemaversionsprüfung sowie reines, sicheres Parsing ohne Codeausführung.
   - Beschädigte oder abgeschnittene `cosmic-config`-v1-RON-Dateien fallen sauber und ohne Panic auf validierte Standardwerte zurück.
   - Die Abhängigkeits-Lieferkette wird in der CI kontinuierlich mit `cargo-deny` (`advisories`, `licenses`, `sources`) geprüft.

### Außerhalb des Geltungsbereichs / Bekannte Plattformgrenzen

- Innerhalb von Flatpak beschränkt die Isolation des Host-PID-Namensraums die Einsicht in `/proc/<pid>` und Host-Einhängepunkte auf die Sandbox; Pulse zeigt ein explizites Inline-Hinweisbanner an und verweist Benutzer auf den COSMIC-Systemmonitor oder das native `.deb`-Paket, anstatt weitreichende `--filesystem=host`- oder `--talk-name`-Ausnahmen anzufordern.
- Lokale Hardware-Telemetriewerte (CPU-Last, RAM-Statistiken, Temperaturen, NIC-Bytezähler, WLAN-SSID bei erteiltem NetworkManager-Lesezugriff) werden ausschließlich in der lokalen Desktop-Sitzung des Benutzers angezeigt; Pulse führt keinerlei Netzwerk-Telemetrie, Analytik oder Update-Abfragen nach außen durch.

---

## Melden einer Sicherheitslücke

**Bitte melden Sie Sicherheitslücken nicht über öffentliche GitHub Issues oder Pull Requests.**

Melden Sie vermutete Schwachstellen vertraulich über **GitHub Security Advisories** im kanonischen Repository:

- **URL für vertrauliche Meldungen:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Bitte geben Sie, sofern möglich, Folgendes an:

- Betroffene Version (z. B. `v0.1.0`) und Installationsmethode (Flatpak, `.deb` oder Quellcode-Build).
- Klare Beschreibung der Schwachstelle und ihrer Sicherheitsauswirkung (z. B. Umgehung einer Berechtigungsgrenze, Sandbox-Ausbruch, Befehlsinjektion, Parser-Absturz/DoS, Abhängigkeits-Advisory).
- Minimale Schritte zur Reproduktion oder Proof-of-Concept-Eingaben (etwa ein fehlerhaftes RON-/JSON-Paket oder eine sysfs-Fixture).

### Reaktions-SLA

- **Eingangsbestätigung:** Innerhalb von **72 Stunden** nach Eingang der Meldung.
- **Triage & Schweregradbewertung:** Innerhalb von **7 Tagen**.
- **Korrektur & koordinierte Veröffentlichung:** Kritische/hohe Probleme werden für ein Patch-Release innerhalb von **14–30 Tagen** priorisiert und vor Veröffentlichung eines öffentlichen Advisories mit der meldenden Person abgestimmt. Eine Namensnennung erfolgt im Advisory und in `CHANGELOG.md`, sofern keine Anonymität gewünscht wird.

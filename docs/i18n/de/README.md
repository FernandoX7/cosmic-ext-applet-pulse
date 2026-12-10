<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Pulse-Symbol" />

# Pulse

**Hardware-Telemetrie- und Sensormonitor für den COSMIC™-Desktop**

*Wackelfreie Leistenelemente · 440 px Frosted-Glass-Bento-Dashboard · 7 Diagnose-Reiter · RTD3-sicheres NVML · Ausschließlich lesend*

[![Version](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Lizenz: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Ziel: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 Sprachen · 14,289 Schlüssel](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#unterstützte-sprachen)
[![Kein wgpu · Ausschließlich lesend](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#ausschließlich-lesender-betrieb--prinzip-der-geringsten-rechte)
[![Leerlauf 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | **Deutsch** | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Einblicke](#visuelle-einblicke) · [Warum Pulse?](#warum-pulse) · [Architektur](#architektur) · [Leistung](#verifiziertes-live-leistungsbudget) · [Installation](#installation--schnellstart) · [Mitwirken](#mitwirken--entwicklung)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App-ID `io.github.fernandox7.CosmicExtAppletPulse`) ist ein vollständig neu entwickeltes (Clean-Room), ausschließlich lesendes Hardware-Telemetrie- und Sensormonitor-Panel-Applet, das nativ in Rust mit `libcosmic` und `cosmic-config` für **Pop!_OS COSMIC™ 26.04+** geschrieben wurde.

Es vereint eine **wackelfreie, frei komponierbare obere Leiste**, einen **440 px breiten Frosted-Glass-Bento-Überblick**, **7 detaillierte Diagnose-Reiter**, ein **integriertes Einstellungs- & Farbstudio** sowie eine **busbewusste 3-Stufen-Linux-Telemetrie-Engine** — von Grund auf so konzipiert, dass es im geschlossenen Zustand flüsterleise bleibt (`0.083%` Leerlauf-CPU, `29.16 MiB` RSS, `8` Threads), ohne jemals `wgpu` zu initialisieren, Telemetrie-Unterprozesse zu starten oder eine im D3cold-Ruhezustand befindliche dedizierte GPU aufzuwecken.

---

## Visuelle Einblicke

<table>
  <tr>
    <th width="50%">Dunkles Design — Frosted-Glass-Bento-Überblick</th>
    <th width="50%">Helles Design — Native COSMIC™-Anpassung</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Pulse Frosted-Glass-Bento-Überblick im dunklen COSMIC-Design" />
      <br />
      <sub>Wackelfreie Live-Leistenelemente, 24-Kern-CPU-Raster, Multi-GPU-Karte, duale Lüfter-Drehzahlmesser, DDR5-/NVMe-Temperaturen, segmentierter RAM-Donut mit ZRAM-Verhältnis und SMART-Datenträgerübersicht.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Pulse Frosted-Glass-Bento-Überblick im hellen COSMIC-Design" />
      <br />
      <sub>Folgt COSMIC Hell, Dunkel, Hohem Kontrast, Akzentfarbe und Frosted-Glass-Compositor-Unschärfe live über native <code>app_popup</code>-Oberflächen.</sub>
    </td>
  </tr>
  <tr>
    <th>Multi-GPU-Diagnose &amp; RTD3-D3cold-Schutz</th>
    <th>Sensoren &amp; Lüfter im Detail</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Pulse Multi-GPU-Diagnosereiter" />
      <br />
      <sub>Sofortiger Wechsel zwischen NVIDIA NVML und Intel/AMD DRM mit VRAM-Aufschlüsselung, Leistungsaufnahme/-grenze, Taktraten, entkoppeltem PCIe-TX/RX und weckfreiem PCI-D3cold-Ruhezustandsschutz.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Pulse Diagnosereiter für Sensoren und Lüfter" />
      <br />
      <sub>Halbkreis-Lüfterdrehzahlmesser mit Ein-Klick-Funktion „An die obere Leiste anheften“ sowie ein vollständig gruppierter Linux-<code>hwmon</code>-Baum für Lüfter, CPU-Kerne, DDR5-DIMMs, NVMe-Laufwerke und WLAN.</sub>
    </td>
  </tr>
  <tr>
    <th>Leistenplatz-Studio</th>
    <th>3-Stufen-RGBA-/-HSVA- &amp; WCAG-2.1-Farbstudio</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Pulse Leistenplatz-Studio" />
      <br />
      <sub>Interaktionsfreie Live-Vorschau der oberen Leiste, Echtzeit-Leistenplatzanzeige (<code>483 / 540 px · Passt</code>), 5 ausrichtungsbewusste Ein-Klick-Vorlagen und prioritätsgeordneter Modul-Konfigurator mit automatischem Ausblenden bei Platzmangel.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Pulse 3-Stufen-RGBA- und WCAG-2.1-Farbstudio" />
      <br />
      <sub>Popup-native HSVA-/RGBA-Regler, <code>#RRGGBB</code>-/<code>#RRGGBBAA</code>-HEX-Editor, Live-WCAG-2.1-Kontrastplakette (<code>AAA 7.1:1</code>), kuratierte Farbfelder und teilbare RON-/JSON-Designpakete.</sub>
    </td>
  </tr>
</table>

---

## Warum Pulse?

### Wackelfreie, komponierbare obere Leiste & Leistenplatz-Verwaltung
- **Native horizontale & vertikale Panels:** Skaliert Symbole und Abstände dynamisch über `suggested_size(bool)` und `suggested_padding(bool)` für obere, untere, linke und rechte COSMIC-Panels und Docks.
- **Deterministische Slots mit fester Breite:** `estimate_slot_width_px` reserviert stabile horizontale Slots, sodass sich Live-Messwerte niemals auf die Position benachbarter Applets auswirken, während `PanelRenderKey` als Dirty-Gate unnötige Wayland-Neuzeichnungen bei unverändertem Text und unveränderten Sparklines überspringt.
- **Schrumpfbarer Überlaufschutz:** Deklariert `X-OverflowMinSize=1` und berechnet einen prioritätsgeordneten `TopBarFitPlan` (`fit_top_bar_to_budget_with_visibility`), der nachrangige Elemente bei engem Panelplatz sauber ausblendet — und ihre Kollektoren deaktiviert, sodass ein wegen Platzmangel ausgeblendetes GPU-Element **`0 kB`** NVML in den Speicher lädt.

### 440 px Frosted-Glass-Bento-Überblick & Geräteanpassung
- **Authentisches COSMIC Frosted Glass:** Öffnet ausschließlich über `Action::Surface(app_popup / destroy_popup)` für echte Wayland-Compositor-Unschärfe und `radius_m`-Eckenclipping, durchgängig verbreitert auf `440 px`, damit das zweispaltige Bento-Raster und das Farbstudio niemals abgeschnitten werden.
- **Passt sich echter Hardware an (`DeviceCapabilities`):** Leitet Hardware-Fähigkeiten ohne zusätzliche Syscalls direkt aus Live-Momentaufnahmen ab — und passt sich nahtlos an Multi-GPU-Workstations, Hybrid-Laptops, lüfterlose Desktops, ARM64-Boards und VMs an (inkl. sauberer Unterstützung für `Zswap`, `Energiesparen`-Profile, `Software-Anzeige`, Balkengruppierung bei `>64` CPU-Kernen, kompakte 5-stellige Lüfterdrehzahlen sowie `0 px` Platzverbrauch für nicht vorhandene Hardware-Elemente).

### RTD3-sichere Multi-GPU- & unterprozessfreie Telemetrie
- **Weckt niemals ruhende dGPUs auf:** Prüft `/sys/bus/pci/devices/<bdf>/power/runtime_status` *vor* `Nvml::init()` und vor jeder Abfrage, drosselt inaktive `0%`-GPUs nach 3 Leerlauf-Messungen per ADR-0003-Backoff auf 15 Sekunden, filtert Leistungsspitzen nach dem Aufwachen und nutzt eine sichere D3cold-Freigabe (`mem::forget`), sodass Pulse eine ruhende NVIDIA-GPU weder beim Abfragen noch beim Beenden aufweckt.
- **Keine Telemetrie-Unterprozesse:** Liest `/proc`, `/sys`, RTD3-geschützte `libnvidia-ml.so.1` und Tokio-exklusives `zbus 6` D-Bus direkt in speichersicherem Rust — kein `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` und keine Shell-Forks.

### Berechtigungsfreie Warnungen, Sandbox-Bewusstsein & 11 Sprachen
- **Schwellenwert-Benachrichtigungen mit Portal-Vorrang:** Bewertet integrierte Regeln für CPU (Auslastung & Temperatur), GPU (Auslastung & Temperatur), RAM, Swap, Datenträgerbelegung und niedrigen Akkustand — plus eigene `hwmon`-Sensorschwellen (Temperaturen/Lüfter) — mit Hysterese-Totbändern und Abklingzeiten und versendet Benachrichtigungen über das berechtigungsfreie `org.freedesktop.portal.Notification` (mit nativem Fallback auf `org.freedesktop.Notifications`).
- **Durchdachte Flatpak-Integration:** Speichert den Sandbox-Status einmalig per `OnceLock`, zeigt klare Frosted-Glass-Hinweise in sandbox-eingeschränkten Ansichten (Host-PIDs / Einhängepunkte) und startet `cosmic-monitor` (oder einen benutzerdefinierten `system_monitor_command`, unter Flatpak via `flatpak-spawn --host`) mit Wayland-XDG-Aktivierungstokens und zombiefreiem Reaping per `pidfd_open` + `AsyncFd`.

> [!TIP]
> Klicken Sie auf eine beliebige Übersichtskarte im **Überblick**-Bento-Raster, um direkt zum zugehörigen Detail-Diagnosereiter zu springen — oder passen Sie Klickverhalten und Sichtbarkeit einzelner Elemente direkt unter **Einstellungen → Leiste** an.

<details>
<summary><strong>Alle 7 detaillierten Diagnose-Reiter entdecken</strong></summary>

1. **CPU:** Zwischen `60 s` und `5 m` umschaltbare Flächen-Sparkline, Aufschlüsselung nach Benutzer/System/E/A-Warten, Pro-Kern-Balkenmatrix (fasst Workstations mit `>64` Kernen sauber in 64 Balken zusammen) mit Fallbacks für sparsame/hybride `coretemp`- und ARM64-/Plattform-Temperatursensoren, `cpufreq`-Governor/EPP/Taktraten, durchschnittliche Last und die Top-5-CPU-Prozesse.
2. **GPU:** Multi-GPU-Umschalter (NVIDIA NVML + Intel/AMD DRM), `Ruht (D3)`-RTD3-Plakette, Erkennung von `Software-Anzeige` (`simpledrm`, `virtio_gpu`, `vmwgfx`), Taktraten, Leistungsaufnahme/-grenze, VRAM/GTT, Hotspot-/Speichertemperaturen, entkoppelter `PCIe`-TX/RX-Durchsatz sowie optionales DRM-Engine-Profiling über `/proc/<pid>/fdinfo` derselben UID.
3. **Sensoren:** Lüfter-Schnellleiste mit Halbkreis-RPM-Anzeigen (inkl. Ziel-Drehzahl/Fehler-Telemetrie), PWM-Tastgrad-Anzeigen, Ein-Klick-Tasten zum **Anheften an die obere Leiste** und ein vollständig gruppierter Linux-`hwmon`-Chipbaum (`coretemp`, `acpi_fan`, `spd5118`-DDR5-DIMMs, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, GPU-`hwmon`).
4. **Datenträger (`Laufw.`):** Pro-Gerät-Dual-Sparklines für Lesen/Schreiben, LUKS-/LVM-/RAID-`dm_name`-Zuordnung zum zugrunde liegenden Laufwerk, `UDisks2`-NVMe-/ATA-SMART-Zustandsdiagnose (`60 s` `TtlCache` mit manueller Ein-Klick-Aktualisierung) und Balken für lokale Dateisystemkapazitäten (ohne Remote-/Flatpak-Bind-Rauschen).
5. **Arbeitsspeicher (`RAM`):** Segmentierter Belegt-/Cache-/Frei-RAM-Donut, `60 s`- / `5 m`-Verlauf, `ZRAM`-Komprimierungsverhältnis & eingesparter RAM, Linux-`Zswap`/`Zswapped`-Telemetrie, Festplatten-Swap-Geräte und die Top-5-Speicherprozesse.
6. **Netzwerk (`Netz`):** Physische Gesamt-RX/TX-Übersicht, Filter für virtuelle/Container- sowie VPN-/Tailscale-Schnittstellen, Pro-NIC-Dual-Sparklines, Sitzungs- und Seit-Start-Bytezähler, Fehler-/Verlustzähler sowie bedingte `NetworkManager`-Metadaten zu WLAN-SSID, Signalstärke und ausgehandelter Bitrate.
7. **Strom:** Netzstrom-Status, Lade-/Entladeleistung für Einzel- und Doppelakkus, Restzeit, Akkuzustand/Ladezyklen (mit genauer Wh-Berechnung über `voltage_min_design`), schreibgeschützte Ladeschwellen, GPU-Leistungsaufnahme sowie Live-Energieprofil (`Leistung`, `Ausgeglichen`, `Energiesparen`) und umschaltbarer Grafikmodus über `system76-power` / `UPower.PowerProfiles`.

</details>

<details>
<summary><strong>Die 5 Ein-Klick-Layoutvorlagen für die obere Leiste entdecken</strong></summary>

Jede Vorlage ist so abgestimmt, dass sie bequem in das standardmäßige COSMIC-Panel-Seitenlimit von `<= 500 px` passt:

| Vorlage | Standardbreite | Enthaltene Module | Ideal für |
| :--- | :---: | :--- | :--- |
| **Minimalistisch** | `123 px` | CPU % · RAM % *(Rahmenlos)* | Ultrakompakte Panels & schmale Docks |
| **Leistung Pro** *(Standard)* | `483 px` | CPU-Sparkline + % + Paket-°C · GPU % + °C · RAM-Balken + % · Netzwerk ↓/↑ | Workstations, Gaming & den Alltag |
| **Temperaturwächter** | `427 px` | CPU % + Paket-°C · GPU °C + W · Max. Lüfter-RPM · Datenträger L/S *(Einzeln)* | Kühlung, Temperaturen & Datenträger-E/A |
| **Energieleiste** | `498 px` | CPU % + °C · GPU %/D3 · RAM % · Datenträger L/S · Netzwerk ↓/↑ · Akku % + W *(Klein)* | Voll-Telemetrie auf Laptops & Workstations |
| **Nur Mikroringe** | `146 px` | Radiale Ringe für CPU · GPU · RAM · Akku *(Akku auf Desktops automatisch ausgeblendet)* | Kompakte Leisten im Symbol-Stil |

</details>

<details>
<summary><strong>Das 3-Stufen-Farbstudio &amp; alle 13 kuratierten Paletten entdecken</strong></summary>

Öffnen Sie **Einstellungen → Farben**, um jede visuelle Ebene direkt im 440 px breiten Popup anzupassen:

- **Stufe 1 — 13 kuratierte Paletten:** *Systemnativ (Live-Akzent)*, *Petrol & Bernstein*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Wärmebild*, *Monochrom* und *Cyberpunk-Neon*.
- **Stufe 2 — Modul- & Element-Überschreibungen:** Passen Sie 9 Farb- und Fülldeckkraft-Elemente unabhängig voneinander (global oder pro Modul) über alle 8 `ModuleId`-Domänen hinweg an (**CPU**, **GPU**, **RAM**, **Temperatur**, **Lüfter**, **Datenträger**, **Netzwerk**, **Akku**).
- **Stufe 3 — RGBA-/HSVA-/HEX-Studio & WCAG-2.1-Kontrastschutz:** Regeln Sie Farbton/Sättigung/Helligkeit/Alpha per Schieberegler, fügen Sie `#RRGGBB`- / `#RRGGBBAA`-HEX-Codes ein, wechseln Sie zwischen Einfarbig und Schwellenwert-Verläufen (Normal→Warnung→Kritisch), aktivieren Sie den automatischen **WCAG-2.1-AA-/AAA**-Kontrastschutz und exportieren/importieren Sie validierte **RON**- oder **JSON**-Designpakete (begrenzt auf `64 KiB`).

</details>

---

## Architektur

Pulse erzwingt strikte Crate-Grenzen zur Kompilierzeit, damit Hardware-Kollektoren und Konfigurationsmodelle vollständig headless, testbar und von GUI-Toolkits isoliert bleiben:

```mermaid
flowchart LR
    subgraph T["crates/pulse-telemetry (MPL-2.0 · Kein GUI / kein wgpu)"]
        HOT["Hot-Tier<br/>OwnedFd + pread64<br/>/proc · coretemp · RTD3 NVML"]
        WARM["Warm-Tier<br/>Bei Bedarf geöffnet<br/>hwmon · cpufreq · PCIe · fdinfo"]
        COLD["Cold- / Push-Tier<br/>Tokio-only zbus 6<br/>SMART 60s · Strom · WLAN"]
        ENG["TelemetryEngine<br/>PollMask · 60s/300s Ringe"]
        HOT & WARM & COLD --> ENG
    end

    subgraph C["crates/pulse-config (MPL-2.0 · Kein GUI)"]
        CFG["PulseConfig v1 (RON)<br/>DeviceCapabilities<br/>TopBarFitPlan · PollPlan<br/>3-Stufen RGBA / WCAG 2.1"]
    end

    subgraph A["crates/cosmic-ext-applet-pulse (GPL-3.0-only · Kein wgpu)"]
        POLLER["pulse-poller Thread<br/>mpsc::recv_timeout<br/>XDG-Portal-Warnungen"]
        UI["PanelRenderKey Gate<br/>libcosmic tiny-skia UI<br/>Obere Leiste · 440 px Bento<br/>7 Reiter · Einstellungen · pidfd"]
        POLLER --> UI
    end

    ENG -->|"SystemSnapshot"| CFG
    ENG -->|"Abrufe"| POLLER
    CFG -->|"PollPlan"| POLLER
    CFG -->|"Design & Fit"| UI
```

> [!NOTE]
> **Warum kein `wgpu`?** Das Aktivieren von Vulkan/Mesa `wgpu` in einem langlebigen Wayland-Panel-Applet verursacht typischerweise `~150–300 MiB` zusätzlichen residenten Treiber-/Kontext-RSS und weckt dedizierte GPUs auf. Pulse rendert gestochen scharf per `iced_tiny_skia`-Software-Rasterisierung, hält den Speicher im geschlossenen Panel unter `30 MiB` RSS (`24.9 MiB` PSS) und gibt den gesamten `10.27 MiB` großen HiDPI-Popup-SHM-Puffer bei jedem Schließen sofort wieder frei.

---

## Verifiziertes Live-Leistungsbudget

Alle unten stehenden Messwerte wurden live innerhalb von Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` auf einem **System76 Bonobo WS** (Intel Core Ultra 9 275HX 24-Kern, NVIDIA GeForce RTX 5090 Laptop GPU Treiber `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`) erfasst. Vollständige Methodik, `/proc/<pid>/task/*/comm`-Thread-Aufschlüsselung, `strace -c`-Syscall-Tabellen, 20×-Lecknachweis und reproduzierbare Audit-Befehle sind in [`docs/PERFORMANCE.md`](./PERFORMANCE.md) dokumentiert.

| Messgröße | Zielbudget | Live-Messergebnis | Hinweise |
| :--- | :--- | :--- | :--- |
| **Release-Binärgröße** | Kompakt, keine GPU-Bibliotheken | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, gestrippt (inkl. 11 Fluent-Sprachen / `14,289` Schlüssel & `DeviceCapabilities`, `+4.31%` ggü. 1-Sprache-Basis; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` linkt nur `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Threads im geschlossenen Leerlauf (ohne GPU / RTD3)** | `<= 8` Threads | **`8` Threads** (`8` min / `8` max) | `TOKIO_WORKER_THREADS=1`, einzelner `pulse-poller`-OS-Thread; `0` NVIDIA-/CUDA-Bibliotheken gemappt |
| **Threads im geschlossenen Leerlauf (Active-D0 NVML)** | Exaktes Delta dokumentieren | **`9` Threads** | `+1` `cuda0000b00002d`-NVIDIA-Treiberthread, wenn die dGPU aktiv in PCI D0 gehalten wird |
| **NVML-frei bei ausgeblendeter GPU** | Ausgeblendete GPU überspringt NVML | **`0 kB` NVML / `8` Threads** | Ein aktiviertes, wegen Platzmangel ausgeblendetes GPU-Element mappt `0` NVIDIA-/CUDA-`.so`-Dateien (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS im geschlossenen Leerlauf (ohne GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FDs; glibc `M_ARENA_MAX=2` |
| **RSS im geschlossenen Leerlauf (Active-D0 NVML)** | Exaktes Delta dokumentieren | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` NVIDIA-Treiberdelta (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FDs |
| **CPU im geschlossenen Leerlauf (120 s)** | `< 0.5%` von 1 Kern | **`0.083%`** ohne GPU / **`0.108%`** Active-D0 | **`-23.1%`** / **`-13.4%`** ggü. Basiswert vor der Härtung bei `2 s` Abfrageintervall im geschlossenen Zustand |
| **`strace`-Hygiene im Dauerbetrieb** | `0` `execve`, `0` `timerfd`-Schleifen | **`0` Telemetrie-`execve`**, **`0` `timerfd_settime`** | `48.19` Syscalls/s ohne GPU (`888` `pread64` vs. `10` `openat` in `62.7 s`); nur **`2` NVML-`ioctl`s in `32.6 s`** (ADR 0003 15 s Backoff) |
| **20× Popup-Öffnen/Schließen-Lecknachweis** | `0` Lecks | **`0` Thread-, SHM- & FD-Lecks** (20/20) | `9 ↔ 10 ↔ 9` Threads, `464 ↔ 10,976 ↔ 464 kB` SHM, sofortiger `114 → 83`-FD-Abfall nach `+0.3 s` (`5/5` verifiziert auf `86c0533`); `~12.2 MiB` pro Schließen freigegeben |
| **CPU bei geöffnetem Popup (440 px @ 200% HiDPI)** | Ehrliche Live-Messung | **`2.53%`** Überblick (`1 Hz`, **`-11.8%`**) | Pausiert (`0 Hz`): `1.00%` (`0.25%` UI); 7 Reiter: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Datenträger `-46.4%`**, **Strom `-30.1%`**); Einstellungen: **`0.60%`** |
| **P0-Überlauf- & Belastungstests** | Kein Einfrieren / keine Abstürze oder Panics | **Alle BESTANDEN** | Alle 5 Vorlagen + 8 Module @ Schriftgröße Groß (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` bei geöffneten Einstellungen (`0` Panel-/Popup-Fehler), plus 25 Designwechsel & Wiederherstellung defekter RON-Dateien |

> [!NOTE]
> **Thread-Transparenz:** Der eigene D-Bus-Stack von Pulse (`zbus 6.6.0`) ist strikt Tokio-exklusiv ohne `async-io`- oder `blocking`-Abhängigkeiten; das einzelne `async-io`- + `blocking-1`-Thread-Paar stammt ausschließlich vom vorgelagerten `libcosmic`-`a11y`-Stack (`accesskit_unix@6c20249` → `zbus 5.19.0`). Die vollständige Thread-Aufschlüsselung finden Sie in [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

### Ehrlicher Vergleich im Ökosystem

Jeder der folgenden Monitore verfolgt eine eigene Desktop-Zielgruppe und Designphilosophie. Hier eine ehrliche architektonische Einordnung von Pulse:

| Fähigkeit | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Schlanke COSMIC-Applets** *(z. B. `minimon`, `sysinfo`-basiert)* |
| :--- | :--- | :--- | :--- |
| **Ziel-Desktop** | Pop!_OS COSMIC™ 26.04+ nativ (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | COSMIC™-Panel (`libcosmic`) |
| **Renderer / GPU-Init** | `tiny-skia`-Software-Rendering (kein `wgpu`-Feature aktiviert) | GNOME-Shell-Compositor (Clutter/Cogl) | Typischerweise Standard-`libcosmic` (`wgpu`- / Vulkan-Init) oder Minimaltext |
| **Runtime-Thread- & Heap-Tuning** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Läuft im `gnome-shell`-JS-Prozess | Typischerweise Standard-Tokio-Runtime nach Kernanzahl |
| **Telemetrie-Erfassung** | Busbewusstes 3-Stufen-Rust (`Hot` `OwnedFd`+`pread64` / `Warm` bei Bedarf / `ColdPush` D-Bus) | GJS + `libgtop` + periodische CLI-/sysfs-Abfragen | Typischerweise `sysinfo`-Crate-Momentaufnahmen |
| **Keine Telemetrie-Unterprozesse** | Ja — keinerlei Shells / CLI-Werkzeuge | Teilweise (Hilfsprogramme wie `nvidia-smi` / `sensors` für einzelne Backends) | Meist ja (über `sysinfo`) |
| **NVIDIA-RTD3-D3cold-Schutz** | PCI-`runtime_status`-Prüfung vor Init + ADR 0003 15 s Leerlauf-Backoff + sichere D3cold-Freigabe | Konfigurierbares Polling / externes Werkzeug | Oft nicht vorhanden oder weckt dGPU beim Abfragen |
| **Detaildiagnose & Sensoren** | 440 px Frosted-Glass-Bento-Überblick + 7 Reiter (inkl. vollem `hwmon`, SMART, ZRAM/Zswap, Strom) | Umfangreiche GNOME-Popup-Menüs & Diagramme | Kompakte Leisten- / leichte Popup-Übersicht |
| **Design & Barrierefreiheit** | Integriertes 3-Stufen-RGBA-/WCAG-2.1-Farbstudio, 13 Paletten, RON-/JSON-Pakete, `a11y` | Umfangreiche GNOME-Stileinstellungen | Übernimmt grundlegendes COSMIC-Design / Akzentfarbe |
| **Berechtigungsmodell** | Ausschließlich lesend, kein `sudo`/Polkit, kein `X-HostWaylandDisplay`, Flatpak `--device=dri` | GNOME-Shell-Erweiterung (im Prozess) | Variiert je nach Applet |

---

## Installation & Schnellstart

### 1. COSMIC Store / Flatpak (Sandbox-Installation)

Sobald Pulse in [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak) veröffentlicht ist, suchen Sie im **COSMIC Store** nach **Pulse** oder fügen Sie das COSMIC-Flatpak-Remote hinzu und installieren Sie über das Terminal:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Innerhalb der Flatpak-Sandbox schränkt die Linux-PID- und Mount-Namensraum-Isolation die Sicht auf Host-`/proc/<pid>`-Prozesslisten und Host-Einhängepunkte ein. Pulse hält seine Sandbox strikt minimal privilegiert (nur `--device=dri`, niemals `--filesystem=host` oder `--filesystem=/sys/*`) und zeigt in diesen Ansichten eine dezente Ein-Klick-Schaltfläche **Systemmonitor öffnen**. Wenn Sie vollständige, nicht durch die Sandbox eingeschränkte Host-Prozess- und Einhängepunkt-Einsicht direkt in Pulse wünschen, installieren Sie das native `.deb`-Paket unten.

### 2. Natives `.deb`-Paket (Vollständige Host-Telemetrie)

Laden Sie das aktuelle `.deb`-Paket und `SHA256SUMS` von [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases) herunter, prüfen Sie die Prüfsumme und installieren Sie:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Oder bauen Sie das `.deb`-Paket lokal aus dem Quellcode (erfordert [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Aus dem Quellcode bauen & Offline-Distro-Paketierung

Installieren Sie stabiles Rust `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) sowie die nativen Pop!_OS-Build-Header:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Klonen Sie das Repository, bauen Sie die Fat-LTO-Release-Binärdatei (`just`) und installieren Sie sie nach `~/.local` (Standard) oder unter einem eigenen Präfix:

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# Optimierte Release-Binärdatei bauen und nach ~/.local installieren
just
just prefix="$HOME/.local" install

# Oder systemweit installieren / deinstallieren
just prefix=/usr/local install
just uninstall
```

**Distributions-Paketierer (`rootdir` / `DESTDIR` & Offline-Vendoring):**

```bash
just vendor                                       # Crates in vendor.tar bündeln (.cargo/config.toml bleibt unverändert)
just build-vendored                               # Mit --release --frozen --offline bauen
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Binärdatei, .desktop, SVGs und metainfo.xml in Zielverzeichnis kopieren
```

### Pulse zum COSMIC-Panel / Dock hinzufügen

1. Öffnen Sie **COSMIC-Einstellungen** → **Desktop** → **Panel** (oder **Dock**).
2. Klicken Sie auf **Panel-Applets konfigurieren** → **Applet hinzufügen**.
3. Wählen Sie **Pulse** aus und platzieren Sie es im gewünschten Panelbereich (**Start**, **Mitte** oder **Ende**).

---

## Unterstützte Sprachen

Pulse wird mit **11 vollständigen Wave-1-LTR-Sprachen** (**`14,289` validierte Fluent-Schlüssel insgesamt; `1,299` Schlüssel pro Sprache**) ausgeliefert, eingebettet über [`i18n-embed`](https://crates.io/crates/i18n-embed) und [Project Fluent](https://projectfluent.org/), ergänzt durch 11-sprachige `.desktop`- und AppStream-`metainfo.xml`-Metadaten sowie übersetzte Dokumentation unter [`docs/i18n/`](..):

| Gebietsschema | Sprache | UI-Katalog | Dokumentation |
| :--- | :--- | :--- | :--- |
| `en` | Englisch *(kanonischer Fallback)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Deutsch (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](./README.md) |
| `es` | Spanisch (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Französisch (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Italienisch (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Japanisch (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Koreanisch (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polnisch (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Portugiesisch — Brasilien (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Russisch (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Chinesisch (vereinfacht) (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Automatische COSMIC-Desktop-Sprachauswahl:** Ordnet regionale Desktop-Kennungen sauber zu (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) und lädt ausschließlich die aktive Sprache plus den englischen Fallback in den Speicher (`+844 kB` `RssAnon` live gemessen unter `de_DE.UTF-8`).
- **Strikte CI-Prüfung (`just check-i18n`):** Erzwingt 100 % Schlüssel-/Variablen-Parität über alle 11 Sprachen, 4-stufige slawische CLDR-Pluralformen (`ru`, `pl`), UTF-8-Bytegrenzen für `PanelStr` (`<= 32` B) und `A11yStr` (`<= 64` B), Markenschutz sowie Breitenbudgets für das `440 px`-Popup.

---

## Ausschließlich lesender Betrieb & Prinzip der geringsten Rechte

Pulse baut auf überprüfbaren, durch CI erzwungenen Sicherheitsgrenzen auf:

- **Ausschließlich lesende Telemetrie:** Liest ausschließlich `/proc`, `/sys`, RTD3-geschützte `libnvidia-ml.so.1` und lesende D-Bus-Endpunkte. Schreibt niemals nach `/sys` oder in Hardware-Steuerungsknoten.
- **Keine Rechteausweitung:** Fordert niemals `root`, `sudo`, `CAP_SYS_RAWIO` oder Polkit-Authentifizierung an.
- **Keine Telemetrie-Unterprozesse:** Ruft niemals Shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` oder `ps` auf.
- **Kein `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` verzichtet vollständig auf `X-HostWaylandDisplay`.
- **Minimale Flatpak-Sandbox:** Verwendet ausschließlich `--device=dri` (niemals `--device=all`, `--filesystem=/sys/*` oder `--filesystem=host`), beschränkt `--share=network` strikt auf die Sichtbarkeit der Host-Netzwerkschnittstellen in `/proc/net/dev` (keine ausgehenden Sockets) und versendet Warnungen über das berechtigungsfreie `org.freedesktop.portal.Notification`.

In [`SECURITY.md`](./SECURITY.md) finden Sie die vollständige Audit-Tabelle aller Flatpak-`finish-args`, das Bedrohungsmodell sowie die SLA für vertrauliche Schwachstellenmeldungen.

---

## Mitwirken & Entwicklung

Beiträge sind herzlich willkommen! Alle Pull Requests müssen die Clean-Room-Originalitätsregeln von Pulse, SPDX-Header, Architektur-Invarianten sowie das **Developer Certificate of Origin (`git commit -s`)** einhalten.

### Schnellstart-Prüfbefehle

```bash
just check                 # Typprüfung für alle Workspace-Crates und Targets
just test                  # Workspace-Tests, pulse-telemetry --all-features, Schutztests & 11-Sprachen-check-i18n
just lint                  # cargo fmt --check, clippy -D warnings und cargo-deny Lizenz-/Advisory-Prüfung
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # 100 % Cargo.lock <-> Flatpak-Parität, Manifest-Härtung & COSMIC-Orbit-Schema prüfen
just verify-agents         # Keine Abweichungen in generierten KI-Harness-Adaptern bestätigen
```

### Workspace-Crate-Grenzen

| Crate | Lizenz | Aufgabenbereich & zulässige Abhängigkeiten |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Headless-3-Stufen-Linux-Telemetrie-Engine (`Hot` / `Warm` / `ColdPush`, 8 Hardware-Domänen, `RingBuffer`). **Keinerlei** Abhängigkeiten von `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` oder `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Versioniertes `cosmic-config`-v1-Schema (RON), 3-Stufen-RGBA-/WCAG-Theming, `DeviceCapabilities` sowie `TopBarFitPlan`/`PollPlan`. **Ausschließlich** `cosmic-config` (`macro`), `serde`, `ron` und `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | COSMIC-Panel-Applet-Binärdatei: `pulse-poller`, wackelfreie obere Leiste, 440 px Frosted-Glass-Bento-Überblick, 7 Reiter, Einstellungen & Farbstudio, Portal-Warnungen und 11-sprachige Fluent-Oberfläche. |

### Einen Sensor-Kollektor oder eine Übersetzung hinzufügen

- **Neuer Hardware-Sensor / Kollektor:** Implementieren Sie einen reinen, durch Unit-Tests abgedeckten ausschließlich lesenden Parser in `crates/pulse-telemetry` (mit passender Zuordnung zu `Hot`, `Warm` oder `ColdPush` und Verifikation ohne Unterprozesse/Schreibvorgänge), stellen Sie eventuelle Fähigkeits-Flags über `pulse_config::DeviceCapabilities` bereit, binden Sie die UI-Ansicht über `fl!()`-Schlüssel an und messen Sie live mit `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Neue oder verbesserte Übersetzung:** Bearbeiten Sie die Fluent-Kataloge in `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (oder die Dokumentationsspiegel unter `docs/i18n/<locale>/`), belassen Sie Marken- und Warenzeichenbegriffe unverändert im Wortlaut und führen Sie `just check-i18n && just test` aus.

### Dokumentationsverzeichnis

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Entwicklungsumgebung, Crate-Grenzen, Invarianten, Lokalisierungsleitfaden und DCO-Richtlinie
- [`SECURITY.md`](./SECURITY.md) — Bedrohungsmodell, vollständiges Audit der Flatpak-`finish-args` und Melden von Schwachstellen
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Live-Benchmarks unter Pop!_OS 26.04, Thread-Aufschlüsselung, `strace`-Audit und 20×-Lecknachweis
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — Release- & Distributions-Checkliste (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Vollständiger Versionsverlauf

---

## Lizenzierung & Markenhinweise

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** steht unter der **GNU General Public License v3.0 only (`GPL-3.0-only`)** — siehe [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** und **`crates/pulse-config`** stehen unter der **Mozilla Public License 2.0 (`MPL-2.0`)** — siehe [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ ist eine Marke von System76, Inc. Pulse (`cosmic-ext-applet-pulse`) ist ein unabhängiges Community-Projekt und steht weder mit System76, Inc. in Verbindung, noch wird es von System76, Inc. gebilligt oder empfohlen. Siehe [`NOTICE`](../../../NOTICE).

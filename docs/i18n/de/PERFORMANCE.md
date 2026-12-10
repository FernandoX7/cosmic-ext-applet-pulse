<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Leistungs- & Release-Härtungs-Audit

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <strong>Deutsch</strong> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Dieses Dokument protokolliert das Live-Produktionsaudit unter Pop!_OS COSMIC 26.04 für Leistung, Syscalls, Speicher-/Thread-Lecks und Belastbarkeit von **Pulse v0.1.0** (`cosmic-ext-applet-pulse`). Jeder unten aufgeführte Wert wurde empirisch auf realer Hardware innerhalb von `cosmic-panel` gemessen; nichts wurde geschätzt oder hochgerechnet.

---

## 1. Testhardware, Betriebssystem & Build-Umgebung

| Komponente | Verifizierter Wert |
| :--- | :--- |
| **System** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 Kerne / 24 Threads) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, Treiber `595.104.02`, PCI Runtime PM `active` / `control=on`) |
| **Arbeitsspeicher** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM (`zram0`) |
| **Display** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **200% HiDPI-Skalierung**) |
| **Betriebssystem & Kernel** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Panel** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **GUI- / Laufzeit-Pins** | `libcosmic 1.0.0` & `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (`tiny-skia`-Software-Renderer, kein `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (Tokio-exklusiv), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Allokator- / Laufzeitschutz** | `mallopt(M_ARENA_MAX, 2)` beim Start, `malloc_trim(0)` beim Schließen des Popups, `TOKIO_WORKER_THREADS=1` |

### Audit der Release-Binärdatei (`cargo build --release -p cosmic-ext-applet-pulse`)

Erstellt mit dem Workspace-Profil `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` auf x86_64).

| Messgröße | Basis vor Härtung (`99d013f`) | Finales Release (`86c0533`) | Delta |
| :--- | :--- | :--- | :--- |
| **Dateigröße (gestrippt, mit Fluent i18n)** | `21,453,792` B (`20.46 MiB`, 1,268 Schlüssel) | **`21,491,552` B (`20.50 MiB`, 1,276 Schlüssel)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, inkl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Binärformat (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Identisch |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **Natives `.deb` (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Verifiziert (`dpkg-deb -I/-c`) |
| **Dynamische Bibliotheken (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**kein** `libvulkan`, **kein** `libEGL`/`libGL`, **kein** fest verlinktes `libnvidia-ml`) | Keine neuen Abhängigkeiten |

> **Hinweis zur Binärgröße:** Obwohl die vollständige Panel-Leistenplatz-Engine (`pulse_config::budget`), die Oberfläche des Leistenplatz-Studios (`Ausgeblendet — kein Platz`-Plaketten, Live-Budgetanzeige, Vorlagenbreitenkarten), die quantisierte selektive `TabChartCaches`-Invalidierung, die sofortige `PackageOnly`-Freigabe von Pro-Kern-FDs (`86c0533`) sowie 8 neue Fluent-Schlüssel hinzugekommen sind, hielten gemeinsame Style-Primitive (`widgets/primitives.rs`), vereinheitlichtes `ChartProgram`-Dispatching und `.sort_unstable_by` das Netto-Release-Wachstum bei **`+36.9 KiB` (`+0.18%`)**. Die vollständigen Live-Messungen für Leerlauf/`strace`/20×/geöffnetes Popup unten wurden auf `5e87307` aufgezeichnet, und der sofortige FD-Abfall von `114 → 83` nach dem Schließen wurde über 5 Live-Zyklen direkt auf `86c0533` stichprobenartig verifiziert. Den anschließenden Release-Fußabdruck nach der 11-sprachigen Wave-1-Internationalisierung und `DeviceCapabilities` (`22,417,632` B / `21.38 MiB` Binärdatei, `6,537,296` B / `6.23 MiB` `.deb`, `14,289` validierte Schlüssel / `1,299` pro Sprache) sowie das Live-Leerlauf-Audit unter `de_DE.UTF-8` finden Sie in [Abschnitt 9](#9-release-fußabdruck-nach-11-sprachen-internationalisierung--devicecapabilities).

---

## 2. Zusammenfassung — Zielbudgets vs. Live-Messergebnisse (`5e87307`)

| Audit-Kategorie | Zielbudget | Live-Messergebnis (`5e87307`) | Status |
| :--- | :--- | :--- | :---: |
| **Threads im geschlossenen Leerlauf (ohne GPU / RTD3)** | `<= 8` Threads (`TOKIO_WORKER_THREADS=1`) | **`8` Threads** (`8` min / `8` max über 120 s) | BESTANDEN |
| **Threads im geschlossenen Leerlauf (Active-D0 NVML)** | Exaktes Active-D0-Delta dokumentieren | **`9` Threads** (`+1` `cuda0000b00002d`-NVIDIA-Treiberthread) | BESTANDEN |
| **RSS im geschlossenen Leerlauf (ohne GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FDs) | BESTANDEN |
| **RSS im geschlossenen Leerlauf (Active-D0 NVML)** | Exaktes Active-D0-Delta dokumentieren | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` NVIDIA-Treiberdelta; `464 kB` Shmem; `74` FDs) | BESTANDEN |
| **Nachweis: kein NVML bei ausgeblendeter GPU** | Aktiviertes, ausgeblendetes GPU-Element lädt `0 kB` NVML | **`0` NVIDIA-/CUDA-`.so`-Mappings (`0 kB`)**, **`8` Threads**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FDs | BESTANDEN |
| **CPU im geschlossenen Leerlauf (120 s, ohne GPU)** | `< 0.5%` von 1 Kern | **`0.0833%`** von 1 Kern (`10` Ticks in `120.001 s` — **`-23.1%`** ggü. Basiswert `0.1083%`) | BESTANDEN |
| **CPU im geschlossenen Leerlauf (120 s, Active-D0 NVML)** | `< 0.5%` von 1 Kern | **`0.1083%`** von 1 Kern (`13` Ticks in `120.001 s` — **`-13.4%`** ggü. Basiswert `0.1250%`) | BESTANDEN |
| **`zbus 6`-Thread-Richtlinie** | Keine `zbus 6`-`async-io`- / `blocking`-Threads | **Verifiziert über `Cargo.lock` + `strace`**: `zbus 6.6.0` ist strikt Tokio-exklusiv; das einzelne Paar `async-io` + `blocking-1` stammt vom vorgelagerten `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | BESTANDEN |
| **Telemetrie-Unterprozess-`execve`-Aufrufe** | `0` Telemetrie-Unterprozesse in `strace` | **`0`** in `62.67 s` Fall A & `32.64 s` Fall B im Dauerbetrieb (`0` Telemetrie-Unterprozesse über die gesamte Laufzeit) | BESTANDEN |
| **Hochfrequente `timerfd`-Redraw-Schleifen** | Keine 10–30 ms `timerfd`-Schleifen | **`0`** `timerfd_settime`-Aufrufe in `62.67 s` Fall A & `32.64 s` Fall B im Dauerbetrieb | BESTANDEN |
| **20× Popup-Öffnen/Schließen-Lecknachweis** | `0` Thread-/SHM-/FD-Lecks; sofortiger FD-Abfall & `malloc_trim(0)` | **20/20 verifiziert (`5e87307`) + 5/5 Sofort-FD-Stichprobe (`86c0533`)**: `9 ↔ 10 ↔ 9` Thr, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FDs sofort bei `+0.3 s`** (`0` transiente `107`-Schnappschüsse), `~12.2 MiB` pro Schließen freigegeben | BESTANDEN |
| **CPU bei geöffnetem Popup (440 px @ 200% HiDPI)** | Ehrliche Live-Messung über alle Ansichten | **`2.53%`** Überblick (`-11.8%` ggü. `2.87%`), **`1.00%`** Pausiert (`0.25%` UI), **`0.58%–3.00%`** über 7 Reiter (**GPU `-31.6%`**, **Datenträger `-46.4%`**, **Strom `-30.1%`**, **RAM `-13.0%`**), **`0.60%`** Einstellungen | BESTANDEN |
| **P0-Panel-Überlauf- & Ausrichtungs-Belastungstest** | Kein `cosmic-panel`-Einfrieren, keine Abstürze oder Popup-Fehler | **100 % BESTANDEN**: alle 5 Vorlagen + 8 Module @ Schriftgröße Groß (`1,511/540 px · 6 ausgeblendet`) + `Top→Left→Bottom→Right→Top` bei geöffneten Einstellungen; unveränderte Panel-PID `3710690`, `0` Popup-Protokollfehler | BESTANDEN |
| **Belastung: Schnelle Design-/Ausrichtungswechsel & defektes RON** | Keine Abstürze, keine Panics, keine Thread-/FD-Lecks | **Alle BESTANDEN**: 25 COSMIC-Designwechsel, 8 Panel-Ausrichtungswechsel, Kaltstart- & Hot-Reload-Wiederherstellung defekter RON-Dateien | BESTANDEN |

---

## 3. 120-Sekunden-Leerlauf-Audit bei geschlossenem Panel

Zwei saubere 120-Sekunden-Leerlauffenster wurden live im `cosmic-panel` beim standardmäßigen Abfrageintervall von `2000 ms` im geschlossenen Zustand (`closed_poll_ms = 2000`) ohne synthetische Maus- oder Tastaturaktivität aufgezeichnet:

- **Fall A (Obere Leiste ohne GPU):** `PerformancePro` mit aktiven Elementen für CPU (Sparkline + Package-Temperatur), Arbeitsspeicher (% + Balken) und Netzwerk — das GPU-Element ist nicht im Layout enthalten, sodass `PollMask` `GPU_NVML` ausschließt und `libnvidia-ml.so.1` niemals per `dlopen` geladen wird. Dies entspricht Systemen ohne aktive dedizierte NVIDIA-GPU oder Hybrid-Laptops mit im PCI-D3cold-Zustand ruhender dGPU.
- **Fall B (Active-D0 NVIDIA GPU):** Standardkonfiguration `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Arbeitsspeicher + Netzwerk) auf dem Bonobo WS mit aktiv in PCI D0 gehaltener RTX 5090 Laptop GPU (`runtime_status = active`).

### Vergleich von Speicher, Threads, FDs & 120-s-CPU (`5e87307`)

| Messgröße | Fall A: Ohne GPU (`PID 3885161`) | Fall B: Active-D0 NVML (`PID 3886162`) | Active-D0-NVML-Delta | Basis vor Härtung (Fall A / Fall B) |
| :--- | :---: | :---: | :---: | :---: |
| **Audit-Dauer** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120-s-Leerlauf-CPU (1 Kern)** | **`0.0833%`** (`10` Ticks: `5u` + `5s`) | **`0.1083%`** (`13` Ticks: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Kontextwechsel Hauptthread / Sek.** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(frühere Basis summierte alle Threads: `10.86` / `11.22 /s`)* |
| **VmRSS (Start → Ende)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (privater Heap / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (geteilter Code / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (breiteres GPU-Element) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Threads (Min / Max / Ende)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Offene Dateideskriptoren (Min / Max / Ende)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **Gemappte NVIDIA-/CUDA-`.so` (`smaps`)** | `0 kB` (`0` Mappings) | `5,628 kB` Datei-RSS (`11` Mappings: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | Exakte Treiberkosten | Identisch |

### Nachweis: kein NVML bei wegen Platzmangel ausgeblendeter GPU (`PID 3884294`)

Um zu belegen, dass `pulse_config::TopBarConfig::required_poll_plan_for_fit` `PollMask::GPU_NVML` immer dann ausschließt, wenn ein **aktiviertes** nachrangiges GPU-Element im geschlossenen Zustand wegen Panelplatzmangel ausgeblendet wird, wurde Pulse frisch mit einem 5-Modul-Layout in Schriftgröße `Groß` (`CPU | Arbeitsspeicher | Netzwerk | Datenträger | GPU`) gestartet, bei dem `CPU` und `Arbeitsspeicher` die `540 px`-Panelobergrenze ausfüllen und das aktivierte `GPU`-Element wegen Platzmangel ausgeblendet wird:

| Messgröße | Messergebnis (`PID 3884294`, stabilisiert nach 6 geschlossenen Ticks) | Bewertung |
| :--- | :--- | :---: |
| **`/proc/<pid>/smaps` NVIDIA- / CUDA- / NVML-Mappings** | **`0` Mappings (`0 kB` virtuelle Größe, `0 kB` RSS)** | **BESTANDEN — Kein NVML-`dlopen`** |
| **Threads** | **`8`** (kein `cuda0000b00002d`-Worker-Thread gestartet) | **BESTANDEN** |
| **VmRSS / PSS / RssShmem / Offene FDs** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FDs | **BESTANDEN** |

> **Warum Active-D0 NVML ~20 MiB RSS hinzufügt:** Selbst wenn Pulse selbst keinerlei GPU-Puffer anlegt, zieht NVIDIAs `libnvidia-ml.so.595.104.02` die Bibliothek `libcuda.so.595.104.02` nach, die `5.50 MiB` geteilten Code plus `~16 MiB` privaten Treiber-`.bss`/Heap mappt und einen `cuda0000b00002d`-Ereignisthread startet. Ist das GPU-Element deaktiviert, wegen Platzmangel ausgeblendet oder befinden sich alle NVIDIA-GPUs im PCI-D3cold-Ruhezustand (`rtd3_sleep_guard = true`), überspringt Pulse `Nvml::init()` vollständig — es werden keine NVIDIA-Bibliotheken gemappt und der geschlossene Leerlauf bleibt bei **`8` Threads / `28.4–29.2 MiB` RSS (`24.1–24.9 MiB` PSS)**.
>
> **Ehrlicher RSS-Hinweis ggü. Vor-i18n-Basis:** Gegenüber der Vor-i18n-Basis (`27.38 MiB` Fall A / `47.45 MiB` Fall B) stieg der RSS im geschlossenen Zustand nach einem Kaltstart um `~1.8 MiB` (`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) durch das eingebettete 1,276-Schlüssel-Fluent-Lokalisierungspaket sowie Leistenplatz- und Selektiv-Cache-Zustand, während die **120-s-Leerlauf-CPU um `-23.1%` (Fall A) bzw. `-13.4%` (Fall B)** und der geschlossene Wayland-SHM um **`-16` bis `-24 kB`** sanken.

---

## 4. Vollständige `/proc/<pid>/task/*/comm`-Thread-Aufschlüsselung

Verifiziert über `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, `strace -f` `clone3`/`prctl(PR_SET_NAME)`-Startprotokoll und den Abhängigkeitsgraphen aus `Cargo.lock`:

| # | Thread-`comm` | `wchan` (Leerlauf) | Fall A (120-s-CPU) | Fall B (120-s-CPU) | Exakte Herkunft & Rolle |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` Ticks) | `0.075%` (`9` Ticks) | Haupt-UI- & Wayland-Ereignisschleife (`winit`/`iced`/`tiny-skia`) |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | Einzelner Tokio-Runtime-Worker (`TOKIO_WORKER_THREADS=1`); führt `cosmic-config`-Watcher & verzögertes Cold-Tier-`zbus 6.6.0` aus |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | `libcosmic`- / `sctk`-`calloop`-Wayland-Protokollthread für `cosmic_panel_applet` (in `strace` beim Empfang von `cosmic_panel_applet`-Registry-Ereignissen verifiziert) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | `smithay-clipboard 0.8.0` Wayland-Data-Device-Thread, gestartet von `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` Ticks) | `0.042%` (`5` Ticks) | Einziger dedizierter OS-Telemetrie-Thread von Pulse (`mpsc::recv_timeout` schläft sauber zwischen Abrufen; keine zusätzlichen Timer-Threads) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | Vorgelagerter `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) AT-SPI2-Adapterthread zur Beobachtung von `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | Vorgelagerter `zbus 5.19.0`-Blocking-Pool-Thread, ausschließlich gestartet von #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` Ticks) | `0.000%` (`0` Ticks) | Vorgelagerter `zbus 5.19.0`-`async-io`-Reaktorthread, ausschließlich gestartet von #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(nicht vorhanden)* | `0.000%` (`0` Ticks) | **Nur Active-D0 NVIDIA:** interner `libcuda.so.595.104.02`-Treiber-Ereignisthread für PCI-Bus `0000:02` |
| 10 | `tokio-rt-worker` *(transient, nur bei geöffnetem Popup)* | `ep_poll` | *(nicht vorhanden)* | *(nicht vorhanden)* | **Nur bei geöffnetem Popup:** `libcosmic` `activation_token_subscription` Wayland-Handlerthread (erbt `tokio-rt-worker`-`comm` via `std::thread::spawn` aus Tokio); beendet sich sauber bei `token_tx = None` bei jedem Schließen des Popups |

### Verifikation des Tokio-exklusiven `zbus 6` (`Cargo.lock`)

Die direkte Prüfung von `Cargo.lock` bestätigt, dass der eigene D-Bus-Stack von Pulse **keinerlei** `async-io`- oder `blocking`-Abhängigkeiten besitzt:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (hängt AUSSCHLIESSLICH von `zbus_macros`, `zbus_utils` ab; läuft strikt auf dem einzelnen Tokio-Worker von Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (hängt von `async-io` + `blocking` ab). Diese vorgelagerte `libcosmic`-`a11y`-Abhängigkeit ist die einzige Quelle der Threads #6–#8.

### Verifikation dauerhafter Hot-Tier-`OwnedFd`s (Fall A, `55` FDs)

Die Inspektion von `/proc/3885161/fd` während Fall A bestätigt **keine** dauerhaften FDs auf langsamen `hwmon`-Bussen (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- Dauerhafte Hot-Tier-`OwnedFd`s auf `/proc` & `/sys`: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — ausschließlich einzelner Package-Sensor), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` sowie `{operstate,carrier}`-Knoten pro NIC.
- Laufzeit-FDs: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (alle deaktiviert), `3` `pipe`, `5` SHM/memfd.

---

## 5. `strace`-Syscall-Audit im Dauerbetrieb

Da Pop!_OS standardmäßig `kernel.yama.ptrace_scope = 1` verwendet, wurde `strace -f -ttt -T` als direkter Elternprozess von `cosmic-ext-applet-pulse` innerhalb von `cosmic-panel` gestartet (100 % YAMA-konform ohne `sudo`, unter Beibehaltung des vererbten `WAYLAND_SOCKET`-FDs) — in separaten Läufen unabhängig von den ohne `strace` durchgeführten 120-s-CPU-Messungen. Die ersten `15.0 s` der Start-/Aufwärmphase wurden ausgeschlossen, um den reinen Dauerbetrieb im geschlossenen Panel zu isolieren.

### Fall A — Geschlossener Leerlauf ohne GPU (`62.67 s` Dauerbetriebsfenster: `t = 15.0 s .. 77.67 s`)

- **Syscalls gesamt:** `3,020` Aufrufe in `62.67 s` = **`48.19 Syscalls/Sek.`** über alle 8 Threads (ggü. `48.45/s` Basis vor der Härtung)
- **`execve` / `execveat` im Dauerbetrieb:** **`0`** (keine Telemetrie-Unterprozesse über die gesamte Laufzeit; die einzigen `execve`-Aufrufe beim Start waren vorgelagerte `winit-wayland`/`sctk-adwaita`-Schrift-/Portal-Abfragen `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` im Dauerbetrieb:** **`0`**
- **NVML-`ioctl` im Dauerbetrieb:** **`0`** (`0` `/dev/nvidia*`-FDs geöffnet)

| Syscall | Aufrufe (`62.67 s`) | Aufrufe / Sek. | Rolle |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Dauerhafte Hot-Tier-`OwnedFd`-Telemetrielesevorgänge |
| `futex` | 724 | 11.55 | `pulse-poller` `mpsc::recv_timeout(2s)`-Schlafphase + Mutex-Übergaben |
| `read` | 313 | 4.99 | Eventfd-/Pipe-Aufwachvorgänge (nicht-blockierendes Leeren mit `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | `calloop`- / `winit`-Ereignisschleifen-Registrierung |
| `epoll_pwait` | 251 | 4.01 | Leerlauf-Wartephasen von Haupt-UI + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Eventfd-Aufwachbenachrichtigungen |
| `epoll_wait` | 140 | 2.23 | Leerlauf-Wartephasen von Tokio-Worker + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Wayland-Socket-Lesevorgänge |
| `brk` | 60 | 0.96 | Kleinere glibc-Heap-Anpassungen (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Exakte 2.0-s-Wayland-Frame-Commits im geschlossenen Panel (`31` in `62.67 s`)** |
| `madvise` | 18 | 0.29 | Rückgabe von Heap-Speicherseiten |
| `openat` | 10 | 0.16 | **Warm-Tier-`/sys/class/net/<nic>/speed` einmal alle `6.0 s`** |
| `close` | 10 | 0.16 | Passendes Schließen der Warm-Tier-NIC-Geschwindigkeitsprüfung |
| `mprotect` | 2 | 0.03 | Seitenschutz-Aktualisierungen des Allokators |

### Fall B — Geschlossener Leerlauf mit Active-D0 NVML (`32.64 s` Dauerbetriebsfenster: `t = 15.0 s .. 47.64 s`)

- **Syscalls gesamt:** `1,849` Aufrufe in `32.64 s` = **`56.64 Syscalls/Sek.`** über alle 9 Threads (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` im Dauerbetrieb:** **`0`** | **`timerfd_settime` im Dauerbetrieb:** **`0`**
- **NVML-`ioctl`-Taktung (ADR-0003-Nachweis):** **`2` Aufrufe in `32.64 s` (`0.061 /s`)** — empirischer Nachweis, dass nach `3` aufeinanderfolgenden `0%`-GPU-Auslastungsmessungen das **ADR-0003-15-Sekunden-Leerlauf-Backoff** Active-D0-NVML-Abfragen von alle `2 s` auf einmal alle `15 s` drosselt, sodass das Kernel-PCI-Runtime-PM ungestört in D3cold wechseln kann.

---

## 6. 20×-Lecknachweis beim Öffnen & Schließen des Popups

### Methodik

Live durchgeführt auf einer frischen `5e87307`-Pulse-Instanz mit Standardkonfiguration (`PID 3886162`, Active-D0 RTX 5090 aktiviert) mittels `/dev/uinput` (virtueller Absolutzeiger via `python3-evdev` unter regulärer Seat-ACL, ohne Root/`sudo`), der echte Wayland-Zeigerklicks über `cosmic-comp` → `cosmic-panel` sendet — gefolgt von einer 5-Zyklen-Sofort-FD-Stichprobe auf dem finalen `86c0533` (`PID 3917621`):
1. Zeiger an eine neutrale Koordinate bewegen und das CPU-Element von Pulse auf dem oberen Panel anklicken, um das `440 px` breite Frosted-Glass-Bento-Popup zu öffnen.
2. Geöffneten Zustand maschinell verifizieren (`RssShmem > 4,000 kB` und `Threads >= 10`), im geöffneten Zustand messen (`+1.5 s`) und `/proc/<pid>/{status,smaps_rollup,fd}` protokollieren.
3. Die Schließen-Schaltfläche (`×`) in der Popup-Kopfzeile anklicken.
4. Geschlossenen Zustand maschinell verifizieren (`RssShmem < 1,000 kB` und `Threads == 9`), sofort nach dem Schließen (`+0.3 s` für `malloc_trim(0)`, Beendigung des Wayland-Threads und FD-Abfall) sowie im stabilisierten Zustand (`+1.5 s`) messen und `/proc/<pid>/{status,smaps_rollup,fd}` protokollieren.
5. **20 aufeinanderfolgende Zyklen** wiederholen (`20/20` Öffnungen verifiziert, `20/20` Schließungen verifiziert), anschließend `+5.0 s` geschlossen ruhen lassen.

### Lecknachweis-Tabelle (`PID 3886162`, nach Härtung `5e87307`)

| Messpunkt | VmRSS | RssAnon | RssShmem | PSS | Threads | Offene FDs (+0.3 s → +1.5 s) | Hinweise |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Basis (0 Öffnungen, geschlossen)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Kalter geschlossener Zustand vor erstem Popup |
| **Zyklus 1 — Geöffnet** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` Token-Thread, `+10.27 MiB` 2×-HiDPI-SHM, verzögertes `zbus 6` + `AllCores`-FDs |
| **Zyklus 1 — Geschlossen** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` durch `malloc_trim(0)` + SHM-Freigabe zurückgewonnen; `+9` einmalige verzögerte `zbus 6`-/Warm-Tier-FDs |
| **Zyklus 5 — Geöffnet** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Identische `10` Threads, `10,976 kB` SHM, `114` FDs |
| **Zyklus 5 — Geschlossen** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` Thread-/SHM-/FD-Delta ggü. Zyklus 1 |
| **Zyklus 10 — Geöffnet** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Identische `10` Threads, `10,976 kB` SHM, `114` FDs |
| **Zyklus 10 — Geschlossen** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Abflachendes RSS-Plateau (`+128 kB` über 5 Zyklen) |
| **Zyklus 15 — Geöffnet** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Identische `10` Threads, `10,976 kB` SHM, `114` FDs |
| **Zyklus 15 — Geschlossen** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Nur `+32 kB` über Zyklen 10–15 |
| **Zyklus 20 — Geöffnet** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Identische `10` Threads, `10,976 kB` SHM, `114` FDs |
| **Zyklus 20 — Geschlossen** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` Thread-Leck, `0 kB` SHM-Leck, `0` FD-Leck über alle 20 Zyklen** |
| **Stabilisiert nach 20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 Zyklen verifiziert; `+552 kB` gesamt Zyklus 1→20 (`-88 kB` enger als Basis `+640 kB`)** |

### Leckanalyse
- **Keine Thread-Lecks (`9 → 10 → 9` in 20/20 Zyklen):** Belegt, dass das Binden von `activation_token_subscription` in `PulseApplet::subscription` an `self.nav.popup` sowie das Verwerfen von `self.token_tx = None` in `finish_popup_close()` den Wayland-Aktivierungstoken-Handlerthread von `libcosmic` bei jedem Schließen sauber beendet.
- **Keine Wayland-SHM-Lecks (`464 → 10,976 → 464 kB` in 20/20 Zyklen):** Die vollständige `10.27 MiB` große `softbuffer`-Popup-Pufferbelegung wird bei jedem `destroy_popup` freigegeben.
- **Sofortiger FD-Abgleich nach dem Schließen (`114 → 83` sofort bei `+0.3 s`, verifiziert auf `86c0533`):** Auf `5e87307` fielen Wayland-Oberflächen-FDs sofort ab (`114 → 107` bei `+0.3 s`), während `CpuCollector` seine 24 Pro-Kern-`coretemp`-FDs erst beim nächsten Abruf schloss (`107 → 83` bis `+1.5 s`). Nach `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` ruft `close_core_fds()` sofort ohne Warten auf den nächsten Abruf auf) bestätigte eine 5-Zyklen-Live-Stichprobe auf `PID 3917621` **`114 → 83` FDs sofort bei `+0.3 s` in `5/5` Zyklen** (`0` transiente `107`-Schnappschüsse, `9 ↔ 10 ↔ 9` Threads, `464 ↔ 10,976 ↔ 464 kB` SHM, unveränderte `cosmic-panel`-PID `3710690`, `0` Popup-Protokollfehler). Der Wechsel zu nicht-thermischen Reitern (GPU, Datenträger, Arbeitsspeicher, Netzwerk, Strom, Einstellungen) senkt die FDs ebenfalls sofort von `114 → 90`.
- **Asymptotisches RSS-Plateau via `malloc_trim(0)`:** Der RSS im geschlossenen Zustand fällt bei jedem Schließen sofort um **`~12.2 MiB`**. Das Restdelta von `+552 kB` zwischen Zyklus 1 Geschlossen (`52,300 kB`) und Zyklus 20 Geschlossen (`52,852 kB`) flacht sauber ab (`+300 kB` in Zyklen 1–5 → `+128 kB` in 5–10 → `+32 kB` in 10–15 → `+92 kB` in 15–20), während sich Verlaufs-Ringpuffer und `cosmic-text`-Glyphen-Caches stabilisieren.

---

## 7. Belastbarkeitstests

### 7.1 Schnelle COSMIC-Designwechsel
Live-Desktop-Designkonfigurationen (`com.system76.CosmicTheme.{Mode,Dark,Light}`) wurden zwischen **Hell**, **Dunkel**, **Hoher Kontrast (`is_high_contrast = true`)**, **Frosted Glass Aus/Ein (`frosted_applets = false/true`, `frosted = Low/High`)** und **Benutzerdefinierter Akzentfarbe (`#FF9F1CFF` Bernstein / `#2EC4B6FF` Smaragd)** auf Live-Panel `PID 3509237` umgeschaltet (insgesamt 25 schnelle Übergänge über 2 Prüfläufe, im Abstand von `0.7–0.8 s`):
- **Abstürze / Neustarts:** `0` (`same_pid = true` über alle 25 Übergänge)
- **Thread- / FD- / SHM-Stabilität:** Durchgehend konstant `9` Threads, `74` FDs, `488 kB` SHM bei jedem Wechsel
- **RSS-Rahmen:** `48,916 kB` Basis → `49,016 kB` nach Wiederherstellung (`+100 kB` gesamt über 25 vollständige Design-Neuladevorgänge)

### 7.2 Horizontale ↔ vertikale Panel-Ausrichtungswechsel
`com.system76.CosmicPanel.Panel/v1/anchor` wurde live über `Top → Left → Bottom → Right → Top` für 2 vollständige Durchläufe (`8` Übergänge, jeweils `1.5 s` Verweilzeit) auf `PID 3509237` durchgeschaltet:
- **Abstürze / Layout-Blockaden:** `0` (`same_pid = true` über alle 8 Übergänge)
- **Ressourcenstabilität:** Identische `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` Threads und `74` FDs in jeder horizontalen und vertikalen Ausrichtung.

### 7.3 Wiederherstellung defekter & unvollständiger RON-Konfigurationen
1. **Kaltstart-Beschädigungstest:** Pulse gestoppt und anschließend beschädigte RON-Dateien in `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/` geschrieben:
   - `top_bar`: mitten in einer Struktur abgeschnitten (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: fehlerhafte Syntax (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: Typkonflikt (`"not_a_u64_interval"`)
   - `units`: **gültiger** Teilschlüssel (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Ergebnis:** Pulse startete sauber kalt (`PID 3540951`), fiel für die defekten Schlüssel auf `PerformancePro`-Standardwerte zurück, **behielt aber die gültigen `units` bei** (visuell verifiziert durch Darstellung von `°F` und `Kbps` im Live-Panel) und lief in einer 10-s-Prüfung fehlerfrei (`0.10%` CPU, `48,752 kB` RSS, `9` Threads, `74` FDs, keine Panics in `journalctl`).
2. **Live-Hot-Reload-Beschädigungstest:** Während `PID 3540951` lief, wurden ungültige `alerts` (`CORRUPT_HOT_WRITE(((`) und ein überlaufendes `open_poll_ms` (`42949672959999999999999999`) direkt nach `v1/` geschrieben.
   - **Ergebnis:** Keine Abstürze (`same_pid = true`), konstant `9` Threads & `74` FDs, `48,884 kB` RSS, keine Panics in `journalctl`.

### 7.4 P0-Panel-Überlauf- & Ausrichtungs-Einfrier-Belastungstest (`5e87307`)
Mit installiertem `X-OverflowMinSize=1` und laufendem `cosmic-panel` PID `3710690` wurde das Popup **Einstellungen → Leiste** von Pulse geöffnet und ununterbrochen offen gehalten über:
1. Alle **5 Ein-Klick-Vorlagen** (*Minimalistisch*, *Leistung Pro*, *Temperaturwächter*, *Energieleiste*, *Nur Mikroringe*), live nacheinander angeklickt.
2. Ein **8-Modul-Stresslayout in Schriftgröße `Groß`** (`1,511 / 540 px · 6 wegen Platzmangel ausgeblendet`), mit visueller Bestätigung des aktiven Ausblendens in der oberen Leiste (`2/8` passende Elemente sauber innerhalb des `540 px`-Limits gerendert) sowie der bernsteinfarbenen Live-Modulplaketten `Ausgeblendet — kein Platz` in den Einstellungen.
3. Vollständigen **4-Ausrichtungen-Live-Panelzyklus** (`Top → Left → Bottom → Right → Top`) bei dauerhaft geöffneten Einstellungen.
4. Reaktionsprüfung nach dem Belastungstest: Die Panel-Uhr lief sauber weiter (`03:48:59 → 03:49:01`) und ein Klick auf Pulse schaltete das Popup sauber um (`4,304 ↔ 14,816 kB` SHM).
- **Ergebnis: 100 % BESTANDEN.** `cosmic-panel` PID `3710690` blieb unverändert, `journalctl --user` verzeichnete **`0`** `No parent surface found for popup`- und **`0`** `surface missing from known popups`-Meldungen, und es traten weder Einfrieren noch Applet-Abstürze auf.

---

## 8. CPU bei geöffnetem Popup & `libcosmic`-`Autosize`-Analyse (`5e87307`)

Live gemessen auf `PID 3886162` (`440 px` logische Breite = `880 px` physisch @ 200% HiDPI-Skalierung, Frosted Glass aktiviert, Active-D0 RTX 5090, `open_poll_ms = 1000`), mit neutral platziertem Mauszeiger bei `(40, 1200)` zur Vermeidung von Hover-Rauschen, im direkten Vergleich zur Basis `99d013f` vor der Härtung:

| Popup-Ansicht | Fenster | CPU nach Härtung (`5e87307`) | Basis vor Härtung | Delta | Haupt-UI / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Thr / FDs |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Überblick (Live 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Überblick (Pausiert 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **CPU-Reiter (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **GPU-Reiter (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Sensoren-/Lüfter-Reiter (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Datenträger-Reiter (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **RAM-Reiter (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Netzwerk-Reiter (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Strom-Reiter (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Einstellungsstudio** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Nach Reitern geschlossen (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Ehrliche Analyse der CPU-Last bei geöffnetem Popup & `libcosmic`-`Autosize`
1. **Deutliche Gewinne durch selektives Caching über Detailreiter & Überblick:** Das Ersetzen von blindem `clear_all()` bei jedem 1-Hz-Tick durch quantisierte, auf den aktiven Reiter beschränkte `TabChartCaches`-Invalidierung, das Beschränken von `OverviewChartCaches` auf `TabId::Overview`, das Bündeln von Pro-Kern-Rasterfüllungen und das Zusammenfassen flacher Sparkline-Abschnitte senkten die Live-CPU um **`-46.4%` bei Datenträgern (`1.25% → 0.67%`)**, **`-31.6%` bei GPU (`1.58% → 1.08%`)**, **`-30.1%` bei Strom (`0.83% → 0.58%`)**, **`-13.0%` bei RAM (`1.92% → 1.67%`)**, **`-11.8%` im Überblick (`2.87% → 2.53%`, `-22.5%` UI-Thread)** sowie **`-6.8%` bei Sensoren (`2.50% → 2.33%`)**, während das **Einstellungsstudio trotz neuer Live-Leistenplatz-Anzeige exakt stabil bei `0.60%`** blieb.
2. **Keine unkontrollierte `Autosize`-Redraw-Schleife im Leerlauf:** In `libcosmic@3479b2fd` hüllt `popup_container()` das Popup in `Autosize` (`src/widget/autosize.rs`), und `iced/winit/src/lib.rs:1423–1467` injiziert bei jedem aktiven Fenster-Update `Event::Wayland(RequestResize)` und vergleicht `requested_size.cast::<u32>()` mit den physischen Oberflächenmaßen. Das Pausieren der Live-Überblick-Telemetrie senkt den Haupt-UI-Thread von `2.07%` auf **`0.25%`** (3 Ticks in `12.0 s`) und bestätigt, dass das feste `440 px`-Layout von Pulse (`POPUP_TARGET_WIDTH`) niemals eine Configure-/Resize-Rückkopplungsschleife auslöst.
3. **Woher die verbleibenden `~2.1%` UI-Kosten im Live-Überblick stammen:** Da Pulse bewusst auf `wgpu` verzichtet, um `~150–300 MiB` Vulkan-/Mesa-GPU-Kontext-RSS in einem Panel-Applet zu vermeiden, rasterisiert jede `1 Hz`-Telemetrieaktualisierung das `440×~750` logische (`880×~1500` physische @ 200% HiDPI) halbtransparente Frosted-Glass-Bento-Dashboard auf der CPU via `iced_tiny_skia`, führt einen `Autosize`-Layoutdurchlauf aus und überträgt per `softbuffer`-SHM. Da `libcosmic` das Popup nur offen hält, solange der Benutzer aktiv hineinschaut, kehrt die gesamte Desktop-Belastung im Augenblick des Schließens wieder auf **`0.083%–0.108%`** zurück.
4. **End-to-End-Ressourcensteuerung nach aktivem Reiter greift:** Der Wechsel von Überblick/CPU/Sensoren (`114` FDs) zu GPU, Datenträger, RAM, Netzwerk, Strom oder Einstellungen gibt sofort alle 24 `coretemp`-`AllCores`-FDs frei (`114 → 90` FDs), und `pulse-poller` sinkt auf Reitern ohne `/proc/[pid]/stat`-Scan (`TOP_PROCS`) auf `0.08%`.

---

## 9. Release-Fußabdruck nach 11-Sprachen-Internationalisierung & `DeviceCapabilities`

Nach der 1-Sprache-Basis (`86c0533`) erreichte Pulse zwei abschließende v0.1.0-Meilensteine mit **keinen Änderungen an `Cargo.lock`-Abhängigkeiten** (Flatpak-`cargo-sources.json` unverändert):

1. **Wave-1-Lokalisierung in 11 Sprachen (`cf39170` / `176def4`):** 10 vollständige LTR-Fluent-Kataloge ergänzt (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; historischer Meilenstein von `14,036` eingebetteten Schlüsseln insgesamt / `1,276` pro Sprache), lokalisierte `.desktop`-Metadaten sowie visuelle Live-440-px-Audit-Anpassungen.
2. **Geräteübergreifende `DeviceCapabilities`-Härtung & 11-sprachige AppStream-Metainfo (`5505ec6`..`1e0aec7`):** Syscall-freies `DeviceCapabilities`-Modell, sichtbarkeitsbewusstes Leistenplatz-Budgeting (`fit_top_bar_to_budget_with_visibility`), Härtung der Zswap-/Doppelakku-/DRM-/ARM64-Kollektoren, Umbenennung zum Reiter `Sensoren`, adaptive Zustände für `Energiesparen` & `Software-Anzeige`, 11-sprachige `metainfo.xml` sowie netto `+23` Fluent-Schlüssel pro Sprache (**`14,289` validierte Schlüssel insgesamt; `1,299` pro Sprache**).

### Entwicklung des Release-Binärdatei- & `.deb`-Fußabdrucks

| Messgröße | 1-Sprache-Basis (`86c0533`) | Wave-1 11 Sprachen (`1,276` Schlüssel/Spr.) | Finales v0.1.0 (`1,299` Schlüssel/Spr., `1e0aec7`) | Delta ggü. 1-Sprache-Basis |
| :--- | :---: | :---: | :---: | :---: |
| **Gestrippte Binärdatei (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, inkl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Eingebettete FTL-Kataloge liegen in `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **Binär-SHA-256** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Verifiziert (`just build-release`) |
| **Natives `.deb` (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Dynamische Bibliotheken (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Identisch | **Identisch (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Keine neuen Abhängigkeiten |

> **Inkrementelle Kosten nach `DeviceCapabilities`:** Gegenüber dem Wave-1-11-Sprachen-Build (`22,297,312` B Binärdatei / `6,489,756` B `.deb`) fügten die geräteübergreifende `DeviceCapabilities`-Engine, gehärtete Kollektoren, adaptive UI-Zustände, `+253` Fluent-Schlüssel über 11 Sprachen (`14,036 → 14,289`) und die 11-sprachige AppStream-`metainfo.xml` der gestrippten Release-Binärdatei lediglich **`+120,320` B (`+117.50 KiB`, `+0.54%`)** und dem komprimierten `.deb`-Paket lediglich **`+47,540` B (`+46.43 KiB`, `+0.73%`)** hinzu.

### Live-Stichprobe im geschlossenen Leerlauf einer nicht-englischen Sprache (`de_DE.UTF-8`, Kaltstart, 25 s strikt geschlossen)

Live gemessen auf demselben Bonobo WS innerhalb von `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, Standardkonfiguration `PerformancePro` mit Active-D0 RTX 5090, `25 s` strikt geschlossen):

| Messgröße | Live `de_DE.UTF-8` (`PID 1881378`) | 1-Sprache-Active-D0-Basis (Fall B) | Delta |
| :--- | :---: | :---: | :---: |
| **GPU-Status** | Active-D0 RTX 5090 (`0000:02:00.0`, `active`/`on`, 11 Mappings) | Active-D0 RTX 5090 (11 Mappings) | Identisch |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Threads / Offene FDs** | **`9` Threads / `74` FDs** | `9` Threads / `74` FDs | **`0` / `0`** |

> **Bestätigung für Einzelsprachen-Heap:** Das geringe `RssAnon`-Delta von **`+844 kB`** bestätigt, dass `LANGUAGE_LOADER` ausschließlich das eine aktive nicht-englische Fluent-Paket plus den englischen Fallback in den Heap parst — niemals alle 11 eingebetteten Kataloge. Visuelle Live-Audits über `de`, `ru`, `zh-Hans` und `ja` in `cosmic-panel` (unveränderte Panel-PID `3710690`, `0` Popup-Protokollfehler, 12/12 Ansichten nach `cf39170` und `176def4` verifiziert) bestätigten keinerlei Abschneiden oder Umbruchfehler bei 440 px.

---

## 10. Reproduzierbare Audit-Befehle

```bash
# 1. Gestrippte Fat-LTO-Release-Binärdatei bauen und Größe / dynamische Links prüfen
cargo build --release -p cosmic-ext-applet-pulse
ls -lh target/release/cosmic-ext-applet-pulse
size target/release/cosmic-ext-applet-pulse
file target/release/cosmic-ext-applet-pulse
ldd target/release/cosmic-ext-applet-pulse

# 2. Live-PID, Speicheraufschlüsselung, Thread-Liste und offene FDs in cosmic-panel prüfen
PID=$(pidof -s cosmic-ext-applet-pulse)
grep -E 'VmRSS|RssAnon|RssFile|RssShmem|Threads' /proc/$PID/status
grep -E '^(Rss|Pss):' /proc/$PID/smaps_rollup
for t in /proc/$PID/task/*; do echo "$(basename "$t") $(cat "$t/comm") $(cat "$t/wchan")"; done
ls -1 /proc/$PID/fd | wc -l

# 3. Exakte 120-Sekunden-Leerlauf-CPU-% aus /proc/<pid>/stat (utime + stime) berechnen
HZ=$(getconf CLK_TCK)
T0=$(awk '{print $14+$15}' /proc/$PID/stat)
sleep 120
T1=$(awk '{print $14+$15}' /proc/$PID/stat)
awk -v d=$((T1-T0)) -v hz="$HZ" 'BEGIN { printf "120s CPU (1 core): %.4f%% (%d ticks)\n", (d/hz)/120*100, d }'

# 4. Abwesenheit von zbus-6-async-io-/blocking-Abhängigkeiten in Cargo.lock verifizieren
cargo tree -e features -i zbus

# 5. Dauerbetriebs-strace (YAMA ptrace_scope=1-konform ohne sudo: als Eltern-Wrapper tracen)
# Temporären Wrapper unter ~/.local/bin/cosmic-ext-applet-pulse ablegen mit:
#   exec strace -f -ttt -T -o /tmp/pulse-strace.log -- /path/to/target/release/cosmic-ext-applet-pulse "$@"
# 75 s in cosmic-panel laufen lassen, die echte ELF-Binärdatei wiederherstellen und anschließend
# prüfen, dass nach dem anfänglichen 15-s-Startfenster keine execve- und timerfd_settime-Aufrufe erfolgen.
```

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Audit delle prestazioni e del consolidamento del rilascio

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <strong>Italiano</strong> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Questo documento registra l'audit dal vivo in produzione su Pop!_OS COSMIC 26.04 di prestazioni, syscall, leak di memoria/thread e resilienza per **Pulse v0.1.0** (`cosmic-ext-applet-pulse`). Ogni dato riportato di seguito è misurato empiricamente su hardware reale all'interno di `cosmic-panel`; nulla è stimato o estrapolato.

---

## 1. Hardware di test, sistema operativo e ambiente di compilazione

| Componente | Valore verificato |
| :--- | :--- |
| **Sistema** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 core / 24 thread) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, driver `595.104.02`, PM runtime PCI `active` / `control=on`) |
| **Memoria** | 188 GiB di RAM DDR5 + 91 GiB di Swap / ZRAM (`zram0`) |
| **Schermo** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **scala HiDPI 200%**) |
| **Sistema operativo e kernel** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Pannello** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Versioni fissate di GUI / runtime** | `libcosmic 1.0.0` e `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (renderer software `tiny-skia`, zero `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (solo Tokio), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Protezioni di allocatore / runtime** | `mallopt(M_ARENA_MAX, 2)` all'avvio, `malloc_trim(0)` alla chiusura del riquadro, `TOKIO_WORKER_THREADS=1` |

### Audit del binario di release (`cargo build --release -p cosmic-ext-applet-pulse`)

Compilato con il `[profile.release]` del workspace: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` su x86_64).

| Metrica | Base pre-consolidamento (`99d013f`) | Release finale (`86c0533`) | Delta |
| :--- | :--- | :--- | :--- |
| **Dimensione su disco (stripped, con i18n Fluent)** | `21,453,792` B (`20.46 MiB`, 1,268 chiavi) | **`21,491,552` B (`20.50 MiB`, 1,276 chiavi)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Formato del binario (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Identico |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **`.deb` nativo (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Verificato (`dpkg-deb -I/-c`) |
| **Librerie condivise dinamiche (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**zero** `libvulkan`, **zero** `libEGL`/`libGL`, **zero** `libnvidia-ml` collegata direttamente in fase di link) | Zero nuove dipendenze |

> **Nota sull'ingombro del binario:** nonostante l'aggiunta dell'intero motore di gestione dello spazio del pannello (`pulse_config::budget`), dell'interfaccia dello Studio dello spazio della barra superiore (badge `Hidden — no space`, misuratore live dello spazio, schede della larghezza dei profili), dell'invalidazione selettiva quantizzata di `TabChartCaches`, del rilascio istantaneo degli FD per core in modalità `PackageOnly` (`86c0533`) e di 8 nuove chiavi Fluent, le primitive di stile condivise (`widgets/primitives.rs`), il dispatch unificato di `ChartProgram` e `.sort_unstable_by` hanno contenuto la crescita netta della release a **`+36.9 KiB` (`+0.18%`)**. Le misurazioni complete dal vivo a riposo, con `strace`, sui 20 cicli e a riquadro aperto riportate di seguito sono state registrate su `5e87307`, mentre il calo istantaneo post-chiusura degli FD `114 → 83` è stato verificato a campione su 5 cicli dal vivo direttamente su `86c0533`. Per il successivo footprint di rilascio con l'internazionalizzazione in 11 lingue della Wave-1 e dopo `DeviceCapabilities` (binario da `22,417,632` B / `21.38 MiB`, `.deb` da `6,537,296` B / `6.23 MiB`, `14,289` chiavi convalidate / `1,299` per lingua) e per l'audit dal vivo a riposo e riquadro chiuso in `de_DE.UTF-8`, consulta la [Sezione 9](#9-internazionalizzazione-in-11-lingue-e-footprint-di-rilascio-con-devicecapabilities).

---

## 2. Sintesi — Obiettivi di budget vs. risultati misurati dal vivo (`5e87307`)

| Categoria dell'audit | Obiettivo | Risultato misurato dal vivo (`5e87307`) | Stato |
| :--- | :--- | :--- | :---: |
| **Thread a riposo, riquadro chiuso (senza GPU / RTD3)** | `<= 8` thread (`TOKIO_WORKER_THREADS=1`) | **`8` thread** (`8` min / `8` max su 120 s) | SUPERATO |
| **Thread a riposo, riquadro chiuso (NVML con D0 attivo)** | Documentare il delta esatto con D0 attivo | **`9` thread** (`+1` thread del driver NVIDIA `cuda0000b00002d`) | SUPERATO |
| **RSS a riposo, riquadro chiuso (senza GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FD) | SUPERATO |
| **RSS a riposo, riquadro chiuso (NVML con D0 attivo)** | Documentare il delta esatto con D0 attivo | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; delta del driver NVIDIA `+20.09 MiB`; `464 kB` Shmem; `74` FD) | SUPERATO |
| **Prova di GPU esclusa per spazio senza NVML** | Un indicatore GPU abilitato ma escluso carica `0 kB` di NVML | **`0` mappature `.so` NVIDIA/CUDA (`0 kB`)**, **`8` thread**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FD | SUPERATO |
| **CPU a riposo, riquadro chiuso (120 s, senza GPU)** | `< 0.5%` di 1 core | **`0.0833%`** di 1 core (`10` tick in `120.001 s` — **`-23.1%`** rispetto alla base di `0.1083%`) | SUPERATO |
| **CPU a riposo, riquadro chiuso (120 s, NVML con D0 attivo)** | `< 0.5%` di 1 core | **`0.1083%`** di 1 core (`13` tick in `120.001 s` — **`-13.4%`** rispetto alla base di `0.1250%`) | SUPERATO |
| **Politica dei thread di `zbus 6`** | Zero thread `async-io` / `blocking` di `zbus 6` | **Verificato tramite `Cargo.lock` + `strace`**: `zbus 6.6.0` è rigorosamente solo Tokio; l'unica coppia `async-io` + `blocking-1` appartiene all'`a11y` di `libcosmic` a monte (`accesskit_unix@6c20249` → `zbus 5.19.0`) | SUPERATO |
| **Chiamate `execve` di sottoprocessi di telemetria** | `0` sottoprocessi di telemetria in `strace` | **`0`** a regime in `62.67 s` nel Caso A e in `32.64 s` nel Caso B (`0` sottoprocessi di telemetria nell'intero ciclo di vita) | SUPERATO |
| **Cicli di ridisegno `timerfd` ad alta frequenza** | Zero cicli `timerfd` da 10–30 ms | **`0`** chiamate `timerfd_settime` a regime in `62.67 s` nel Caso A e in `32.64 s` nel Caso B | SUPERATO |
| **Prova di assenza di leak su 20 aperture/chiusure del riquadro** | `0` leak di thread/SHM/FD; calo istantaneo degli FD e `malloc_trim(0)` | **20/20 verificati (`5e87307`) + 5/5 verifiche a campione del calo istantaneo degli FD (`86c0533`)**: `9 ↔ 10 ↔ 9` thr, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FD immediatamente a `+0.3 s`** (`0` istantanee transitorie a `107`), `~12.2 MiB` recuperati per chiusura | SUPERATO |
| **CPU a riquadro aperto (440 px @ 200% HiDPI)** | Misurazione onesta dal vivo su tutte le viste | **`2.53%`** Riepilogo (`-11.8%` rispetto a `2.87%`), **`1.00%`** In pausa (`0.25%` UI), **`0.58%–3.00%`** nelle 7 schede (**GPU `-31.6%`**, **Dischi `-46.4%`**, **Energia `-30.1%`**, **Memoria `-13.0%`**), **`0.60%`** Impostazioni | SUPERATO |
| **Test di tortura P0 di overflow e orientamento del pannello** | Zero blocchi, crash o errori dei popup di `cosmic-panel` | **100% SUPERATO**: tutti i 5 profili + 8 moduli con carattere Grande (`1,511/540 px · 6 hidden`) + `Top→Left→Bottom→Right→Top` con le Impostazioni aperte; PID del pannello `3710690` invariato, `0` errori di log dei popup | SUPERATO |
| **Stress: tema / orientamento rapidi / RON corrotto** | Zero crash, zero panic, zero leak di thread/FD | **Tutti SUPERATI**: 25 cambi di tema COSMIC, 8 cambi di orientamento del pannello, recupero da RON corrotto all'avvio a freddo e al ricaricamento a caldo | SUPERATO |

---

## 3. Audit a riposo di 120 secondi a pannello chiuso

Sono state registrate due finestre pulite a riposo di 120 secondi all'interno di `cosmic-panel` in esecuzione, con la cadenza di polling predefinita a riquadro chiuso di `2000 ms` (`closed_poll_ms = 2000`) e zero attività sintetica di mouse/tastiera:

- **Caso A (barra superiore senza GPU):** `PerformancePro` con gli indicatori CPU (sparkline + temperatura del package), Memoria (% + barra) e Rete attivi — indicatore GPU omesso, così che la `PollMask` escluda `GPU_NVML` e `libnvidia-ml.so.1` non venga mai caricata con `dlopen`. Rappresenta i sistemi senza una GPU NVIDIA dedicata attiva o i portatili ibridi con la dGPU sospesa in PCI D3cold.
- **Caso B (GPU NVIDIA con D0 attivo):** configurazione predefinita `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Memoria + Rete) sul Bonobo WS con la GPU RTX 5090 Laptop mantenuta in PCI D0 attivo (`runtime_status = active`).

### Confronto di memoria, thread, FD e CPU su 120 s (`5e87307`)

| Metrica | Caso A: senza GPU (`PID 3885161`) | Caso B: NVML con D0 attivo (`PID 3886162`) | Delta di NVML con D0 attivo | Base pre-consolidamento (Caso A / Caso B) |
| :--- | :---: | :---: | :---: | :---: |
| **Durata dell'audit** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **CPU a riposo su 120 s (1 core)** | **`0.0833%`** (`10` tick: `5u` + `5s`) | **`0.1083%`** (`13` tick: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Cambi di contesto del thread principale / s** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(la base precedente sommava tutti i thread: `10.86` / `11.22 /s`)* |
| **VmRSS (inizio → fine)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (heap privato / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (codice condiviso / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (SHM Wayland di `softbuffer`)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (indicatore GPU più largo) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Thread (min / max / fine)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **File descriptor aperti (min / max / fine)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **`.so` NVIDIA/CUDA mappate (`smaps`)** | `0 kB` (`0` mappature) | `5,628 kB` di RSS su file (`11` mappature: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` di `RssAnon` | Costo esatto del driver | Identico |

### Prova di GPU esclusa per spazio senza NVML (`PID 3884294`)

Per verificare che `pulse_config::TopBarConfig::required_poll_plan_for_fit` escluda `PollMask::GPU_NVML` ogni volta che un indicatore GPU finale **abilitato** viene escluso per mancanza di spazio nel pannello a riquadro chiuso, Pulse è stato avviato da zero con un layout a 5 moduli e carattere `Large` (`CPU | Memory | Network | Storage | GPU`, in cui `CPU` e `Memory` occupano il limite di `540 px` del pannello e l'indicatore `GPU` abilitato viene nascosto per spazio):

| Metrica | Risultato misurato (`PID 3884294`, stabilizzato dopo 6 tick a riquadro chiuso) | Verdetto |
| :--- | :--- | :---: |
| **Mappature NVIDIA / CUDA / NVML in `/proc/<pid>/smaps`** | **`0` mappature (`0 kB` di dimensione virtuale, `0 kB` di RSS)** | **SUPERATO — Zero `dlopen` di NVML** |
| **Thread** | **`8`** (nessun thread worker `cuda0000b00002d` avviato) | **SUPERATO** |
| **VmRSS / PSS / RssShmem / FD aperti** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FD | **SUPERATO** |

> **Perché NVML con D0 attivo aggiunge ~20 MiB di RSS:** anche quando Pulse stesso non alloca alcun buffer GPU, `libnvidia-ml.so.595.104.02` di NVIDIA carica `libcuda.so.595.104.02`, che mappa `5.50 MiB` di codice condiviso più `~16 MiB` di `.bss`/heap privato del driver e avvia un thread di eventi `cuda0000b00002d`. Quando l'indicatore GPU è disabilitato, escluso per spazio nel pannello o quando tutte le GPU NVIDIA sono sospese a runtime in PCI D3cold (`rtd3_sleep_guard = true`), Pulse salta completamente `Nvml::init()`: nessuna libreria NVIDIA viene mappata e il consumo a riposo con riquadro chiuso resta a **`8` thread / `28.4–29.2 MiB` di RSS (`24.1–24.9 MiB` di PSS)**.
>
> **Nota onesta sull'RSS rispetto alla base pre-i18n:** rispetto alla base pre-i18n (`27.38 MiB` Caso A / `47.45 MiB` Caso B), l'RSS a riquadro chiuso dopo un avvio a freddo è aumentato di `~1.8 MiB` (`+0.86 MiB` di `RssAnon` + `+0.95 MiB` di `RssFile`) a causa del bundle di localizzazione Fluent incorporato da 1,276 chiavi e dello stato della gestione dello spazio / della cache selettiva, mentre **la CPU a riposo a riquadro chiuso su 120 s è scesa del `-23.1%` (Caso A) e del `-13.4%` (Caso B)** e la SHM Wayland a riquadro chiuso è diminuita **da `-16` a `-24 kB`**.

---

## 4. Ripartizione completa dei thread da `/proc/<pid>/task/*/comm`

Verificata tramite `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, la traccia di avvio `clone3`/`prctl(PR_SET_NAME)` di `strace -f` e il grafo delle dipendenze di `Cargo.lock`:

| # | `comm` del thread | `wchan` (a riposo) | Caso A (CPU su 120 s) | Caso B (CPU su 120 s) | Provenienza esatta e ruolo |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` tick) | `0.075%` (`9` tick) | Interfaccia principale `winit`/`iced`/`tiny-skia` e ciclo degli eventi Wayland |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Unico worker del runtime Tokio (`TOKIO_WORKER_THREADS=1`); esegue il watcher di `cosmic-config` e `zbus 6.6.0` pigro del livello Cold |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Thread del protocollo Wayland `cosmic_panel_applet` di `calloop` in `libcosmic` / `sctk` (verificato in `strace` mentre riceve gli eventi del registro `cosmic_panel_applet`) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Thread data-device Wayland di `smithay-clipboard 0.8.0` avviato da `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` tick) | `0.042%` (`5` tick) | L'unico thread di sistema dedicato alla telemetria di Pulse (`mpsc::recv_timeout` dorme in modo pulito tra un polling e l'altro; zero thread timer aggiuntivi) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Thread adattatore AT-SPI2 di `accesskit_unix 0.18.0` a monte (`wash2/accesskit#6c20249`) che osserva `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Thread del pool bloccante di `zbus 5.19.0` a monte, avviato esclusivamente dal #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` tick) | `0.000%` (`0` tick) | Thread reattore `async-io` di `zbus 5.19.0` a monte, avviato esclusivamente dal #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(non presente)* | `0.000%` (`0` tick) | **Solo NVIDIA con D0 attivo:** thread interno di eventi del driver `libcuda.so.595.104.02` per il bus PCI `0000:02` |
| 10 | `tokio-rt-worker` *(transitorio, solo a riquadro aperto)* | `ep_poll` | *(non presente)* | *(non presente)* | **Solo a riquadro aperto:** thread gestore Wayland di `activation_token_subscription` di `libcosmic` (eredita il `comm` `tokio-rt-worker` tramite `std::thread::spawn` da Tokio); termina in modo pulito con `token_tx = None` a ogni chiusura del riquadro |

### Verifica di `zbus 6` solo Tokio (`Cargo.lock`)

L'ispezione diretta di `Cargo.lock` conferma che lo stack D-Bus di Pulse ha **zero** dipendenze da `async-io` o `blocking`:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (dipende SOLO da `zbus_macros`, `zbus_utils`; viene eseguito esclusivamente sull'unico worker Tokio di Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (dipende da `async-io` + `blocking`). Questa dipendenza `a11y` di `libcosmic` a monte è l'unica origine dei thread #6–#8.

### Verifica degli `OwnedFd` persistenti del livello Hot (Caso A, `55` FD)

L'ispezione di `/proc/3885161/fd` durante il Caso A conferma **zero** FD persistenti sui bus `hwmon` lenti (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- `OwnedFd` persistenti del livello Hot su `/proc` e `/sys`: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — solo il sensore del package), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` e i nodi `{operstate,carrier}` per NIC.
- FD di runtime: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (tutti disarmati), `3` `pipe`, `5` SHM/memfd.

---

## 5. Audit delle syscall a regime con `strace`

Poiché Pop!_OS viene distribuito con `kernel.yama.ptrace_scope = 1`, `strace -f -ttt -T` è stato avviato come processo padre diretto di `cosmic-ext-applet-pulse` all'interno di `cosmic-panel` (conforme al 100% a YAMA senza `sudo`, preservando l'FD `WAYLAND_SOCKET` ereditato) in esecuzioni dedicate, separate dalle misurazioni della CPU su 120 s senza tracciamento. I primi `15.0 s` di avvio/preparazione sono stati esclusi per isolare la vera attività a regime a pannello chiuso.

### Caso A — Riposo a riquadro chiuso senza GPU (finestra a regime di `62.67 s`: `t = 15.0 s .. 77.67 s`)

- **Syscall totali:** `3,020` chiamate in `62.67 s` = **`48.19 syscall/s`** su tutti gli 8 thread (rispetto a `48.45/s` della base pre-consolidamento)
- **`execve` / `execveat` a regime:** **`0`** (zero sottoprocessi di telemetria nell'intero ciclo di vita; gli unici `execve` all'avvio erano ricerche di font/portale di `winit-wayland`/`sctk-adwaita` a monte: `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` a regime:** **`0`**
- **`ioctl` NVML a regime:** **`0`** (`0` FD `/dev/nvidia*` aperti)

| Syscall | Chiamate (`62.67 s`) | Chiamate / s | Ruolo |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Letture di telemetria tramite `OwnedFd` persistenti del livello Hot |
| `futex` | 724 | 11.55 | Attesa `mpsc::recv_timeout(2s)` di `pulse-poller` + passaggi di mutex |
| `read` | 313 | 4.99 | Risvegli eventfd/pipe (svuotamenti non bloccanti con `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | Armamento del ciclo degli eventi `calloop` / `winit` |
| `epoll_pwait` | 251 | 4.01 | Attese a riposo dell'interfaccia principale + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Notifiche di risveglio eventfd |
| `epoll_wait` | 140 | 2.23 | Attese a riposo del worker Tokio + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Letture dal socket Wayland |
| `brk` | 60 | 0.96 | Piccoli aggiustamenti dell'heap glibc (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Commit esatti dei frame Wayland ogni 2.0 s a pannello chiuso (`31` in `62.67 s`)** |
| `madvise` | 18 | 0.29 | Recupero delle pagine dell'heap |
| `openat` | 10 | 0.16 | **`/sys/class/net/<nic>/speed` del livello Warm una volta ogni `6.0 s`** |
| `close` | 10 | 0.16 | Chiusura corrispondente per il controllo della velocità delle NIC del livello Warm |
| `mprotect` | 2 | 0.03 | Aggiornamenti della protezione delle pagine dell'allocatore |

### Caso B — Riposo a riquadro chiuso con NVML in D0 attivo (finestra a regime di `32.64 s`: `t = 15.0 s .. 47.64 s`)

- **Syscall totali:** `1,849` chiamate in `32.64 s` = **`56.64 syscall/s`** su tutti i 9 thread (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` a regime:** **`0`** | **`timerfd_settime` a regime:** **`0`**
- **Cadenza degli `ioctl` NVML (prova dell'ADR 0003):** **`2` chiamate in `32.64 s` (`0.061 /s`)** — a conferma empirica del fatto che, dopo `3` campioni consecutivi di utilizzo GPU allo `0%`, **il backoff a riposo di 15 secondi dell'ADR 0003** riduce le interrogazioni NVML con D0 attivo da una ogni `2 s` a una ogni `15 s`, così che la gestione runtime PCI del kernel possa entrare in D3cold indisturbata.

---

## 6. Prova di assenza di leak su 20 aperture/chiusure del riquadro

### Metodologia

Eseguita dal vivo su un'istanza di Pulse `5e87307` appena avviata con la configurazione predefinita (`PID 3886162`, RTX 5090 in D0 attivo abilitata) usando `/dev/uinput` (puntatore assoluto virtuale `python3-evdev` con la ACL standard del seat, zero root/`sudo`), che invia autentici clic del puntatore Wayland attraverso `cosmic-comp` → `cosmic-panel`, seguita da una verifica a campione su 5 cicli del calo istantaneo degli FD sulla versione finale `86c0533` (`PID 3917621`):
1. Spostare il cursore in una coordinata neutra e fare clic sull'indicatore CPU di Pulse nel pannello superiore per aprire il riquadro Bento in vetro satinato da `440 px`.
2. Verificare automaticamente lo stato aperto (`RssShmem > 4,000 kB` e `Threads >= 10`), campionare a riquadro aperto (`+1.5 s`) e registrare `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Fare clic sul pulsante Chiudi (`×`) nell'intestazione del riquadro per chiuderlo.
4. Verificare automaticamente lo stato chiuso (`RssShmem < 1,000 kB` e `Threads == 9`), campionare subito dopo la chiusura (`+0.3 s` per `malloc_trim(0)`, lo smontaggio del thread Wayland e il calo degli FD) e a stato stabilizzato dopo la chiusura (`+1.5 s`), registrando `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Ripetere per **20 cicli consecutivi** (`20/20` aperture verificate, `20/20` chiusure verificate), quindi lasciar stabilizzare per `+5.0 s` a riquadro chiuso.

### Tabella della prova di assenza di leak (`PID 3886162`, post-consolidamento `5e87307`)

| Punto di controllo | VmRSS | RssAnon | RssShmem | PSS | Thread | FD aperti (+0.3 s → +1.5 s) | Note |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Base (0 aperture, chiuso)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Stato chiuso a freddo prima del riquadro |
| **Ciclo 1 — Aperto** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` thread del token, `+10.27 MiB` di SHM HiDPI 2×, FD pigri di `zbus 6` + `AllCores` |
| **Ciclo 1 — Chiuso** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` recuperati tramite `malloc_trim(0)` + rilascio della SHM; `+9` FD una tantum pigri di `zbus 6` / livello Warm |
| **Ciclo 5 — Aperto** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Identici `10` thread, `10,976 kB` di SHM, `114` FD |
| **Ciclo 5 — Chiuso** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` delta di thread/SHM/FD rispetto al Ciclo 1 |
| **Ciclo 10 — Aperto** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Identici `10` thread, `10,976 kB` di SHM, `114` FD |
| **Ciclo 10 — Chiuso** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Plateau dell'RSS in decelerazione (`+128 kB` in 5 cicli) |
| **Ciclo 15 — Aperto** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Identici `10` thread, `10,976 kB` di SHM, `114` FD |
| **Ciclo 15 — Chiuso** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Solo `+32 kB` tra i Cicli 10 e 15 |
| **Ciclo 20 — Aperto** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Identici `10` thread, `10,976 kB` di SHM, `114` FD |
| **Ciclo 20 — Chiuso** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` leak di thread, `0 kB` di leak di SHM, `0` leak di FD in tutti i 20 cicli** |
| **Stabilizzato dopo i 20 cicli (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 cicli verificati; `+552 kB` in totale dal Ciclo 1 al 20 (`-88 kB` rispetto ai `+640 kB` della base)** |

### Analisi dei leak
- **Zero leak di thread (`9 → 10 → 9` in 20/20 cicli):** dimostra che il gating di `activation_token_subscription` su `self.nav.popup` in `PulseApplet::subscription`, insieme all'azzeramento `self.token_tx = None` in `finish_popup_close()`, arresta in modo pulito il thread gestore del token di attivazione Wayland di `libcosmic` a ogni chiusura.
- **Zero leak di SHM Wayland (`464 → 10,976 → 464 kB` in 20/20 cicli):** l'intera allocazione del buffer del popup `softbuffer` da `10.27 MiB` viene rilasciata a ogni `destroy_popup`.
- **Riconciliazione istantanea degli FD dopo la chiusura (`114 → 83` immediatamente a `+0.3 s`, verificata su `86c0533`):** su `5e87307`, gli FD delle superfici Wayland calavano immediatamente (`114 → 107` a `+0.3 s`), mentre `CpuCollector` chiudeva i suoi 24 FD `coretemp` per core alla scansione successiva (`107 → 83` entro `+1.5 s`). Dopo `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` che chiama `close_core_fds()` immediatamente senza attendere il polling successivo), una verifica a campione dal vivo su 5 cicli sul `PID 3917621` ha confermato **`114 → 83` FD immediatamente a `+0.3 s` in `5/5` cicli** (`0` istantanee transitorie a `107`, `9 ↔ 10 ↔ 9` thread, `464 ↔ 10,976 ↔ 464 kB` di SHM, PID di `cosmic-panel` `3710690` invariato, `0` errori di log dei popup). Anche il passaggio alle schede non termiche (GPU, Dischi, Memoria, Rete, Energia, Impostazioni) fa calare istantaneamente gli FD da `114 → 90`.
- **Plateau asintotico dell'RSS tramite `malloc_trim(0)`:** l'RSS a riquadro chiuso cala immediatamente di **`~12.2 MiB`** a ogni chiusura. Il delta residuo di `+552 kB` tra il Ciclo 1 chiuso (`52,300 kB`) e il Ciclo 20 chiuso (`52,852 kB`) decelera in modo pulito (`+300 kB` nei Cicli 1–5 → `+128 kB` nei Cicli 5–10 → `+32 kB` nei Cicli 10–15 → `+92 kB` nei Cicli 15–20) man mano che i buffer circolari dello storico e le cache dei glifi di `cosmic-text` si stabilizzano.

---

## 7. Stress test di resilienza

### 7.1 Cambi rapidi del tema COSMIC
Sono state commutate dal vivo le configurazioni del tema del desktop (`com.system76.CosmicTheme.{Mode,Dark,Light}`) tra **Chiaro**, **Scuro**, **Alto contrasto (`is_high_contrast = true`)**, **Vetro satinato Off/On (`frosted_applets = false/true`, `frosted = Low/High`)** e **Accento personalizzato (`#FF9F1CFF` Ambra / `#2EC4B6FF` Smeraldo)** sul pannello live `PID 3509237` (25 transizioni rapide in totale su 2 esecuzioni di verifica, a `0.7–0.8 s` di distanza):
- **Numero di crash / riavvii:** `0` (`same_pid = true` in tutte le 25 transizioni)
- **Stabilità di thread / FD / SHM:** stabilissimi `9` thread, `74` FD e `488 kB` di SHM durante ogni cambio
- **Inviluppo dell'RSS:** da `48,916 kB` di base a `49,016 kB` dopo il ripristino (`+100 kB` in totale su 25 ricaricamenti completi del tema)

### 7.2 Cambi di orientamento del pannello orizzontale ↔ verticale
È stato fatto ruotare dal vivo `com.system76.CosmicPanel.Panel/v1/anchor` lungo `Top → Left → Bottom → Right → Top` per 2 giri completi (`8` transizioni, `1.5 s` di permanenza ciascuna) sul `PID 3509237`:
- **Numero di crash / blocchi del layout:** `0` (`same_pid = true` in tutte le 8 transizioni)
- **Stabilità delle risorse:** identici `48,972 kB` di VmRSS, `21,944 kB` di RssAnon, `488 kB` di RssShmem, `9` thread e `74` FD in ogni orientamento orizzontale e verticale.

### 7.3 Recupero da configurazioni RON corrotte e parziali
1. **Test di corruzione all'avvio a freddo:** dopo aver arrestato Pulse, sono stati scritti file RON danneggiati in `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`:
   - `top_bar`: troncato a metà struttura (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: sintassi malformata (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: tipo non corrispondente (`"not_a_u64_interval"`)
   - `units`: chiave parziale **valida** (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Risultato:** Pulse si è avviato a freddo in modo pulito (`PID 3540951`), ha ripiegato sui valori predefiniti di `PerformancePro` per le chiavi corrotte **preservando le `units` valide** (verificato visivamente con il rendering di `°F` e `Kbps` sul pannello live) e ha funzionato correttamente durante un controllo di 10 s (`0.10%` di CPU, `48,752 kB` di RSS, `9` thread, `74` FD, zero panic in `journalctl`).
2. **Test di corruzione con ricaricamento a caldo dal vivo:** mentre il `PID 3540951` era in esecuzione, sono stati scritti direttamente in `v1/` un `alerts` non valido (`CORRUPT_HOT_WRITE(((`) e un `open_poll_ms` in overflow (`42949672959999999999999999`).
   - **Risultato:** zero crash (`same_pid = true`), costanti `9` thread e `74` FD, `48,884 kB` di RSS, zero panic in `journalctl`.

### 7.4 Test di tortura P0 su overflow del pannello e blocchi da orientamento (`5e87307`)
Con `X-OverflowMinSize=1` installato e il PID `3710690` di `cosmic-panel` in esecuzione, è stato aperto il riquadro **Impostazioni → Barra** di Pulse e mantenuto aperto ininterrottamente durante:
1. Tutti i **5 profili applicabili in un clic** (*Minimalista*, *Prestazioni Pro*, *Monitor termico*, *Barra energia*, *Solo micro-anelli*) cliccati dal vivo in sequenza.
2. Un **layout di stress a 8 moduli con carattere `Large`** (`1,511 / 540 px · 6 hidden for space`), confermando visivamente l'esclusione attiva nella barra superiore (`2/8` indicatori che rientrano, resi in modo pulito entro il limite di `540 px`) e i badge ambra live `Hidden — no space` dei moduli nelle Impostazioni.
3. Un **ciclo completo e live di 4 orientamenti del pannello** (`Top → Left → Bottom → Right → Top`) mentre le Impostazioni restavano aperte.
4. Controllo della reattività dopo la tortura: l'orologio del pannello ha continuato ad avanzare regolarmente (`03:48:59 → 03:49:01`) e il clic su Pulse ha aperto e chiuso il riquadro in modo pulito (`4,304 ↔ 14,816 kB` di SHM).
- **Risultato: 100% SUPERATO.** Il PID `3710690` di `cosmic-panel` non è mai cambiato, `journalctl --user` ha registrato **`0`** messaggi `No parent surface found for popup` e **`0`** messaggi `surface missing from known popups`, e non si sono verificati blocchi né crash dell'applet.

---

## 8. CPU a riquadro aperto e analisi dell'`Autosize` di `libcosmic` (`5e87307`)

Misurata dal vivo sul `PID 3886162` (larghezza logica di `440 px` = `880 px` fisici con scala HiDPI al 200%, vetro satinato abilitato, RTX 5090 in D0 attivo, `open_poll_ms = 1000`), mantenendo il cursore fermo in posizione neutra a `(40, 1200)` per eliminare il rumore da hover e confrontandola direttamente con la base pre-consolidamento `99d013f`:

| Vista del riquadro | Finestra | CPU post-consolidamento (`5e87307`) | Base pre-consolidamento | Delta | UI principale / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Thr / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Riepilogo (live 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Riepilogo (in pausa 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **Scheda CPU (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **Scheda GPU (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Scheda Sensori / Ventole (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Scheda Dischi (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Scheda Memoria (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Scheda Rete (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Scheda Energia (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Studio delle Impostazioni** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Riquadro chiuso dopo le schede (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Analisi onesta della CPU a riquadro aperto e dell'`Autosize` di `libcosmic`
1. **Notevoli guadagni della cache selettiva nelle schede di dettaglio e nel Riepilogo:** sostituire il cieco `clear_all()` a ogni tick da 1 Hz con l'invalidazione quantizzata di `TabChartCaches` per la scheda attiva, limitare `OverviewChartCaches` a `TabId::Overview`, raggruppare i riempimenti della griglia per core e comprimere i tratti piatti delle sparkline ha ridotto la CPU dal vivo del **`-46.4%` su Dischi (`1.25% → 0.67%`)**, del **`-31.6%` su GPU (`1.58% → 1.08%`)**, del **`-30.1%` su Energia (`0.83% → 0.58%`)**, del **`-13.0%` su Memoria (`1.92% → 1.67%`)**, del **`-11.8%` sul Riepilogo (`2.87% → 2.53%`, `-22.5%` sul thread dell'interfaccia)** e del **`-6.8%` su Sensori (`2.50% → 2.33%`)**, mantenendo lo **Studio delle Impostazioni perfettamente stabile allo `0.60%`** nonostante l'aggiunta del visualizzatore live della gestione dello spazio.
2. **Nessun ciclo di ridisegno incontrollato di `Autosize` a riposo:** in `libcosmic@3479b2fd`, `popup_container()` avvolge il riquadro in `Autosize` (`src/widget/autosize.rs`), e `iced/winit/src/lib.rs:1423–1467` inietta `Event::Wayland(RequestResize)` a ogni passaggio di aggiornamento di una finestra attiva, confrontando `requested_size.cast::<u32>()` con le dimensioni fisiche della superficie. Mettere in pausa la telemetria live del Riepilogo fa scendere il thread principale dell'interfaccia dal `2.07%` allo **`0.25%`** (3 tick in `12.0 s`), confermando che il layout fisso di Pulse da `440 px` (`POPUP_TARGET_WIDTH`) non innesca mai un ciclo di retroazione di configurazione/ridimensionamento.
3. **Da dove proviene il restante `~2.1%` di costo dell'interfaccia nel Riepilogo live:** poiché Pulse disabilita deliberatamente `wgpu` per evitare `~150–300 MiB` di RSS del contesto GPU Vulkan/Mesa all'interno di un'applet di pannello, ogni aggiornamento di telemetria a `1 Hz` rasterizza su CPU tramite `iced_tiny_skia` la dashboard Bento traslucida in vetro satinato da `440×~750` logici (`880×~1500` fisici @ 200% HiDPI), esegue un passaggio di layout di `Autosize` e copia il risultato tramite la SHM di `softbuffer`. Poiché `libcosmic` mantiene attivo il riquadro solo mentre l'utente lo sta effettivamente consultando, l'impatto complessivo sul desktop torna a **`0.083%–0.108%`** nell'istante in cui il riquadro si chiude.
4. **Il gating delle risorse in base alla scheda attiva funziona dall'inizio alla fine:** passando da Riepilogo/CPU/Sensori (`114` FD) a GPU, Dischi, Memoria, Rete, Energia o Impostazioni vengono rilasciati immediatamente tutti i 24 FD `coretemp` `AllCores` (`114 → 90` FD), e `pulse-poller` scende allo `0.08%` nelle schede che non scansionano `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Internazionalizzazione in 11 lingue e footprint di rilascio con `DeviceCapabilities`

Dopo la base a 1 lingua (`86c0533`), Pulse ha raggiunto due traguardi finali della v0.1.0 con **zero modifiche alle dipendenze di `Cargo.lock`** (`cargo-sources.json` di Flatpak invariato):

1. **Localizzazione in 11 lingue della Wave-1 (`cf39170` / `176def4`):** aggiunti 10 cataloghi Fluent LTR completi (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; traguardo storico di `14,036` chiavi incorporate in totale / `1,276` per lingua), metadati `.desktop` localizzati e perfezionamenti dall'audit visivo dal vivo a 440 px.
2. **Consolidamento multi-dispositivo con `DeviceCapabilities` e metainfo AppStream in 11 lingue (`5505ec6`..`1e0aec7`):** aggiunti la modellazione `DeviceCapabilities` senza syscall, la gestione dello spazio della barra superiore sensibile alla visibilità (`fit_top_bar_to_budget_with_visibility`), il consolidamento dei collettori per Zswap/doppia batteria/DRM/ARM64, la ridenominazione della scheda `Sensors`, gli stati adattivi `Power Saver` e `Software Display`, il `metainfo.xml` in 11 lingue e `+23` chiavi Fluent nette per lingua (**`14,289` chiavi convalidate in totale; `1,299` per lingua**).

### Evoluzione del footprint del binario di release e del `.deb`

| Metrica | Base a 1 lingua (`86c0533`) | Wave-1 in 11 lingue (`1,276` chiavi/lingua) | v0.1.0 finale (`1,299` chiavi/lingua, `1e0aec7`) | Delta rispetto alla base a 1 lingua |
| :--- | :---: | :---: | :---: | :---: |
| **Binario stripped (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | I cataloghi FTL incorporati risiedono in `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **SHA-256 del binario** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Verificato (`just build-release`) |
| **`.deb` nativo (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Librerie condivise dinamiche (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Identiche | **Identiche (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Zero nuove dipendenze |

> **Costo incrementale dopo `DeviceCapabilities`:** rispetto alla build Wave-1 in 11 lingue (binario da `22,297,312` B / `.deb` da `6,489,756` B), il motore multi-dispositivo `DeviceCapabilities`, i collettori consolidati, gli stati adattivi dell'interfaccia, le `+253` chiavi Fluent nelle 11 lingue (`14,036 → 14,289`) e il `metainfo.xml` AppStream in 11 lingue hanno aggiunto appena **`+120,320` B (`+117.50 KiB`, `+0.54%`)** al binario di release stripped e **`+47,540` B (`+46.43 KiB`, `+0.73%`)** al pacchetto `.deb` compresso.

### Verifica a campione dal vivo a riposo e riquadro chiuso in una lingua non inglese (`de_DE.UTF-8`, avvio a freddo, 25 s rigorosamente a riquadro chiuso)

Misurata dal vivo sullo stesso Bonobo WS all'interno di `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, configurazione predefinita `PerformancePro` con RTX 5090 in D0 attivo, `25 s` rigorosamente a riquadro chiuso):

| Metrica | `de_DE.UTF-8` dal vivo (`PID 1881378`) | Base a 1 lingua con D0 attivo (Caso B) | Delta |
| :--- | :---: | :---: | :---: |
| **Stato della GPU** | RTX 5090 in D0 attivo (`0000:02:00.0`, `active`/`on`, 11 mappature) | RTX 5090 in D0 attivo (11 mappature) | Identico |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Thread / FD aperti** | **`9` thread / `74` FD** | `9` thread / `74` FD | **`0` / `0`** |

> **Conferma dell'heap a lingua singola:** il modesto delta di **`+844 kB`** di `RssAnon` conferma che `LANGUAGE_LOADER` carica nell'heap solo il singolo bundle Fluent non inglese attivo più il ripiego inglese, mai tutti gli 11 cataloghi incorporati. Gli audit visivi dal vivo di `de`, `ru`, `zh-Hans` e `ja` all'interno di `cosmic-panel` (PID del pannello `3710690` invariato, `0` errori di log dei popup, 12/12 viste verificate dopo `cf39170` e `176def4`) hanno confermato zero tagli o a capo indesiderati a 440 px.

---

## 10. Comandi di audit riproducibili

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

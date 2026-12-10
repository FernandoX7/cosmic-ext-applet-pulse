<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Icona di Pulse" />

# Pulse

**Monitor di telemetria hardware e sensori per il desktop COSMIC™**

*Indicatori della barra superiore senza oscillazioni · Dashboard Bento in vetro satinato da 440 px · 7 schede diagnostiche · NVML sicuro per RTD3 · Rigorosamente in sola lettura*

[![Versione](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Licenza: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Piattaforma: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 lingue · 14,289 chiavi](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#lingue-supportate)
[![Zero wgpu · Rigorosamente in sola lettura](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#garanzia-di-sola-lettura-rigorosa-e-privilegi-minimi)
[![Inattivo 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | **Italiano** | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Galleria](#galleria-visiva) · [Perché Pulse?](#perché-pulse) · [Architettura](#architettura) · [Prestazioni](#budget-prestazionale-verificato-dal-vivo) · [Installazione](#installazione-e-avvio-rapido) · [Contribuire](#contribuire-e-sviluppo)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) è un'applet di pannello per il monitoraggio della telemetria hardware e dei sensori, realizzata in clean room, rigorosamente in sola lettura e sviluppata nativamente in Rust per **Pop!_OS COSMIC™ 26.04+** con `libcosmic` e `cosmic-config`.

Unisce una **barra superiore componibile senza oscillazioni**, un **Riepilogo Bento in vetro satinato da 440 px**, **7 schede diagnostiche approfondite**, uno **Studio integrato per Impostazioni e colori** e un **motore di telemetria Linux a 3 livelli consapevole dei bus**, progettato da zero per restare silenziosissimo a riquadro chiuso (`0.083%` di CPU a riposo, `29.16 MiB` di RSS, `8` thread) senza mai inizializzare `wgpu`, avviare sottoprocessi di telemetria o risvegliare una GPU dedicata sospesa in D3cold.

---

## Galleria visiva

<table>
  <tr>
    <th width="50%">Tema scuro — Riepilogo Bento in vetro satinato</th>
    <th width="50%">Tema chiaro — Adattamento nativo a COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Riepilogo Bento in vetro satinato di Pulse nel tema scuro di COSMIC" />
      <br />
      <sub>Indicatori live della barra superiore senza oscillazioni, griglia CPU per core a 24 core, scheda multi-GPU, doppio indicatore RPM delle ventole, temperature DDR5/NVMe, anello RAM segmentato con rapporto ZRAM e riepilogo dei dischi con SMART.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Riepilogo Bento in vetro satinato di Pulse nel tema chiaro di COSMIC" />
      <br />
      <sub>Segue in tempo reale i temi COSMIC Chiaro, Scuro e Alto contrasto, il colore d'accento e le impostazioni di sfocatura del compositor per il vetro satinato tramite superfici native <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Diagnostica multi-GPU e protezione RTD3 D3cold</th>
    <th>Approfondimento su sensori e ventole</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Scheda diagnostica multi-GPU di Pulse" />
      <br />
      <sub>Selettore istantaneo NVIDIA NVML + Intel/AMD DRM con dettaglio VRAM, consumo e limite di potenza, frequenze, PCIe TX/RX disaccoppiati e protezione della sospensione PCI D3cold senza risvegli.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Scheda diagnostica Sensori e ventole di Pulse" />
      <br />
      <sub>Indicatori semicircolari degli RPM delle ventole con fissaggio nella barra superiore in un clic e albero Linux <code>hwmon</code> completo e raggruppato che copre ventole, core CPU, DIMM DDR5, unità NVMe e Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Studio dello spazio della barra superiore</th>
    <th>Studio colori RGBA / HSVA a 3 livelli e WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Studio dello spazio della barra superiore di Pulse" />
      <br />
      <sub>Anteprima live non interattiva della barra superiore, misuratore in tempo reale dello spazio in pixel (<code>483 / 540 px · Fits</code>), 5 profili rapidi sensibili all'orientamento e compositore di moduli per priorità con esclusione automatica in caso di overflow.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Studio colori RGBA a 3 livelli e WCAG 2.1 di Pulse" />
      <br />
      <sub>Cursori HSVA/RGBA nativi del riquadro, editor esadecimale <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, badge di contrasto WCAG 2.1 live (<code>AAA 7.1:1</code>), campioni selezionati e pacchetti tema RON/JSON condivisibili.</sub>
    </td>
  </tr>
</table>

---

## Perché Pulse?

### Barra superiore componibile senza oscillazioni e gestione dello spazio
- **Pannelli orizzontali e verticali nativi:** dimensiona dinamicamente icone e spaziature tramite `suggested_size(bool)` e `suggested_padding(bool)` su pannelli e dock COSMIC in alto, in basso, a sinistra e a destra.
- **Slot deterministici a larghezza fissa:** `estimate_slot_width_px` riserva slot orizzontali stabili così che le metriche live non facciano mai sobbalzare le applet vicine, mentre il dirty-gating di `PanelRenderKey` salta i ridisegni Wayland ogni volta che testo e sparkline visualizzati non cambiano.
- **Protezione dall'overflow con restringimento:** dichiara `X-OverflowMinSize=1` e calcola un `TopBarFitPlan` ordinato per priorità (`fit_top_bar_to_budget_with_visibility`), escludendo con eleganza gli indicatori finali quando lo spazio del pannello si riduce e disattivandone i collettori, così che un indicatore GPU escluso per spazio mappi **`0 kB`** di NVML.

### Riepilogo Bento in vetro satinato da 440 px e adattamento multi-dispositivo
- **Autentico vetro satinato COSMIC:** si apre esclusivamente tramite `Action::Surface(app_popup / destroy_popup)` per un'autentica sfocatura del compositor Wayland e il ritaglio degli angoli `radius_m`, con una larghezza costante di `440 px` affinché la griglia Bento a 2 colonne e lo Studio colori non vengano mai tagliati.
- **Si adatta all'hardware reale (`DeviceCapabilities`):** ricava automaticamente le capacità hardware dalle istantanee live senza alcuna syscall aggiuntiva, adattandosi in modo pulito a workstation multi-GPU, portatili ibridi, desktop senza ventole, schede ARM64 e macchine virtuali (gestendo con eleganza `Zswap`, i profili `Power Saver`, `Software Display`, il raggruppamento delle barre per CPU con `>64` core, gli indicatori RPM compatti a 5 cifre e gli indicatori di hardware assente che occupano `0 px`).

### Multi-GPU sicuro per RTD3 e telemetria senza sottoprocessi
- **Non risveglia mai le dGPU sospese:** controlla `/sys/bus/pci/devices/<bdf>/power/runtime_status` *prima* di `Nvml::init()` e prima di ogni interrogazione, applica alle GPU inattive (utilizzo allo `0%`) il backoff di 15 secondi dell'ADR 0003 dopo 3 campioni inattivi, filtra i picchi di consumo dopo il risveglio e usa uno smontaggio sicuro in D3cold (`mem::forget`), così Pulse non risveglia mai una GPU NVIDIA sospesa durante il polling o all'uscita.
- **Zero sottoprocessi di telemetria:** legge `/proc`, `/sys`, `libnvidia-ml.so.1` protetto da RTD3 e D-Bus tramite `zbus 6` solo Tokio direttamente in Rust memory-safe: zero `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` o fork di shell.

### Avvisi senza permessi, consapevolezza della sandbox e 11 lingue
- **Notifiche di soglia con priorità al portale:** valuta regole integrate per CPU (utilizzo e temperatura), GPU (utilizzo e temperatura), RAM, Swap, capacità dei dischi e batteria scarica, oltre a soglie personalizzate per i sensori `hwmon` (temperature/ventole), con bande morte di isteresi e intervalli di attesa, inviando tramite `org.freedesktop.portal.Notification` senza permessi (con ripiego nativo su `org.freedesktop.Notifications`).
- **Integrazione Flatpak ponderata:** memorizza lo stato della sandbox una sola volta tramite `OnceLock`, mostra avvisi puliti in vetro satinato nelle viste limitate dalla sandbox (PID / mount dell'host) e avvia `cosmic-monitor` (o un `system_monitor_command` personalizzato, tramite `flatpak-spawn --host` in Flatpak) con token di attivazione XDG di Wayland e raccolta dei processi senza zombie tramite `pidfd_open` + `AsyncFd`.

> [!TIP]
> Fai clic su una qualsiasi scheda riassuntiva della griglia Bento del **Riepilogo** per passare direttamente alla relativa scheda diagnostica approfondita, oppure configura il comportamento al clic e la visibilità di ogni indicatore direttamente in **Impostazioni → Barra**.

<details>
<summary><strong>Esplora tutte le 7 schede diagnostiche approfondite</strong></summary>

1. **CPU:** sparkline ad area commutabile `60s` / `5m`, ripartizione dell'utilizzo utente/sistema/iowait, matrice di barre per core (che raggruppa in modo pulito le workstation con `>64` core in 64 barre) con ripieghi termici per `coretemp` sparsi/ibridi e per ARM64/piattaforma, governor/EPP/frequenze `cpufreq`, carico medio e i 5 processi CPU principali.
2. **GPU:** selettore multi-GPU (NVIDIA NVML + Intel/AMD DRM), badge RTD3 `Sleeping (D3)`, rilevamento di `Software Display` (`simpledrm`, `virtio_gpu`, `vmwgfx`), frequenze, consumo e limite di potenza, VRAM/GTT, temperature hotspot/memoria, throughput `PCIe` TX/RX disaccoppiato e utilizzo opzionale dei motori DRM tramite `/proc/<pid>/fdinfo` per lo stesso UID.
3. **Sensori:** striscia rapida delle ventole principali con indicatori RPM semicircolari (inclusa la telemetria degli RPM target e dei guasti), letture del ciclo PWM, pulsanti **Fissa in barra** in un clic e un albero completo e raggruppato dei chip Linux `hwmon` (`coretemp`, `acpi_fan`, DIMM DDR5 `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` della GPU).
4. **Dischi:** sparkline Lettura/Scrittura a doppia serie per dispositivo, correlazione dei dischi sottostanti `dm_name` per LUKS/LVM/RAID, diagnostica dello stato SMART NVMe/ATA tramite `UDisks2` (`TtlCache` da `60 s` con aggiornamento manuale in un clic) e barre di capacità dei filesystem locali (escludendo il rumore dei mount remoti/bind di Flatpak).
5. **Memoria:** anello RAM segmentato Usata/Cache/Libera, storico `60s` / `5m`, rapporto di compressione e risparmio `ZRAM`, telemetria Linux `Zswap`/`Zswapped`, dispositivi di swap su disco e i 5 processi RAM principali.
6. **Rete:** riepilogo aggregato RX/TX delle interfacce fisiche, filtri Virtuali/Container e VPN/Tailscale, sparkline a doppia serie per NIC, totali di byte per sessione e dall'avvio, contatori di errori/scarti e metadati Wi-Fi condizionali di `NetworkManager` (SSID, segnale e bitrate negoziato).
7. **Energia:** stato dell'alimentazione di rete, potenza di carica/scarica in watt con una o due batterie, tempo rimanente, salute della batteria e numero di cicli (con precisione in Wh basata sul valore nominale `voltage_min_design`), soglie di carica in sola lettura, lettura del consumo GPU e profilo live `system76-power` / `UPower.PowerProfiles` (`Performance`, `Balanced`, `Power Saver`) e modalità grafica commutabile.

</details>

<details>
<summary><strong>Esplora i 5 profili di layout della barra superiore applicabili in un clic</strong></summary>

Ogni profilo è calibrato per rientrare comodamente nel limite predefinito di `<= 500 px` per ala del pannello COSMIC:

| Profilo | Larghezza predefinita | Moduli inclusi | Ideale per |
| :--- | :---: | :--- | :--- |
| **Minimalista** | `123 px` | CPU % · Memoria % *(Senza bordi)* | Pannelli ultracompatti e dock stretti |
| **Prestazioni Pro** *(Predefinito)* | `483 px` | Sparkline CPU + % + °C package · GPU % + °C · Barra memoria + % · Rete ↓/↑ | Workstation, gaming e uso quotidiano |
| **Monitor termico** | `427 px` | CPU % + °C package · GPU °C + W · RPM ventola max · Dischi L/S *(Individuale)* | Raffreddamento, temperature e I/O dei dischi |
| **Barra energia** | `498 px` | CPU % + °C · GPU %/D3 · Memoria % · Dischi L/S · Rete ↓/↑ · Batteria % + W *(Compatto)* | Portatili e workstation con telemetria completa |
| **Solo micro-anelli** | `146 px` | Anelli radiali per CPU · GPU · Memoria · Batteria *(la batteria si nasconde automaticamente sui desktop)* | Barre superiori ad alta densità in stile icona |

</details>

<details>
<summary><strong>Esplora lo Studio colori a 3 livelli e tutte le 13 palette selezionate</strong></summary>

Apri **Impostazioni → Colori** per personalizzare ogni livello visivo direttamente all'interno del riquadro da 440 px:

- **Livello 1 — 13 palette selezionate:** *Nativo di sistema (accento dinamico)*, *Verde acqua e ambra*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Mappa termica*, *Monocromatico* e *Neon cyberpunk*.
- **Livello 2 — Personalizzazioni per modulo e per elemento:** regola in modo indipendente 9 elementi di colore e di opacità del riempimento (globalmente o per modulo) in tutti gli 8 domini `ModuleId` (**CPU**, **GPU**, **Memoria**, **Termico**, **Ventola**, **Dischi**, **Rete**, **Batteria**).
- **Livello 3 — Studio RGBA / HSVA / esadecimale e protezione WCAG 2.1:** regola i cursori di Tonalità/Saturazione/Luminosità/Alfa, incolla codici esadecimali `#RRGGBB` / `#RRGGBBAA`, passa da colori Fissi a rampe di soglia Normale→Avviso→Critico, attiva la protezione automatica del contrasto **WCAG 2.1 AA / AAA** ed esporta/importa pacchetti tema **RON** o **JSON** convalidati (limitati a `64 KiB`).

</details>

---

## Architettura

Pulse impone confini rigorosi tra i crate in fase di compilazione, così che i collettori hardware e i modelli di configurazione restino completamente headless, testabili e isolati dai toolkit grafici:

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
> **Perché zero `wgpu`?** Abilitare `wgpu` con Vulkan/Mesa in un'applet di pannello Wayland di lunga durata aggiunge in genere `~150–300 MiB` di RSS residente per driver/contesto e risveglia le GPU dedicate. Pulse esegue un rendering nitido con la rasterizzazione software di `iced_tiny_skia`, mantenendo la memoria a pannello chiuso sotto i `30 MiB` di RSS (`24.9 MiB` di PSS) e rilasciando immediatamente, a ogni chiusura, l'intero buffer SHM HiDPI del popup da `10.27 MiB`.

---

## Budget prestazionale verificato dal vivo

Tutte le misurazioni seguenti sono state registrate dal vivo in Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` su un **System76 Bonobo WS** (Intel Core Ultra 9 275HX a 24 core, GPU NVIDIA GeForce RTX 5090 Laptop con driver `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). La metodologia completa, l'elenco dei thread da `/proc/<pid>/task/*/comm`, le tabelle delle syscall di `strace -c`, la prova di assenza di leak su 20 cicli e i comandi di verifica riproducibili sono documentati in [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

| Metrica | Obiettivo | Risultato misurato dal vivo | Note |
| :--- | :--- | :--- | :--- |
| **Dimensione del binario di release** | Compatto, zero librerie GPU | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, stripped (incl. 11 lingue Fluent / `14,289` chiavi e `DeviceCapabilities`, `+4.31%` rispetto alla base a 1 lingua; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` collega solo `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Thread a riposo, riquadro chiuso (senza GPU / RTD3)** | `<= 8` thread | **`8` thread** (`8` min / `8` max) | `TOKIO_WORKER_THREADS=1`, un solo thread di sistema `pulse-poller`; `0` librerie NVIDIA/CUDA mappate |
| **Thread a riposo, riquadro chiuso (NVML con D0 attivo)** | Documentare il delta esatto | **`9` thread** | `+1` thread del driver NVIDIA `cuda0000b00002d` quando la dGPU è mantenuta in PCI D0 attivo |
| **GPU esclusa per spazio senza NVML** | La GPU esclusa salta NVML | **`0 kB` NVML / `8` thread** | L'indicatore GPU finale abilitato, escluso per mancanza di spazio nel pannello, mappa `0` file `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS a riposo, riquadro chiuso (senza GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD; glibc `M_ARENA_MAX=2` |
| **RSS a riposo, riquadro chiuso (NVML con D0 attivo)** | Documentare il delta esatto | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | Delta del driver NVIDIA `+20.09 MiB` (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **CPU a riposo, riquadro chiuso (120 s)** | `< 0.5%` di 1 core | **`0.083%`** senza GPU / **`0.108%`** con D0 attivo | **`-23.1%`** / **`-13.4%`** rispetto alla base pre-consolidamento con cadenza di polling a riquadro chiuso di `2 s` |
| **Igiene `strace` a regime** | `0` `execve`, `0` cicli `timerfd` | **`0` `execve` di telemetria**, **`0` `timerfd_settime`** | `48.19` syscall/s senza GPU (`888` `pread64` contro `10` `openat` in `62.7 s`); solo **`2` `ioctl` NVML in `32.6 s`** (backoff di 15 s dell'ADR 0003) |
| **Prova di assenza di leak su 20 aperture/chiusure del riquadro** | `0` leak | **`0` leak di thread, SHM e FD** (20/20) | `9 ↔ 10 ↔ 9` thread, `464 ↔ 10,976 ↔ 464 kB` SHM, calo istantaneo `114 → 83` FD a `+0.3 s` (`5/5` verificati su `86c0533`); `~12.2 MiB` recuperati a ogni chiusura |
| **CPU a riquadro aperto (440 px @ 200% HiDPI)** | Misurazione onesta dal vivo | **`2.53%`** Riepilogo (`1 Hz`, **`-11.8%`**) | In pausa (`0 Hz`): `1.00%` (`0.25%` UI); 7 schede: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Dischi `-46.4%`**, **Energia `-30.1%`**); Impostazioni: **`0.60%`** |
| **Stress test P0 di overflow e resilienza** | Zero blocchi / crash / panic | **Tutti SUPERATI** | Tutti i 5 profili + 8 moduli con carattere Grande (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` con Impostazioni aperte (`0` errori di pannello/popup), più 25 cambi di tema e recupero da RON corrotto |

> [!NOTE]
> **Trasparenza sui thread:** lo stack D-Bus di Pulse (`zbus 6.6.0`) è rigorosamente solo Tokio, senza alcuna dipendenza da `async-io`/`blocking`; l'unica coppia di thread `async-io` + `blocking-1` appartiene esclusivamente all'`a11y` di `libcosmic` a monte (`accesskit_unix@6c20249` → `zbus 5.19.0`). Consulta [`docs/PERFORMANCE.md`](./PERFORMANCE.md) per l'elenco completo dei thread.

### Confronto onesto con l'ecosistema

Ciascuno dei monitor seguenti è pensato per un desktop o una filosofia di design diversi. Ecco un confronto architetturale onesto per capire dove si colloca Pulse:

| Funzionalità | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Applet COSMIC leggere** *(es. `minimon`, basate su `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Desktop di destinazione** | Pop!_OS COSMIC™ 26.04+ nativo (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Pannello COSMIC™ (`libcosmic`) |
| **Renderer / inizializzazione GPU** | Rendering software `tiny-skia` (nessuna funzionalità `wgpu` abilitata) | Compositor di GNOME Shell (Clutter/Cogl) | In genere `libcosmic` predefinito (inizializzazione `wgpu` / Vulkan) o testo minimale |
| **Ottimizzazione di thread e heap a runtime** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Eseguito nel processo JS di `gnome-shell` | In genere runtime Tokio predefinito scalato sui core |
| **Raccolta della telemetria** | Rust a 3 livelli consapevole dei bus (`Hot` `OwnedFd`+`pread64` / `Warm` su richiesta / `ColdPush` D-Bus) | GJS + `libgtop` + sondaggi periodici via CLI/sysfs | In genere istantanee del crate `sysinfo` |
| **Zero sottoprocessi di telemetria** | Sì — rigorosamente zero shell / strumenti CLI | Parziale (strumenti ausiliari come `nvidia-smi` / `sensors` per alcuni backend) | Di solito sì (tramite `sysinfo`) |
| **Protezione NVIDIA RTD3 D3cold** | Controllo PCI `runtime_status` prima dell'inizializzazione + backoff a riposo di 15 s dell'ADR 0003 + rilascio sicuro in D3cold | Polling configurabile / strumento esterno | Spesso assente o risveglia la dGPU durante il polling |
| **Diagnostica approfondita e sensori** | Riepilogo Bento in vetro satinato da 440 px + 7 schede (incl. `hwmon` completo, SMART, ZRAM/Zswap, Energia) | Ricchi menu popup e grafici GNOME | Barra superiore compatta / riepilogo popup leggero |
| **Temi e accessibilità** | Studio colori integrato RGBA/WCAG 2.1 a 3 livelli, 13 palette, pacchetti RON/JSON, `a11y` | Ampie impostazioni di stile GNOME | Eredita il tema / l'accento base di COSMIC |
| **Postura dei privilegi** | Rigorosamente in sola lettura, zero `sudo`/Polkit, zero `X-HostWaylandDisplay`, Flatpak `--device=dri` | Estensione di GNOME Shell (nello stesso processo) | Varia a seconda dell'applet |

---

## Installazione e avvio rapido

### 1. COSMIC Store / Flatpak (installazione in sandbox)

Una volta pubblicato in [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), cerca **Pulse** in **COSMIC Store**, oppure aggiungi il remote Flatpak di COSMIC e installalo dal terminale:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> All'interno della sandbox Flatpak, l'isolamento dei namespace Linux di PID e mount limita gli elenchi dei processi dell'host in `/proc/<pid>` e i mount dell'host. Pulse mantiene la propria sandbox rigorosamente ai privilegi minimi (solo `--device=dri`, zero `--filesystem=host` o `--filesystem=/sys/*`) e in quelle viste mostra un discreto pulsante **Apri Monitor di sistema** attivabile in un clic. Se desideri un'ispezione completa, fuori dalla sandbox, dei processi e dei mount dell'host all'interno di Pulse stesso, installa il pacchetto nativo `.deb` descritto di seguito.

### 2. Pacchetto nativo `.deb` (telemetria completa dell'host)

Scarica l'ultimo `.deb` e il file `SHA256SUMS` da [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), verifica il checksum e installa:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Oppure compila il `.deb` localmente dai sorgenti (richiede [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Compilazione dai sorgenti e pacchettizzazione offline per le distribuzioni

Installa Rust stabile `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) e gli header di compilazione nativi di Pop!_OS:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clona il repository, compila il binario di release con fat LTO (`just`) e installalo in `~/.local` (predefinito) o in un prefisso personalizzato:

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

**Per i manutentori dei pacchetti delle distribuzioni (`rootdir` / `DESTDIR` e vendoring offline):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Aggiungere Pulse al pannello / dock di COSMIC

1. Apri **Impostazioni COSMIC** → **Desktop** → **Pannello** (o **Dock**).
2. Fai clic su **Configura le applet del pannello** → **Aggiungi applet**.
3. Seleziona **Pulse** e posizionala nella sezione del pannello che preferisci (**Inizio**, **Centro** o **Fine**).

---

## Lingue supportate

Pulse include **11 lingue LTR complete della Wave-1** (**`14,289` chiavi Fluent convalidate in totale; `1,299` chiavi per lingua**) incorporate tramite [`i18n-embed`](https://crates.io/crates/i18n-embed) e [Project Fluent](https://projectfluent.org/), insieme ai metadati `.desktop` e AppStream `metainfo.xml` in 11 lingue e alla documentazione tradotta in [`docs/i18n/`](../):

| Codice | Lingua | Catalogo UI | Documentazione |
| :--- | :--- | :--- | :--- |
| `en` | Inglese *(ripiego canonico)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Tedesco (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Spagnolo (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Francese (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Italiano (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](./README.md) |
| `ja` | Giapponese (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Coreano (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polacco (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Portoghese — Brasile (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Russo (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Cinese semplificato (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Negoziazione automatica della lingua del desktop COSMIC:** associa in modo pulito i tag regionali del desktop (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) e carica in memoria solo la lingua attiva più il ripiego inglese (`+844 kB` di `RssAnon` misurati dal vivo in `de_DE.UTF-8`).
- **Verifica CI rigorosa (`just check-i18n`):** impone la parità al 100% di chiavi e variabili in tutte le 11 lingue, i plurali slavi CLDR a 4 forme (`ru`, `pl`), i limiti in byte UTF-8 di `PanelStr` (`<= 32` B) e `A11yStr` (`<= 64` B), la preservazione dei marchi e i vincoli di larghezza del riquadro da `440 px`.

---

## Garanzia di sola lettura rigorosa e privilegi minimi

Pulse è progettato attorno a confini di sicurezza verificabili e imposti dalla CI:

- **Telemetria rigorosamente in sola lettura:** legge solo `/proc`, `/sys`, `libnvidia-ml.so.1` protetto da RTD3 ed endpoint D-Bus in sola lettura. Non scrive mai in `/sys` né nei nodi di controllo dell'hardware.
- **Zero escalation dei privilegi:** non richiede mai `root`, `sudo`, `CAP_SYS_RAWIO` o l'autenticazione Polkit.
- **Zero sottoprocessi di telemetria:** non invoca mai shell, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` o `ps`.
- **Zero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omette completamente `X-HostWaylandDisplay`.
- **Sandbox Flatpak minimale:** usa solo `--device=dri` (mai `--device=all`, `--filesystem=/sys/*` o `--filesystem=host`), limita `--share=network` strettamente alla visibilità delle NIC dell'host in `/proc/net/dev` (zero socket in uscita) e invia gli avvisi tramite `org.freedesktop.portal.Notification` senza permessi.

Consulta [`SECURITY.md`](./SECURITY.md) per la tabella completa di audit dei `finish-args` di Flatpak, il modello delle minacce e lo SLA per la segnalazione privata delle vulnerabilità.

---

## Contribuire e sviluppo

I contributi sono benvenuti! Tutte le pull request devono rispettare le regole di originalità clean room di Pulse, gli header SPDX, gli invarianti architetturali e il **Developer Certificate of Origin (`git commit -s`)**.

### Comandi di verifica rapida

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Confini dei crate del workspace

| Crate | Licenza | Ambito e dipendenze consentite |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Motore di telemetria Linux headless a 3 livelli (`Hot` / `Warm` / `ColdPush`, 8 domini hardware, `RingBuffer`). **Zero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` o `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Schema versionato `cosmic-config` v1 (RON), temi RGBA/WCAG a 3 livelli, `DeviceCapabilities` e `TopBarFitPlan`/`PollPlan`. **Solo** `cosmic-config` (`macro`), `serde`, `ron` e `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Binario dell'applet di pannello COSMIC: `pulse-poller`, barra superiore senza oscillazioni, Riepilogo Bento in vetro satinato da 440 px, 7 schede, Impostazioni e Studio colori, avvisi tramite portale e interfaccia Fluent in 11 lingue. |

### Aggiungere un collettore di sensori o una traduzione

- **Nuovo sensore / collettore hardware:** implementa un parser puro, in sola lettura e coperto da test unitari in `crates/pulse-telemetry` (scegliendo il livello corretto tra `Hot`, `Warm` e `ColdPush` e verificando l'assenza di sottoprocessi/scritture), esponi eventuali flag di capacità tramite `pulse_config::DeviceCapabilities`, collega la vista dell'interfaccia con chiavi `fl!()` ed esegui un benchmark dal vivo con `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Traduzione nuova o migliorata:** modifica i cataloghi Fluent in `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (o i mirror della documentazione in `docs/i18n/<locale>/`), mantieni invariati i termini di marchio e brand ed esegui `just check-i18n && just test`.

### Indice della documentazione

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Configurazione dell'ambiente di sviluppo, confini dei crate, invarianti, guida alla localizzazione e politica DCO
- [`SECURITY.md`](./SECURITY.md) — Modello delle minacce, audit completo dei `finish-args` di Flatpak e segnalazione delle vulnerabilità
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Benchmark dal vivo su Pop!_OS 26.04, elenco dei thread, audit con `strace` e prova di assenza di leak su 20 cicli
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — Checklist di rilascio e distribuzione (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Cronologia completa dei rilasci

---

## Licenze e attribuzione dei marchi

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** è distribuito con licenza **GNU General Public License v3.0 only (`GPL-3.0-only`)** — vedi [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** e **`crates/pulse-config`** sono distribuiti con licenza **Mozilla Public License 2.0 (`MPL-2.0`)** — vedi [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ è un marchio di System76, Inc. Pulse (`cosmic-ext-applet-pulse`) è un progetto comunitario indipendente e non è affiliato a System76, Inc. né da essa approvato. Vedi [`NOTICE`](../../../NOTICE).

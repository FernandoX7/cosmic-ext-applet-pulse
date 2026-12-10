<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Audit de performances & de durcissement de la version

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <strong>Français</strong> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Ce document consigne l’audit des performances, des appels système, des fuites de mémoire/threads et de la résilience de **Pulse v0.1.0** (`cosmic-ext-applet-pulse`), réalisé en direct en production sous Pop!_OS COSMIC 26.04. Chaque chiffre ci-dessous a été mesuré empiriquement sur du matériel réel dans `cosmic-panel` ; rien n’est estimé ni extrapolé.

---

## 1. Matériel de test, OS & environnement de compilation

| Composant | Valeur vérifiée |
| :--- | :--- |
| **Système** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 cœurs / 24 threads) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, pilote `595.104.02`, gestion d’énergie PCI à l’exécution `active` / `control=on`) |
| **Mémoire** | 188 GiB de RAM DDR5 + 91 GiB de Swap / ZRAM (`zram0`) |
| **Écran** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **mise à l’échelle HiDPI 200%**) |
| **OS & noyau** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Panneau** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Chaîne d’outils** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Épinglages GUI / exécution** | `libcosmic 1.0.0` & `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (moteur de rendu logiciel `tiny-skia`, zéro `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (exclusivement Tokio), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Gardes de l’allocateur / de l’exécution** | `mallopt(M_ARENA_MAX, 2)` au démarrage, `malloc_trim(0)` à la fermeture de la fenêtre contextuelle, `TOKIO_WORKER_THREADS=1` |

### Audit du binaire de publication (`cargo build --release -p cosmic-ext-applet-pulse`)

Compilé avec le `[profile.release]` de l’espace de travail : `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` sur x86_64).

| Mesure | Référence avant durcissement (`99d013f`) | Version finale (`86c0533`) | Écart |
| :--- | :--- | :--- | :--- |
| **Taille sur disque (sans symboles, avec i18n Fluent)** | `21,453,792` B (`20.46 MiB`, 1,268 clés) | **`21,491,552` B (`20.50 MiB`, 1,276 clés)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Format du binaire (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Identique |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **`.deb` natif (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Vérifié (`dpkg-deb -I/-c`) |
| **Bibliothèques partagées dynamiques (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**zéro** `libvulkan`, **zéro** `libEGL`/`libGL`, **zéro** `libnvidia-ml` lié en dur) | Zéro nouvelle dépendance |

> **Remarque sur l’empreinte du binaire :** malgré l’ajout du moteur complet de budget d’espace du panneau (`pulse_config::budget`), de l’interface du Studio de budget d’espace de la barre supérieure (badges `Hidden — no space`, jauge de budget en direct, cartes de largeur des préréglages), de l’invalidation sélective et quantifiée de `TabChartCaches`, de la libération instantanée des FD par cœur en mode `PackageOnly` (`86c0533`) et de 8 nouvelles clés Fluent, les primitives de style partagées (`widgets/primitives.rs`), la répartition unifiée via `ChartProgram` et `.sort_unstable_by` ont limité la croissance nette du binaire de publication à **`+36.9 KiB` (`+0.18%`)**. L’ensemble des mesures en direct au repos/`strace`/20×/fenêtre ouverte ci-dessous a été relevé sur `5e87307`, et la chute instantanée de `114 → 83` FD après fermeture a été contrôlée ponctuellement sur 5 cycles en direct directement sur `86c0533`. Pour l’empreinte de publication ultérieure après l’internationalisation en 11 langues de la Wave 1 et `DeviceCapabilities` (binaire `22,417,632` B / `21.38 MiB`, `.deb` `6,537,296` B / `6.23 MiB`, `14,289` clés validées / `1,299` par langue) ainsi que pour l’audit en direct au repos fenêtre fermée en `de_DE.UTF-8`, voir la [section 9](#9-internationalisation-en-11-langues--empreinte-de-la-version-devicecapabilities).

---

## 2. Synthèse — Objectifs budgétaires vs résultats mesurés en direct (`5e87307`)

| Catégorie d’audit | Budget cible | Résultat mesuré en direct (`5e87307`) | Statut |
| :--- | :--- | :--- | :---: |
| **Threads au repos, fenêtre fermée (sans GPU / RTD3)** | `<= 8` threads (`TOKIO_WORKER_THREADS=1`) | **`8` threads** (`8` min / `8` max sur 120 s) | RÉUSSI |
| **Threads au repos, fenêtre fermée (NVML actif en D0)** | Documenter l’écart exact en D0 actif | **`9` threads** (`+1` thread du pilote NVIDIA `cuda0000b00002d`) | RÉUSSI |
| **RSS au repos, fenêtre fermée (sans GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS ; **`24.91 MiB` PSS** ; `6.06 MiB` Anon ; `360 kB` Shmem ; `55` FD) | RÉUSSI |
| **RSS au repos, fenêtre fermée (NVML actif en D0)** | Documenter l’écart exact en D0 actif | **`49.24 MiB`** (`50,424 kB` VmRSS ; `44.78 MiB` PSS ; écart de `+20.09 MiB` dû au pilote NVIDIA ; `464 kB` Shmem ; `74` FD) | RÉUSSI |
| **Preuve zéro NVML pour GPU délesté faute d’espace** | Une pastille GPU activée mais délestée charge `0 kB` de NVML | **`0` mappage `.so` NVIDIA/CUDA (`0 kB`)**, **`8` threads**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FD | RÉUSSI |
| **CPU au repos, fenêtre fermée (120 s, sans GPU)** | `< 0.5%` d’un cœur | **`0.0833%`** d’un cœur (`10` tics sur `120.001 s` — **`-23.1%`** par rapport à la référence de `0.1083%`) | RÉUSSI |
| **CPU au repos, fenêtre fermée (120 s, NVML actif en D0)** | `< 0.5%` d’un cœur | **`0.1083%`** d’un cœur (`13` tics sur `120.001 s` — **`-13.4%`** par rapport à la référence de `0.1250%`) | RÉUSSI |
| **Politique de threads `zbus 6`** | Zéro thread `async-io` / `blocking` de `zbus 6` | **Vérifié via `Cargo.lock` + `strace`** : `zbus 6.6.0` est strictement Tokio ; l’unique paire `async-io` + `blocking-1` appartient à l’`a11y` de `libcosmic` en amont (`accesskit_unix@6c20249` → `zbus 5.19.0`) | RÉUSSI |
| **Appels `execve` de sous-processus de télémétrie** | `0` sous-processus de télémétrie dans `strace` | **`0`** en régime établi sur `62.67 s` (cas A) & `32.64 s` (cas B) (`0` sous-processus de télémétrie sur toute la durée de vie) | RÉUSSI |
| **Boucles de redessin `timerfd` haute fréquence** | Zéro boucle `timerfd` de 10–30 ms | **`0`** appel `timerfd_settime` en régime établi sur `62.67 s` (cas A) & `32.64 s` (cas B) | RÉUSSI |
| **Preuve d’absence de fuites sur 20 ouvertures/fermetures** | `0` fuite de thread/SHM/FD ; chute instantanée des FD & `malloc_trim(0)` | **20/20 vérifiés (`5e87307`) + 5/5 contrôles ponctuels des FD instantanés (`86c0533`)** : `9 ↔ 10 ↔ 9` thr, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FD immédiatement à `+0.3 s`** (`0` instantané transitoire à `107`), `~12.2 MiB` récupérés/fermeture | RÉUSSI |
| **CPU fenêtre contextuelle ouverte (440 px @ 200% HiDPI)** | Mesure honnête en direct sur toutes les vues | **`2.53%`** Aperçu (`-11.8%` par rapport à `2.87%`), **`1.00%`** en pause (`0.25%` UI), **`0.58%–3.00%`** sur les 7 onglets (**GPU `-31.6%`**, **Stockage `-46.4%`**, **Énergie `-30.1%`**, **Mémoire `-13.0%`**), **`0.60%`** Paramètres | RÉUSSI |
| **Test de torture P0 de débordement & d’orientation du panneau** | Zéro gel, plantage ou erreur de fenêtre de `cosmic-panel` | **100 % RÉUSSI** : les 5 préréglages + 8 modules en grande police (`1,511/540 px · 6 hidden`) + `Top→Left→Bottom→Right→Top` avec les Paramètres ouverts ; PID du panneau `3710690` inchangé, `0` erreur de journal de fenêtre contextuelle | RÉUSSI |
| **Stress : thème / orientation rapides / RON corrompu** | Zéro plantage, zéro panique, zéro fuite de thread/FD | **Tous RÉUSSIS** : 25 changements de thème COSMIC, 8 changements d’orientation du panneau, récupération d’un RON corrompu au démarrage à froid & au rechargement à chaud | RÉUSSI |

---

## 3. Audit au repos de 120 secondes, fenêtre fermée

Deux fenêtres de repos propres de 120 secondes ont été enregistrées dans `cosmic-panel` en direct, à la cadence de relevé par défaut fenêtre fermée de `2000 ms` (`closed_poll_ms = 2000`), sans aucune activité synthétique de la souris ou du clavier :

- **Cas A (barre supérieure sans GPU) :** `PerformancePro` avec les pastilles CPU (courbe + température du boîtier), Mémoire (% + barre) et Réseau actives — pastille GPU omise, de sorte que `PollMask` exclut `GPU_NVML` et que `libnvidia-ml.so.1` n’est jamais chargée par `dlopen`. Représente les systèmes sans GPU NVIDIA dédié actif ou les portables hybrides dont le dGPU est suspendu en PCI D3cold.
- **Cas B (GPU NVIDIA actif en D0) :** configuration par défaut `PulseConfig::default()` (`PerformancePro` : CPU + GPU + Mémoire + Réseau) sur la Bonobo WS, avec le GPU RTX 5090 Laptop maintenu en PCI D0 actif (`runtime_status = active`).

### Comparaison mémoire, threads, FD & CPU sur 120 s (`5e87307`)

| Mesure | Cas A : sans GPU (`PID 3885161`) | Cas B : NVML actif en D0 (`PID 3886162`) | Écart NVML actif en D0 | Référence avant durcissement (cas A / cas B) |
| :--- | :---: | :---: | :---: | :---: |
| **Durée de l’audit** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **CPU au repos sur 120 s (1 cœur)** | **`0.0833%`** (`10` tics : `5u` + `5s`) | **`0.1083%`** (`13` tics : `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Changements de contexte du thread principal / s** | `2.22 /s` (`250` vol., `17` invol.) | `2.22 /s` (`257` vol., `9` invol.) | `0.00 /s` | *(la référence précédente additionnait tous les threads : `10.86` / `11.22 /s`)* |
| **VmRSS (début → fin)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (tas privé / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (code partagé / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (SHM Wayland `softbuffer`)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (pastille GPU plus large) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Threads (min / max / fin)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Descripteurs de fichiers ouverts (min / max / fin)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **`.so` NVIDIA/CUDA mappés (`smaps`)** | `0 kB` (`0` mappage) | `5,628 kB` de RSS fichier (`11` mappages : `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` de `RssAnon` | Coût exact du pilote | Identique |

### Preuve zéro NVML pour la pastille GPU délestée faute d’espace (`PID 3884294`)

Pour vérifier que `pulse_config::TopBarConfig::required_poll_plan_for_fit` exclut `PollMask::GPU_NVML` chaque fois qu’une dernière pastille GPU **activée** est délestée faute d’espace dans le panneau fenêtre fermée, Pulse a été relancée (instance neuve) avec une disposition à 5 modules en police `Large` (`CPU | Memory | Network | Storage | GPU`, où `CPU` et `Memory` consomment le plafond de `540 px` du panneau et où la pastille `GPU` activée est masquée faute d’espace) :

| Mesure | Résultat mesuré (`PID 3884294`, stabilisé après 6 tics fenêtre fermée) | Verdict |
| :--- | :--- | :---: |
| **Mappages NVIDIA / CUDA / NVML dans `/proc/<pid>/smaps`** | **`0` mappage (`0 kB` de taille virtuelle, `0 kB` de RSS)** | **RÉUSSI — zéro `dlopen` de NVML** |
| **Threads** | **`8`** (aucun thread de travail `cuda0000b00002d` lancé) | **RÉUSSI** |
| **VmRSS / PSS / RssShmem / FD ouverts** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FD | **RÉUSSI** |

> **Pourquoi NVML actif en D0 ajoute ~20 MiB de RSS :** même lorsque Pulse n’alloue elle-même aucun tampon GPU, la bibliothèque NVIDIA `libnvidia-ml.so.595.104.02` charge `libcuda.so.595.104.02`, qui mappe `5.50 MiB` de code partagé plus `~16 MiB` de `.bss`/tas privé du pilote, et lance un thread d’événements `cuda0000b00002d`. Lorsque la pastille GPU est désactivée, délestée faute d’espace dans le panneau, ou lorsque tous les GPU NVIDIA sont suspendus à l’exécution en PCI D3cold (`rtd3_sleep_guard = true`), Pulse ignore complètement `Nvml::init()` — aucune bibliothèque NVIDIA n’est mappée et le repos fenêtre fermée reste à **`8` threads / `28.4–29.2 MiB` de RSS (`24.1–24.9 MiB` de PSS)**.
>
> **Remarque honnête sur la RSS par rapport à la référence d’avant l’i18n :** par rapport à la référence d’avant l’i18n (`27.38 MiB` cas A / `47.45 MiB` cas B), la RSS fenêtre fermée après un démarrage à froid a augmenté de `~1.8 MiB` (`+0.86 MiB` de `RssAnon` + `+0.95 MiB` de `RssFile`) en raison du paquet de localisation Fluent embarqué de 1,276 clés et de l’état du budget d’espace / du cache sélectif, tandis que **le CPU au repos fenêtre fermée sur 120 s a baissé de `-23.1%` (cas A) et `-13.4%` (cas B)** et que la SHM Wayland fenêtre fermée a diminué de **`-16` à `-24 kB`**.

---

## 4. Répartition complète des threads `/proc/<pid>/task/*/comm`

Vérifié via `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, une trace de démarrage `strace -f` `clone3`/`prctl(PR_SET_NAME)` et le graphe de dépendances de `Cargo.lock` :

| # | `comm` du thread | `wchan` (repos) | Cas A (CPU sur 120 s) | Cas B (CPU sur 120 s) | Provenance exacte & rôle |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` tics) | `0.075%` (`9` tics) | Boucle principale d’interface `winit`/`iced`/`tiny-skia` & d’événements Wayland |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Unique thread de travail du runtime Tokio (`TOKIO_WORKER_THREADS=1`) ; exécute l’observateur `cosmic-config` & le niveau Cold paresseux `zbus 6.6.0` |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Thread du protocole Wayland `cosmic_panel_applet` de `libcosmic` / `sctk` `calloop` (vérifié dans `strace` recevant les événements de registre `cosmic_panel_applet`) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Thread data-device Wayland de `smithay-clipboard 0.8.0`, lancé par `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` tics) | `0.042%` (`5` tics) | Unique thread OS de télémétrie dédié de Pulse (`mpsc::recv_timeout` dormant proprement entre les relevés ; zéro thread de minuterie supplémentaire) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Thread adaptateur AT-SPI2 de `accesskit_unix 0.18.0` en amont (`wash2/accesskit#6c20249`), qui surveille `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Thread du pool bloquant de `zbus 5.19.0` en amont, lancé strictement par le n° 6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` tic) | `0.000%` (`0` tic) | Thread réacteur `async-io` de `zbus 5.19.0` en amont, lancé strictement par le n° 6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(absent)* | `0.000%` (`0` tic) | **NVIDIA actif en D0 uniquement :** thread d’événements interne du pilote `libcuda.so.595.104.02` pour le bus PCI `0000:02` |
| 10 | `tokio-rt-worker` *(transitoire, fenêtre ouverte uniquement)* | `ep_poll` | *(absent)* | *(absent)* | **Fenêtre contextuelle ouverte uniquement :** thread gestionnaire Wayland de l’`activation_token_subscription` de `libcosmic` (hérite du `comm` `tokio-rt-worker` via `std::thread::spawn` depuis Tokio) ; se termine proprement sur `token_tx = None` à chaque fermeture de la fenêtre contextuelle |

### Vérification `zbus 6` exclusivement Tokio (`Cargo.lock`)

L’inspection directe de `Cargo.lock` confirme que la pile D-Bus propre à Pulse n’a **aucune** dépendance `async-io` ni `blocking` :
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (dépend UNIQUEMENT de `zbus_macros`, `zbus_utils` ; s’exécute strictement sur l’unique thread de travail Tokio de Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (dépend de `async-io` + `blocking`). Cette dépendance `a11y` de `libcosmic` en amont est l’unique source des threads n° 6 à 8.

### Vérification des `OwnedFd` persistants du niveau Hot (cas A, `55` FD)

L’inspection de `/proc/3885161/fd` pendant le cas A confirme l’absence **totale** de FD persistants sur les bus `hwmon` lents (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`) :
- `OwnedFd` persistants du niveau Hot sur `/proc` & `/sys` : `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — uniquement le capteur du boîtier), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` et les nœuds `{operstate,carrier}` par NIC.
- FD d’exécution : `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (tous désarmés), `3` `pipe`, `5` SHM/memfd.

---

## 5. Audit `strace` des appels système en régime établi

Comme Pop!_OS est livré avec `kernel.yama.ptrace_scope = 1`, `strace -f -ttt -T` a été lancé comme parent direct de `cosmic-ext-applet-pulse` dans `cosmic-panel` (100 % conforme à YAMA sans `sudo`, en préservant le FD hérité `WAYLAND_SOCKET`), lors d’exécutions dédiées distinctes des mesures CPU de 120 s sans traçage. Les `15.0 s` initiales de démarrage/amorçage ont été exclues afin d’isoler l’activité réelle en régime établi, fenêtre fermée.

### Cas A — Repos fenêtre fermée sans GPU (fenêtre de régime établi de `62.67 s` : `t = 15.0 s .. 77.67 s`)

- **Total des appels système :** `3,020` appels en `62.67 s` = **`48.19 appels système/s`** sur les 8 threads (contre `48.45/s` pour la référence d’avant durcissement)
- **`execve` / `execveat` en régime établi :** **`0`** (zéro sous-processus de télémétrie sur toute la durée de vie ; les seuls `execve` au démarrage provenaient de recherches de polices/portail en amont par `winit-wayland`/`sctk-adwaita` : `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` en régime établi :** **`0`**
- **`ioctl` NVML en régime établi :** **`0`** (`0` FD `/dev/nvidia*` ouvert)

| Appel système | Appels (`62.67 s`) | Appels / s | Rôle |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Lectures de télémétrie persistantes `OwnedFd` du niveau Hot |
| `futex` | 724 | 11.55 | Sommeil `mpsc::recv_timeout(2s)` de `pulse-poller` + passages de mutex |
| `read` | 313 | 4.99 | Réveils eventfd/pipe (vidages non bloquants `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | Armement des boucles d’événements `calloop` / `winit` |
| `epoll_pwait` | 251 | 4.01 | Attentes au repos de l’interface principale + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Notifications de réveil eventfd |
| `epoll_wait` | 140 | 2.23 | Attentes au repos du thread de travail Tokio + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Lectures du socket Wayland |
| `brk` | 60 | 0.96 | Ajustements mineurs du tas glibc (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Validations de trames Wayland exactement toutes les 2.0 s fenêtre fermée (`31` en `62.67 s`)** |
| `madvise` | 18 | 0.29 | Récupération de pages du tas |
| `openat` | 10 | 0.16 | **`/sys/class/net/<nic>/speed` du niveau Warm une fois toutes les `6.0 s`** |
| `close` | 10 | 0.16 | Fermeture correspondante pour la vérification de vitesse NIC du niveau Warm |
| `mprotect` | 2 | 0.03 | Mises à jour de la protection des pages de l’allocateur |

### Cas B — Repos fenêtre fermée avec NVML actif en D0 (fenêtre de régime établi de `32.64 s` : `t = 15.0 s .. 47.64 s`)

- **Total des appels système :** `1,849` appels en `32.64 s` = **`56.64 appels système/s`** sur les 9 threads (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` en régime établi :** **`0`** | **`timerfd_settime` en régime établi :** **`0`**
- **Cadence des `ioctl` NVML (preuve de l’ADR 0003) :** **`2` appels en `32.64 s` (`0.061 /s`)** — confirmant empiriquement qu’après `3` mesures consécutives d’utilisation GPU à `0%`, **le délai d’inactivité de 15 secondes de l’ADR 0003** espace les requêtes NVML en D0 actif de toutes les `2 s` à une fois toutes les `15 s`, afin que la gestion d’énergie PCI à l’exécution du noyau puisse entrer en D3cold sans être perturbée.

---

## 6. Preuve d’absence de fuites sur 20 ouvertures/fermetures de la fenêtre contextuelle

### Méthodologie

Piloté en direct sur une instance neuve de Pulse `5e87307` en configuration par défaut (`PID 3886162`, RTX 5090 maintenue en D0 actif) à l’aide de `/dev/uinput` (pointeur absolu virtuel `python3-evdev` sous l’ACL standard du siège, zéro root/`sudo`) envoyant de véritables clics de pointeur Wayland via `cosmic-comp` → `cosmic-panel`, suivi d’un contrôle ponctuel des FD instantanés sur 5 cycles avec la version finale `86c0533` (`PID 3917621`) :
1. Placer le curseur sur une coordonnée neutre et cliquer sur la pastille CPU de Pulse dans le panneau supérieur pour ouvrir la fenêtre contextuelle Bento en verre dépoli de `440 px`.
2. Vérifier automatiquement l’état ouvert (`RssShmem > 4,000 kB` et `Threads >= 10`), échantillonner à l’ouverture (`+1.5 s`) et enregistrer `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Cliquer sur le bouton Fermer (`×`) de l’en-tête de la fenêtre contextuelle pour la fermer.
4. Vérifier automatiquement l’état fermé (`RssShmem < 1,000 kB` et `Threads == 9`), échantillonner immédiatement après la fermeture (`+0.3 s` pour `malloc_trim(0)`, le démontage du thread Wayland et la chute des FD) puis une fois stabilisé après la fermeture (`+1.5 s`), en enregistrant `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Répéter sur **20 cycles consécutifs** (`20/20` ouvertures vérifiées, `20/20` fermetures vérifiées), puis laisser stabiliser `+5.0 s` fenêtre fermée.

### Tableau de preuve d’absence de fuites (`PID 3886162`, après durcissement `5e87307`)

| Point de contrôle | VmRSS | RssAnon | RssShmem | PSS | Threads | FD ouverts (+0.3 s → +1.5 s) | Remarques |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Référence (0 ouverture, fermée)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | État fermé à froid avant toute ouverture |
| **Cycle 1 — Ouverte** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` thread de jeton, `+10.27 MiB` de SHM HiDPI 2×, FD paresseux `zbus 6` + `AllCores` |
| **Cycle 1 — Fermée** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` récupérés via `malloc_trim(0)` + libération de la SHM ; `+9` FD paresseux uniques `zbus 6` / niveau Warm |
| **Cycle 5 — Ouverte** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | `10` threads, `10,976 kB` de SHM et `114` FD identiques |
| **Cycle 5 — Fermée** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` écart de thread/SHM/FD par rapport au cycle 1 |
| **Cycle 10 — Ouverte** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | `10` threads, `10,976 kB` de SHM et `114` FD identiques |
| **Cycle 10 — Fermée** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Plateau de RSS en décélération (`+128 kB` sur 5 cycles) |
| **Cycle 15 — Ouverte** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | `10` threads, `10,976 kB` de SHM et `114` FD identiques |
| **Cycle 15 — Fermée** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Seulement `+32 kB` sur les cycles 10–15 |
| **Cycle 20 — Ouverte** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | `10` threads, `10,976 kB` de SHM et `114` FD identiques |
| **Cycle 20 — Fermée** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` fuite de thread, `0 kB` de fuite de SHM, `0` fuite de FD sur les 20 cycles** |
| **Stabilisé après 20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 cycles vérifiés ; `+552 kB` au total du cycle 1 au cycle 20 (`-88 kB` de mieux que les `+640 kB` de la référence)** |

### Analyse des fuites
- **Zéro fuite de thread (`9 → 10 → 9` sur 20/20 cycles) :** prouve que le conditionnement de l’`activation_token_subscription` par `PulseApplet::subscription` sur `self.nav.popup`, combiné à `self.token_tx = None` dans `finish_popup_close()`, arrête proprement le thread gestionnaire du jeton d’activation Wayland de `libcosmic` à chaque fermeture.
- **Zéro fuite de SHM Wayland (`464 → 10,976 → 464 kB` sur 20/20 cycles) :** l’allocation complète de `10.27 MiB` du tampon `softbuffer` de la fenêtre contextuelle est libérée à chaque `destroy_popup`.
- **Réconciliation instantanée des FD après fermeture (`114 → 83` immédiatement à `+0.3 s`, vérifié sur `86c0533`) :** sur `5e87307`, les FD des surfaces Wayland chutaient immédiatement (`114 → 107` à `+0.3 s`) tandis que `CpuCollector` fermait ses 24 FD `coretemp` par cœur au balayage suivant (`107 → 83` à `+1.5 s`). Depuis `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` appelant `close_core_fds()` immédiatement sans attendre le relevé suivant), un contrôle ponctuel en direct sur 5 cycles avec le `PID 3917621` a confirmé **`114 → 83` FD immédiatement à `+0.3 s` sur `5/5` cycles** (`0` instantané transitoire à `107`, `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` de SHM, PID `cosmic-panel` `3710690` inchangé, `0` erreur de journal de fenêtre contextuelle). Passer aux onglets non thermiques (GPU, Stockage, Mémoire, Réseau, Énergie, Paramètres) fait également chuter instantanément les FD de `114 → 90`.
- **Plateau asymptotique de la RSS via `malloc_trim(0)` :** la RSS fenêtre fermée chute de **`~12.2 MiB`** immédiatement à chaque fermeture. L’écart résiduel de `+552 kB` entre le cycle 1 fermé (`52,300 kB`) et le cycle 20 fermé (`52,852 kB`) décélère proprement (`+300 kB` sur les cycles 1–5 → `+128 kB` sur 5–10 → `+32 kB` sur 10–15 → `+92 kB` sur 15–20) à mesure que les tampons circulaires d’historique et les caches de glyphes `cosmic-text` se stabilisent.

---

## 7. Tests de résistance

### 7.1 Changements rapides de thème COSMIC
Basculement en direct des configurations de thème du bureau (`com.system76.CosmicTheme.{Mode,Dark,Light}`) entre **Clair**, **Sombre**, **Contraste élevé (`is_high_contrast = true`)**, **Verre dépoli désactivé/activé (`frosted_applets = false/true`, `frosted = Low/High`)** et **Accent personnalisé (`#FF9F1CFF` Ambre / `#2EC4B6FF` Émeraude)** sur le panneau en direct `PID 3509237` (25 transitions rapides au total sur 2 séries de vérification, espacées de `0.7–0.8 s`) :
- **Nombre de plantages / relances :** `0` (`same_pid = true` sur les 25 transitions)
- **Stabilité des threads / FD / SHM :** `9` threads, `74` FD et `488 kB` de SHM parfaitement stables à chaque changement
- **Enveloppe de RSS :** `48,916 kB` de référence → `49,016 kB` après restauration (`+100 kB` au total sur 25 rechargements complets de thème)

### 7.2 Changements d’orientation du panneau horizontal ↔ vertical
Cycle en direct de `com.system76.CosmicPanel.Panel/v1/anchor` selon `Top → Left → Bottom → Right → Top` sur 2 tours complets (`8` transitions, `1.5 s` de maintien chacune) sur le `PID 3509237` :
- **Nombre de plantages / blocages de disposition :** `0` (`same_pid = true` sur les 8 transitions)
- **Stabilité des ressources :** `48,972 kB` de VmRSS, `21,944 kB` de RssAnon, `488 kB` de RssShmem, `9` threads et `74` FD identiques dans chaque orientation horizontale et verticale.

### 7.3 Récupération de configurations RON corrompues & partielles
1. **Test de corruption au démarrage à froid :** arrêt de Pulse, puis écriture de fichiers RON cassés dans `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/` :
   - `top_bar` : tronqué au milieu d’une structure (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme` : syntaxe malformée (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms` : incohérence de type (`"not_a_u64_interval"`)
   - `units` : clé partielle **valide** (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Résultat :** Pulse a démarré à froid proprement (`PID 3540951`), s’est repliée sur les valeurs par défaut `PerformancePro` pour les clés corrompues tout en **préservant les `units` valides** (rendu `°F` et `Kbps` vérifié visuellement sur le panneau en direct), et a fonctionné proprement lors d’une vérification de 10 s (`0.10%` de CPU, `48,752 kB` de RSS, `9` threads, `74` FD, zéro panique dans `journalctl`).
2. **Test de corruption au rechargement à chaud :** pendant l’exécution du `PID 3540951`, écriture directe dans `v1/` d’un `alerts` invalide (`CORRUPT_HOT_WRITE(((`) et d’un `open_poll_ms` en dépassement (`42949672959999999999999999`).
   - **Résultat :** zéro plantage (`same_pid = true`), `9` threads & `74` FD constants, `48,884 kB` de RSS, zéro panique dans `journalctl`.

### 7.4 Test de torture P0 de débordement & de gel lié à l’orientation du panneau (`5e87307`)
Avec `X-OverflowMinSize=1` installé et `cosmic-panel` en direct (PID `3710690`), ouverture de la fenêtre contextuelle **Paramètres → Barre** de Pulse, maintenue ouverte en continu pendant :
1. Les **5 préréglages en un clic** (*Minimaliste*, *Performance Pro*, *Suivi thermique*, *Barre d’énergie*, *Micro-anneaux seuls*) cliqués en direct l’un après l’autre.
2. Une **disposition de stress à 8 modules en police `Large`** (`1,511 / 540 px · 6 hidden for space`), confirmant visuellement le délestage actif de la barre supérieure (`2/8` pastilles tenant dans l’espace, rendues proprement sous le plafond de `540 px`) et l’affichage en direct des badges ambre `Hidden — no space` des modules dans les Paramètres.
3. Un **cycle complet en direct sur les 4 orientations du panneau** (`Top → Left → Bottom → Right → Top`) pendant que les Paramètres restaient ouverts.
4. Une vérification de la réactivité après la torture : l’horloge du panneau a avancé normalement (`03:48:59 → 03:49:01`) et un clic sur Pulse a basculé proprement la fenêtre contextuelle (`4,304 ↔ 14,816 kB` de SHM).
- **Résultat : 100 % RÉUSSI.** Le PID `3710690` de `cosmic-panel` n’a jamais changé, `journalctl --user` a enregistré **`0`** message `No parent surface found for popup` et **`0`** message `surface missing from known popups`, et aucun gel ni plantage de l’applet ne s’est produit.

---

## 8. Analyse du CPU fenêtre contextuelle ouverte & de l’`Autosize` de `libcosmic` (`5e87307`)

Mesuré en direct sur le `PID 3886162` (largeur logique de `440 px` = `880 px` physiques @ mise à l’échelle HiDPI 200%, verre dépoli activé, RTX 5090 active en D0, `open_poll_ms = 1000`), en maintenant le curseur neutre en `(40, 1200)` pour éliminer les effets de survol, et comparé directement à la référence d’avant durcissement `99d013f` :

| Vue de la fenêtre contextuelle | Fenêtre de mesure | CPU après durcissement (`5e87307`) | Référence avant durcissement | Écart | Interface principale / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Thr / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Aperçu (en direct, 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Aperçu (en pause, 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **Onglet CPU (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **Onglet GPU (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Onglet Capteurs / Ventilateurs (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Onglet Stockage (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Onglet Mémoire (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Onglet Réseau (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Onglet Énergie (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Studio des Paramètres** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Fermée après les onglets (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Analyse honnête du CPU fenêtre contextuelle ouverte & de l’`Autosize` de `libcosmic`
1. **Gains substantiels du cache sélectif sur les onglets détaillés & l’Aperçu :** remplacer le `clear_all()` aveugle à chaque tic de 1 Hz par une invalidation quantifiée de `TabChartCaches` limitée à l’onglet actif, restreindre `OverviewChartCaches` à `TabId::Overview`, regrouper le remplissage de la grille par cœur et fusionner les segments plats des mini-graphiques a réduit le CPU en direct de **`-46.4%` sur le Stockage (`1.25% → 0.67%`)**, **`-31.6%` sur le GPU (`1.58% → 1.08%`)**, **`-30.1%` sur l’Énergie (`0.83% → 0.58%`)**, **`-13.0%` sur la Mémoire (`1.92% → 1.67%`)**, **`-11.8%` sur l’Aperçu (`2.87% → 2.53%`, `-22.5%` pour le thread d’interface)** et **`-6.8%` sur les Capteurs (`2.50% → 2.33%`)**, tout en maintenant le **Studio des Paramètres parfaitement stable à `0.60%`** malgré l’ajout du visualiseur de budget d’espace en direct.
2. **Aucune boucle de redessin incontrôlée de l’`Autosize` au repos :** dans `libcosmic@3479b2fd`, `popup_container()` enveloppe la fenêtre contextuelle dans `Autosize` (`src/widget/autosize.rs`), et `iced/winit/src/lib.rs:1423–1467` injecte `Event::Wayland(RequestResize)` à chaque passe de mise à jour d’une fenêtre active, en comparant `requested_size.cast::<u32>()` aux dimensions physiques de la surface. Mettre en pause la télémétrie en direct de l’Aperçu fait chuter le thread d’interface principal de `2.07%` à **`0.25%`** (3 tics en `12.0 s`), ce qui confirme que la disposition fixe de `440 px` de Pulse (`POPUP_TARGET_WIDTH`) ne déclenche jamais de boucle de rétroaction de configuration/redimensionnement.
3. **D’où proviennent les `~2.1%` restants du coût d’interface de l’Aperçu en direct :** Pulse désactive délibérément `wgpu` pour éviter `~150–300 MiB` de RSS de contexte GPU Vulkan/Mesa dans une applet de panneau ; chaque mise à jour de télémétrie à `1 Hz` rastérise donc sur le CPU, via `iced_tiny_skia`, le tableau de bord Bento translucide en verre dépoli de `440×~750` logiques (`880×~1500` physiques @ 200% HiDPI), effectue une passe de disposition `Autosize` et transfère le résultat via la SHM `softbuffer`. Comme `libcosmic` ne maintient la fenêtre contextuelle active que pendant que l’utilisateur l’inspecte, l’impact total sur le bureau revient à **`0.083%–0.108%`** dès que la fenêtre contextuelle se ferme.
4. **Le conditionnement des ressources par onglet actif fonctionne de bout en bout :** passer de l’Aperçu/CPU/Capteurs (`114` FD) à GPU, Stockage, Mémoire, Réseau, Énergie ou Paramètres libère immédiatement les 24 FD `coretemp` `AllCores` (`114 → 90` FD), et `pulse-poller` descend à `0.08%` sur les onglets qui n’analysent pas `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Internationalisation en 11 langues & empreinte de la version `DeviceCapabilities`

Après la référence à 1 langue (`86c0533`), Pulse a franchi deux derniers jalons de la v0.1.0 avec **zéro modification des dépendances de `Cargo.lock`** (`cargo-sources.json` Flatpak inchangé) :

1. **Localisation en 11 langues de la Wave 1 (`cf39170` / `176def4`) :** ajout de 10 catalogues Fluent LTR complets (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko` ; jalon historique de `14,036` clés embarquées au total / `1,276` par langue), de métadonnées `.desktop` localisées et d’ajustements issus de l’audit visuel en direct à 440 px.
2. **Durcissement multi-appareils `DeviceCapabilities` & métadonnées AppStream en 11 langues (`5505ec6`..`1e0aec7`) :** ajout de la modélisation `DeviceCapabilities` sans appel système, d’un budget de barre supérieure tenant compte de la visibilité (`fit_top_bar_to_budget_with_visibility`), du durcissement des collecteurs Zswap/deux batteries/DRM/ARM64, du renommage de l’onglet `Sensors`, des états adaptatifs `Power Saver` & `Software Display`, d’un `metainfo.xml` en 11 langues et de `+23` clés Fluent nettes par langue (**`14,289` clés validées au total ; `1,299` par langue**).

### Évolution de l’empreinte du binaire de publication & du `.deb`

| Mesure | Référence à 1 langue (`86c0533`) | Wave 1 en 11 langues (`1,276` clés/langue) | v0.1.0 finale (`1,299` clés/langue, `1e0aec7`) | Écart par rapport à la référence à 1 langue |
| :--- | :---: | :---: | :---: | :---: |
| **Binaire sans symboles (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Les catalogues FTL embarqués résident dans `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **SHA-256 du binaire** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Vérifié (`just build-release`) |
| **`.deb` natif (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Bibliothèques partagées dynamiques (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Identiques | **Identiques (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Zéro nouvelle dépendance |

> **Coût incrémental après `DeviceCapabilities` :** par rapport à la compilation de la Wave 1 en 11 langues (binaire `22,297,312` B / `.deb` `6,489,756` B), le moteur multi-appareils `DeviceCapabilities`, les collecteurs durcis, les états adaptatifs de l’interface, `+253` clés Fluent sur 11 langues (`14,036 → 14,289`) et le `metainfo.xml` AppStream en 11 langues n’ont ajouté que **`+120,320` B (`+117.50 KiB`, `+0.54%`)** au binaire de publication sans symboles et **`+47,540` B (`+46.43 KiB`, `+0.73%`)** au paquet `.deb` compressé.

### Contrôle ponctuel en direct au repos fenêtre fermée dans une langue non anglaise (`de_DE.UTF-8`, démarrage à froid, 25 s strictement fermée)

Mesuré en direct sur la même Bonobo WS dans `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, configuration `PerformancePro` par défaut avec la RTX 5090 active en D0, `25 s` strictement fermée) :

| Mesure | `de_DE.UTF-8` en direct (`PID 1881378`) | Référence à 1 langue active en D0 (cas B) | Écart |
| :--- | :---: | :---: | :---: |
| **État du GPU** | RTX 5090 active en D0 (`0000:02:00.0`, `active`/`on`, 11 mappages) | RTX 5090 active en D0 (11 mappages) | Identique |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Threads / FD ouverts** | **`9` threads / `74` FD** | `9` threads / `74` FD | **`0` / `0`** |

> **Confirmation du tas à langue unique :** le modeste écart de **`+844 kB`** de `RssAnon` confirme que `LANGUAGE_LOADER` n’analyse dans le tas que l’unique paquet Fluent non anglais actif plus le repli anglais — jamais les 11 catalogues embarqués. Les audits visuels en direct en `de`, `ru`, `zh-Hans` et `ja` dans `cosmic-panel` (PID du panneau `3710690` inchangé, `0` erreur de journal de fenêtre contextuelle, 12/12 vues vérifiées après `cf39170` et `176def4`) ont confirmé l’absence de tout rognage ou retour à la ligne à 440 px.

---

## 10. Commandes d’audit reproductibles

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

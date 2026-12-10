<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Icône de Pulse" />

# Pulse

**Moniteur de télémétrie matérielle et de capteurs pour le bureau COSMIC™**

*Pastilles de barre supérieure sans oscillation · Tableau de bord Bento en verre dépoli de 440 px · 7 onglets de diagnostic · NVML compatible RTD3 · Strictement en lecture seule*

[![Version](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Licence : GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Cible : Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 langues · 14,289 clés](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#langues-prises-en-charge)
[![Zéro wgpu · Strictement en lecture seule](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#garantie-de-lecture-seule-stricte--de-moindre-privilège)
[![Repos 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | **Français** | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Vitrine](#vitrine-visuelle) · [Pourquoi Pulse ?](#pourquoi-pulse-) · [Architecture](#architecture) · [Performances](#budget-de-performances-vérifié-en-conditions-réelles) · [Installation](#installation--démarrage-rapide) · [Contribuer](#contribuer--développement)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) est une applet de panneau de télémétrie matérielle et de surveillance des capteurs, conçue en salle blanche, strictement en lecture seule et développée nativement en Rust pour **Pop!_OS COSMIC™ 26.04+** à l’aide de `libcosmic` et `cosmic-config`.

Elle réunit une **barre supérieure modulaire sans oscillation**, un **Aperçu Bento en verre dépoli de 440 px**, **7 onglets de diagnostic approfondi**, des **Paramètres & un Studio couleur intégrés**, ainsi qu’un **moteur de télémétrie Linux à 3 niveaux adapté aux bus** — conçu dès l’origine pour rester quasi silencieux fenêtre fermée (`0.083%` de CPU au repos, `29.16 MiB` de RSS, `8` threads), sans jamais initialiser `wgpu`, lancer de sous-processus de télémétrie ni réveiller un GPU dédié suspendu en D3cold.

---

## Vitrine visuelle

<table>
  <tr>
    <th width="50%">Thème sombre — Aperçu Bento en verre dépoli</th>
    <th width="50%">Thème clair — Adaptation native à COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Aperçu Bento en verre dépoli de Pulse dans le thème sombre de COSMIC" />
      <br />
      <sub>Pastilles de barre supérieure en direct sans oscillation, grille CPU de 24 cœurs, carte multi-GPU, double jauge de RPM des ventilateurs, températures DDR5/NVMe, anneau RAM segmenté avec taux ZRAM et aperçu du stockage SMART.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Aperçu Bento en verre dépoli de Pulse dans le thème clair de COSMIC" />
      <br />
      <sub>Suit en direct les thèmes COSMIC Clair, Sombre et Contraste élevé, la couleur d’accent et le flou de verre dépoli du compositeur grâce aux surfaces natives <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Diagnostics multi-GPU &amp; protection RTD3 D3cold</th>
    <th>Exploration approfondie des capteurs &amp; ventilateurs</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Onglet de diagnostic multi-GPU de Pulse" />
      <br />
      <sub>Sélecteur instantané NVIDIA NVML + Intel/AMD DRM avec détail de la VRAM, consommation/limite de puissance, fréquences, PCIe TX/RX découplé et protection de veille PCI D3cold sans réveil.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Onglet de diagnostic Capteurs et ventilateurs de Pulse" />
      <br />
      <sub>Jauges semi-circulaires de RPM des ventilateurs avec épinglage à la barre supérieure en un clic et arborescence Linux <code>hwmon</code> complète et groupée couvrant ventilateurs, cœurs CPU, barrettes DDR5, disques NVMe et Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Studio de budget d’espace de la barre supérieure</th>
    <th>Studio couleur RGBA / HSVA à 3 niveaux &amp; WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Studio de budget d’espace de la barre supérieure de Pulse" />
      <br />
      <sub>Aperçu inerte en direct de la barre supérieure, jauge de budget en pixels en temps réel (<code>483 / 540 px · Fits</code>), 5 préréglages en un clic adaptés à l’orientation et composeur de modules par priorité avec délestage automatique en cas de débordement.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Studio couleur RGBA à 3 niveaux et WCAG 2.1 de Pulse" />
      <br />
      <sub>Curseurs HSVA/RGBA intégrés à la fenêtre contextuelle, éditeur hexadécimal <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, badge de contraste WCAG 2.1 en direct (<code>AAA 7.1:1</code>), nuancier sélectionné et packs de thème RON/JSON partageables.</sub>
    </td>
  </tr>
</table>

---

## Pourquoi Pulse ?

### Barre supérieure modulaire sans oscillation & gestion de l’espace
- **Panneaux horizontaux & verticaux natifs :** dimensionne dynamiquement icônes et espacements via `suggested_size(bool)` et `suggested_padding(bool)` sur les panneaux et docks COSMIC en haut, en bas, à gauche et à droite.
- **Emplacements déterministes à largeur fixe :** `estimate_slot_width_px` réserve des emplacements horizontaux stables pour que les mesures en direct ne fassent jamais trembler les applets voisines, tandis que le filtrage d’état `PanelRenderKey` évite les redessins Wayland tant que le texte affiché et les mini-graphiques restent inchangés.
- **Protection contre le débordement (rétrécissable) :** déclare `X-OverflowMinSize=1` et calcule un `TopBarFitPlan` ordonné par priorité (`fit_top_bar_to_budget_with_visibility`), délestant proprement les dernières pastilles quand l’espace du panneau se réduit — et désactivant leurs collecteurs, de sorte qu’une pastille GPU masquée faute d’espace mappe **`0 kB`** de NVML.

### Aperçu Bento en verre dépoli de 440 px & adaptation multi-appareils
- **Véritable verre dépoli COSMIC :** s’ouvre exclusivement via `Action::Surface(app_popup / destroy_popup)` pour bénéficier du flou authentique du compositeur Wayland et de l’arrondi d’angles `radius_m`, avec une largeur uniforme de `440 px` afin que la grille Bento à 2 colonnes et le Studio couleur ne soient jamais rognés.
- **S’adapte au matériel réel (`DeviceCapabilities`) :** déduit automatiquement les capacités matérielles à partir des instantanés en direct sans aucun appel système supplémentaire — et s’adapte proprement aux stations de travail multi-GPU, portables hybrides, ordinateurs de bureau sans ventilateur, cartes ARM64 et machines virtuelles (en gérant avec élégance `Zswap`, les profils `Power Saver`, `Software Display`, le regroupement des barres pour les CPU de `>64` cœurs, les jauges de ventilateur compactes à 5 chiffres et les pastilles de matériel absent qui occupent `0 px`).

### Multi-GPU compatible RTD3 & télémétrie sans sous-processus
- **Ne réveille jamais les dGPU en veille :** vérifie `/sys/bus/pci/devices/<bdf>/power/runtime_status` *avant* `Nvml::init()` et avant chaque requête, espace les relevés des GPU inactifs à `0%` selon le délai de 15 secondes de l’ADR 0003 après 3 mesures au repos, filtre les pics de consommation après réveil et utilise une libération sûre en D3cold (`mem::forget`) pour que Pulse ne réveille jamais un GPU NVIDIA suspendu, ni lors d’un relevé, ni à la fermeture.
- **Zéro sous-processus de télémétrie :** lit `/proc`, `/sys`, `libnvidia-ml.so.1` (conditionné par RTD3) et le D-Bus `zbus 6` exclusivement Tokio directement en Rust à mémoire sûre — zéro `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` ou fork de shell.

### Alertes sans permission, prise en compte du bac à sable & 11 langues
- **Notifications de seuil via le portail en priorité :** évalue des règles intégrées pour le CPU (utilisation & température), le GPU (utilisation & température), la RAM, le Swap, l’occupation des disques et la batterie faible — ainsi que des surcharges personnalisées de capteurs `hwmon` (températures/ventilateurs) — avec bandes mortes d’hystérésis et délais entre notifications, et les transmet via `org.freedesktop.portal.Notification` sans permission (avec repli natif sur `org.freedesktop.Notifications`).
- **Intégration Flatpak soignée :** met en cache l’état du bac à sable une seule fois via `OnceLock`, affiche des avis discrets en verre dépoli dans les vues restreintes par le bac à sable (PID / montages de l’hôte) et lance `cosmic-monitor` (ou une commande `system_monitor_command` personnalisée, via `flatpak-spawn --host` sous Flatpak) avec des jetons d’activation XDG Wayland et une récupération sans zombie via `pidfd_open` + `AsyncFd`.

> [!TIP]
> Cliquez sur n’importe quelle carte de résumé de la grille Bento **Aperçu** pour accéder directement à son onglet de diagnostic détaillé — ou configurez le comportement au clic et la visibilité de chaque pastille directement dans **Paramètres → Barre**.

<details>
<summary><strong>Découvrir les 7 onglets de diagnostic approfondi</strong></summary>

1. **CPU :** courbe en aire commutable `60s` / `5m`, répartition de l’utilisation utilisateur/système/attente E/S, matrice de barres par cœur (regroupant proprement les stations de travail de `>64` cœurs en 64 barres) avec replis thermiques `coretemp` épars/hybrides et ARM64/plateforme, gouverneur/EPP/fréquences `cpufreq`, charge moyenne et 5 principaux processus CPU.
2. **GPU :** sélecteur multi-GPU (NVIDIA NVML + Intel/AMD DRM), badge RTD3 `Sleeping (D3)`, détection de `Software Display` (`simpledrm`, `virtio_gpu`, `vmwgfx`), fréquences, consommation/limite de puissance, VRAM/GTT, températures point chaud/mémoire, débit `PCIe` TX/RX découplé et utilisation optionnelle des moteurs DRM via `/proc/<pid>/fdinfo` du même UID.
3. **Capteurs :** bandeau des principaux ventilateurs avec jauges semi-circulaires de RPM (y compris RPM cible et défauts), relevés du rapport cyclique PWM, bascules **Épingler à la barre** en un clic et arborescence complète et groupée des puces Linux `hwmon` (`coretemp`, `acpi_fan`, barrettes DDR5 `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` GPU).
4. **Stockage :** mini-graphiques lecture/écriture à double série par périphérique, corrélation des disques sous-jacents LUKS/LVM/RAID via `dm_name`, diagnostics de santé SMART NVMe/ATA via `UDisks2` (`TtlCache` de `60 s` avec actualisation manuelle en un clic) et barres de capacité des systèmes de fichiers locaux (hors bruit des montages distants/Flatpak).
5. **Mémoire :** anneau RAM segmenté Utilisée/Cache/Libre, historique `60s` / `5m`, taux de compression & économies `ZRAM`, télémétrie Linux `Zswap`/`Zswapped`, périphériques de Swap disque et 5 principaux processus RAM.
6. **Réseau :** résumé RX/TX agrégé des interfaces physiques, filtres Virtuel/Conteneur et VPN/Tailscale, mini-graphiques à double série par NIC, totaux d’octets depuis la session & le démarrage, compteurs d’erreurs/pertes et métadonnées Wi-Fi `NetworkManager` conditionnelles (SSID, signal et débit négocié).
7. **Énergie :** état du secteur, puissance de charge/décharge pour une ou deux batteries, temps restant, santé/nombre de cycles de la batterie (avec précision Wh basée sur la valeur nominale `voltage_min_design`), seuils de charge en lecture seule, consommation du GPU et profil `system76-power` / `UPower.PowerProfiles` en direct (`Performance`, `Balanced`, `Power Saver`) & mode graphique commutable.

</details>

<details>
<summary><strong>Découvrir les 5 préréglages de disposition de la barre supérieure en un clic</strong></summary>

Chaque préréglage est calibré pour tenir confortablement sous le plafond par défaut de `<= 500 px` d’une aile de panneau COSMIC :

| Préréglage | Largeur par défaut | Modules inclus | Idéal pour |
| :--- | :---: | :--- | :--- |
| **Minimaliste** | `123 px` | CPU % · Mémoire % *(Sans bordure)* | Panneaux ultra-compacts & docks étroits |
| **Performance Pro** *(par défaut)* | `483 px` | Courbe CPU + % + °C boîtier · GPU % + °C · Barre mémoire + % · Réseau ↓/↑ | Stations de travail, jeu & usage quotidien |
| **Suivi thermique** | `427 px` | CPU % + °C boîtier · GPU °C + W · RPM max des ventilateurs · Stockage L/É *(Individuel)* | Refroidissement, températures & E/S disque |
| **Barre d’énergie** | `498 px` | CPU % + °C · GPU %/D3 · Mémoire % · Stockage L/É · Réseau ↓/↑ · Batterie % + W *(Compact)* | Portables & stations de travail en télémétrie complète |
| **Micro-anneaux seuls** | `146 px` | Anneaux radiaux pour CPU · GPU · Mémoire · Batterie *(la batterie se masque automatiquement sur les ordinateurs de bureau)* | Barres supérieures denses de type icônes |

</details>

<details>
<summary><strong>Découvrir le Studio couleur à 3 niveaux &amp; les 13 palettes sélectionnées</strong></summary>

Ouvrez **Paramètres → Couleurs** pour personnaliser chaque couche visuelle directement dans la fenêtre contextuelle de 440 px :

- **Niveau 1 — 13 palettes sélectionnées :** *Natif du système (accent dynamique)*, *Sarcelle et ambre*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Carte thermique*, *Monochrome* et *Néon Cyberpunk*.
- **Niveau 2 — Surcharges par module & par élément :** ajustez indépendamment 9 éléments de couleur et d’opacité de remplissage (globalement ou par module) sur les 8 domaines `ModuleId` (**CPU**, **GPU**, **Mémoire**, **Thermique**, **Ventilateur**, **Stockage**, **Réseau**, **Batterie**).
- **Niveau 3 — Studio RGBA / HSVA / Hex & garde WCAG 2.1 :** réglez les curseurs Teinte/Saturation/Luminosité/Alpha, collez des codes hexadécimaux `#RRGGBB` / `#RRGGBBAA`, basculez entre une couleur unie et des rampes de seuil Normal→Avertissement→Critique, activez la garde de contraste automatique **WCAG 2.1 AA / AAA** et exportez/importez des packs de thème **RON** ou **JSON** validés (limités à `64 KiB`).

</details>

---

## Architecture

Pulse impose des frontières strictes entre crates à la compilation, afin que les collecteurs matériels et les modèles de configuration restent entièrement sans interface graphique, testables et isolés des boîtes à outils GUI :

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
> **Pourquoi zéro `wgpu` ?** Activer `wgpu` (Vulkan/Mesa) dans une applet de panneau Wayland à longue durée de vie ajoute généralement `~150–300 MiB` de RSS pour le pilote et le contexte, et réveille les GPU dédiés. Pulse obtient un rendu net grâce à la rastérisation logicielle `iced_tiny_skia`, ce qui maintient la mémoire fenêtre fermée sous `30 MiB` de RSS (`24.9 MiB` de PSS) et libère immédiatement, à chaque fermeture, la totalité du tampon SHM HiDPI de `10.27 MiB` de la fenêtre contextuelle.

---

## Budget de performances vérifié en conditions réelles

Toutes les mesures ci-dessous ont été relevées en direct dans Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` sur une **System76 Bonobo WS** (Intel Core Ultra 9 275HX 24 cœurs, GPU NVIDIA GeForce RTX 5090 Laptop avec le pilote `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). La méthodologie complète, l’inventaire des threads `/proc/<pid>/task/*/comm`, les tableaux d’appels système `strace -c`, la preuve d’absence de fuites sur 20 cycles et les commandes d’audit reproductibles sont documentés dans [`PERFORMANCE.md`](./PERFORMANCE.md).

| Mesure | Budget cible | Résultat mesuré en direct | Remarques |
| :--- | :--- | :--- | :--- |
| **Taille du binaire de publication** | Compact, zéro bibliothèque GPU | **`21.38 MiB`** (`22,417,632` B) | LTO complète, symboles retirés (incl. 11 langues Fluent / `14,289` clés & `DeviceCapabilities`, `+4.31%` par rapport à la référence à 1 langue ; `.deb` **`6.23 MiB`** / `6,537,296` B) ; `ldd` ne lie que `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Threads au repos, fenêtre fermée (sans GPU / RTD3)** | `<= 8` threads | **`8` threads** (`8` min / `8` max) | `TOKIO_WORKER_THREADS=1`, un seul thread OS `pulse-poller` ; `0` bibliothèque NVIDIA/CUDA mappée |
| **Threads au repos, fenêtre fermée (NVML actif en D0)** | Documenter l’écart exact | **`9` threads** | `+1` thread du pilote NVIDIA `cuda0000b00002d` lorsque le dGPU est maintenu en PCI D0 actif |
| **Zéro NVML pour GPU délesté faute d’espace** | Le GPU délesté ignore NVML | **`0 kB` NVML / `8` threads** | La dernière pastille GPU activée, délestée faute d’espace dans le panneau, mappe `0` fichier `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS au repos, fenêtre fermée (sans GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD ; glibc `M_ARENA_MAX=2` |
| **RSS au repos, fenêtre fermée (NVML actif en D0)** | Documenter l’écart exact | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | Écart de `+20.09 MiB` dû au pilote NVIDIA (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **CPU au repos, fenêtre fermée (120 s)** | `< 0.5%` d’un cœur | **`0.083%`** sans GPU / **`0.108%`** actif en D0 | **`-23.1%`** / **`-13.4%`** par rapport à la référence d’avant durcissement, à une cadence de relevé fenêtre fermée de `2 s` |
| **Hygiène `strace` en régime établi** | `0` `execve`, `0` boucle `timerfd` | **`0` `execve` de télémétrie**, **`0` `timerfd_settime`** | `48.19` appels système/s sans GPU (`888` `pread64` contre `10` `openat` en `62.7 s`) ; seulement **`2` `ioctl` NVML en `32.6 s`** (délai de 15 s de l’ADR 0003) |
| **Preuve d’absence de fuites sur 20 ouvertures/fermetures** | `0` fuite | **`0` fuite de thread, de SHM & de FD** (20/20) | `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, `114 → 83` FD instantanément à `+0.3 s` (`5/5` vérifiés sur `86c0533`) ; `~12.2 MiB` récupérés par fermeture |
| **CPU fenêtre contextuelle ouverte (440 px @ 200% HiDPI)** | Mesure honnête en direct | **`2.53%`** Aperçu (`1 Hz`, **`-11.8%`**) | En pause (`0 Hz`) : `1.00%` (`0.25%` UI) ; 7 onglets : **`0.58%–3.00%`** (**GPU `-31.6%`**, **Stockage `-46.4%`**, **Énergie `-30.1%`**) ; Paramètres : **`0.60%`** |
| **Tests de résistance P0 au débordement** | Zéro gel / plantage / panique | **Tous RÉUSSIS** | Les 5 préréglages + 8 modules en grande police (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` avec les Paramètres ouverts (`0` erreur de panneau/fenêtre), plus 25 changements de thème & récupération d’une configuration RON corrompue |

> [!NOTE]
> **Transparence sur les threads :** la pile D-Bus propre à Pulse (`zbus 6.6.0`) est strictement Tokio, sans aucune dépendance `async-io`/`blocking` ; l’unique paire de threads `async-io` + `blocking-1` appartient exclusivement à l’`a11y` de `libcosmic` en amont (`accesskit_unix@6c20249` → `zbus 5.19.0`). Consultez [`PERFORMANCE.md`](./PERFORMANCE.md) pour l’inventaire complet des threads.

### Comparaison honnête avec l’écosystème

Chacun des moniteurs ci-dessous vise un bureau ou une philosophie de conception différents. Voici une comparaison architecturale honnête de la place qu’occupe Pulse :

| Capacité | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Applets COSMIC légères** *(p. ex. `minimon`, basées sur `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Bureau cible** | Natif Pop!_OS COSMIC™ 26.04+ (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Panneau COSMIC™ (`libcosmic`) |
| **Rendu / init. GPU** | Rendu logiciel `tiny-skia` (fonctionnalité `wgpu` jamais activée) | Compositeur GNOME Shell (Clutter/Cogl) | Généralement `libcosmic` par défaut (init. `wgpu` / Vulkan) ou texte minimal |
| **Réglage des threads & du tas** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | S’exécute dans le processus JS de `gnome-shell` | Généralement le runtime Tokio par défaut, dimensionné selon les cœurs |
| **Collecte de télémétrie** | Rust à 3 niveaux adapté aux bus (`Hot` `OwnedFd`+`pread64` / `Warm` à la demande / `ColdPush` D-Bus) | GJS + `libgtop` + sondes CLI/sysfs périodiques | Généralement des instantanés via la crate `sysinfo` |
| **Zéro sous-processus de télémétrie** | Oui — strictement aucun shell ni outil CLI | Partiel (outils auxiliaires comme `nvidia-smi` / `sensors` pour certains backends) | Généralement oui (via `sysinfo`) |
| **Protection NVIDIA RTD3 D3cold** | Garde PCI `runtime_status` avant init. + délai d’inactivité de 15 s de l’ADR 0003 + libération sûre en D3cold | Relevé configurable / outil externe | Souvent absente, ou réveille le dGPU à chaque relevé |
| **Diagnostics approfondis & capteurs** | Aperçu Bento en verre dépoli de 440 px + 7 onglets (incl. `hwmon` complet, SMART, ZRAM/Zswap, Énergie) | Menus et graphiques GNOME riches | Barre supérieure compacte / résumé léger en fenêtre |
| **Thèmes & accessibilité** | Studio couleur RGBA/WCAG 2.1 à 3 niveaux intégré, 13 palettes, packs RON/JSON, `a11y` | Nombreux réglages de style GNOME | Hérite du thème / de l’accent COSMIC de base |
| **Posture de privilèges** | Strictement en lecture seule, zéro `sudo`/Polkit, zéro `X-HostWaylandDisplay`, Flatpak `--device=dri` | Extension GNOME Shell (dans le processus) | Variable selon l’applet |

---

## Installation & démarrage rapide

### 1. COSMIC Store / Flatpak (installation isolée)

Une fois publiée dans [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), recherchez **Pulse** dans le **COSMIC Store**, ou ajoutez le dépôt Flatpak COSMIC et installez-la depuis le terminal :

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Dans le bac à sable Flatpak, l’isolation des espaces de noms PID et de montage de Linux restreint la liste des processus `/proc/<pid>` et les montages de l’hôte. Pulse maintient un bac à sable strictement à privilèges minimaux (`--device=dri` uniquement, zéro `--filesystem=host` ou `--filesystem=/sys/*`) et affiche dans ces vues un discret raccourci **Ouvrir le Moniteur système** en un clic. Si vous souhaitez inspecter intégralement les processus et montages de l’hôte, sans bac à sable, directement dans Pulse, installez plutôt le paquet `.deb` natif ci-dessous.

### 2. Paquet `.deb` natif (télémétrie complète de l’hôte)

Téléchargez le dernier `.deb` et le fichier `SHA256SUMS` depuis les [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), vérifiez la somme de contrôle, puis installez :

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Ou compilez le `.deb` localement depuis les sources (nécessite [`cargo-deb`](https://github.com/kornelski/cargo-deb)) :

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Compilation depuis les sources & empaquetage hors ligne pour distributions

Installez Rust stable `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) et les en-têtes de compilation natifs de Pop!_OS :

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clonez le dépôt, compilez le binaire de publication avec LTO complète (`just`) et installez-le dans `~/.local` (par défaut) ou dans un préfixe personnalisé :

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

**Empaqueteurs de distributions (`rootdir` / `DESTDIR` & vendoring hors ligne) :**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Ajouter Pulse au panneau / dock COSMIC

1. Ouvrez **Paramètres COSMIC** → **Bureau** → **Panneau** (ou **Dock**).
2. Cliquez sur **Configurer les applets du panneau** → **Ajouter une applet**.
3. Sélectionnez **Pulse** et placez-la dans la section du panneau de votre choix (**Début**, **Centre** ou **Fin**).

---

## Langues prises en charge

Pulse est livrée avec **11 langues LTR complètes de la Wave 1** (**`14,289` clés Fluent validées au total ; `1,299` clés par langue**) embarquées via [`i18n-embed`](https://crates.io/crates/i18n-embed) et [Project Fluent](https://projectfluent.org/), accompagnées de métadonnées `.desktop` et AppStream `metainfo.xml` en 11 langues et d’une documentation traduite sous [`docs/i18n/`](../) :

| Code | Langue | Catalogue de l’interface | Documentation |
| :--- | :--- | :--- | :--- |
| `en` | Anglais *(référence canonique de repli)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Allemand (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Espagnol (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Français (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](./README.md) |
| `it` | Italien (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Japonais (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Coréen (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polonais (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Portugais — Brésil (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Russe (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Chinois simplifié (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Négociation automatique de la langue du bureau COSMIC :** associe proprement les étiquettes régionales du bureau (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) et ne charge en mémoire que la langue active plus le repli anglais (`+844 kB` de `RssAnon` mesurés en direct en `de_DE.UTF-8`).
- **Vérification stricte en CI (`just check-i18n`) :** impose une parité de 100 % des clés et variables sur les 11 langues, les pluriels slaves CLDR à 4 formes (`ru`, `pl`), les plafonds d’octets UTF-8 `PanelStr` (`<= 32` B) et `A11yStr` (`<= 64` B), la préservation des marques et les budgets de largeur de la fenêtre contextuelle de `440 px`.

---

## Garantie de lecture seule stricte & de moindre privilège

Pulse repose sur des frontières de sécurité vérifiables et imposées par la CI :

- **Télémétrie strictement en lecture seule :** lit uniquement `/proc`, `/sys`, `libnvidia-ml.so.1` (conditionné par RTD3) et des points de terminaison D-Bus en lecture seule. N’écrit jamais dans `/sys` ni dans les nœuds de contrôle du matériel.
- **Zéro élévation de privilèges :** ne demande jamais d’authentification `root`, `sudo`, `CAP_SYS_RAWIO` ou Polkit.
- **Zéro sous-processus de télémétrie :** n’invoque jamais de shell, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` ni `ps`.
- **Zéro `X-HostWaylandDisplay` :** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omet entièrement `X-HostWaylandDisplay`.
- **Bac à sable Flatpak minimal :** utilise uniquement `--device=dri` (jamais `--device=all`, `--filesystem=/sys/*` ni `--filesystem=host`), restreint `--share=network` strictement à la visibilité des NIC de l’hôte via `/proc/net/dev` (zéro socket sortant) et transmet les alertes via `org.freedesktop.portal.Notification`, sans permission.

Consultez [`SECURITY.md`](./SECURITY.md) pour le tableau d’audit complet des `finish-args` Flatpak, le modèle de menace et le SLA de signalement privé des vulnérabilités.

---

## Contribuer & développement

Les contributions sont les bienvenues ! Toutes les pull requests doivent respecter les règles d’originalité en salle blanche de Pulse, les en-têtes SPDX, les invariants architecturaux et le **Developer Certificate of Origin (`git commit -s`)**.

### Commandes de vérification rapide

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Frontières des crates de l’espace de travail

| Crate | Licence | Périmètre & dépendances autorisées |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Moteur de télémétrie Linux à 3 niveaux sans interface graphique (`Hot` / `Warm` / `ColdPush`, 8 domaines matériels, `RingBuffer`). **Zéro** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` ou `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Schéma versionné `cosmic-config` v1 (RON), thèmes RGBA/WCAG à 3 niveaux, `DeviceCapabilities` et `TopBarFitPlan`/`PollPlan`. **Uniquement** `cosmic-config` (`macro`), `serde`, `ron` et `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Binaire de l’applet de panneau COSMIC : `pulse-poller`, barre supérieure sans oscillation, Aperçu Bento en verre dépoli de 440 px, 7 onglets, Paramètres & Studio couleur, alertes via le portail et interface Fluent en 11 langues. |

### Ajouter un collecteur de capteur ou une traduction

- **Nouveau capteur / collecteur matériel :** implémentez un analyseur pur, testé unitairement et en lecture seule dans `crates/pulse-telemetry` (en choisissant le bon niveau `Hot`, `Warm` ou `ColdPush` et en vérifiant l’absence de sous-processus et d’écritures), exposez toute capacité via `pulse_config::DeviceCapabilities`, reliez la vue de l’interface à des clés `fl!()` et mesurez en direct avec `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Traduction nouvelle ou améliorée :** modifiez les catalogues Fluent dans `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (ou les miroirs de documentation dans `docs/i18n/<locale>/`), conservez les noms de marque tels quels et exécutez `just check-i18n && just test`.

### Index de la documentation

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Mise en place de l’environnement de développement, frontières des crates, invariants, guide de localisation et politique DCO
- [`SECURITY.md`](./SECURITY.md) — Modèle de menace, audit complet des `finish-args` Flatpak et signalement des vulnérabilités
- [`PERFORMANCE.md`](./PERFORMANCE.md) — Mesures en direct sur Pop!_OS 26.04, inventaire des threads, audit `strace` et preuve d’absence de fuites sur 20 cycles
- [`PUBLISHING.md`](./PUBLISHING.md) — Liste de contrôle de publication & de distribution (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Historique complet des versions

---

## Licences & attribution des marques

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** est distribuée sous la **GNU General Public License v3.0 uniquement (`GPL-3.0-only`)** — voir [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** et **`crates/pulse-config`** sont distribuées sous la **Mozilla Public License 2.0 (`MPL-2.0`)** — voir [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ est une marque de System76, Inc. Pulse (`cosmic-ext-applet-pulse`) est un projet communautaire indépendant, qui n’est ni affilié à System76, Inc. ni approuvé par celle-ci. Voir [`NOTICE`](../../../NOTICE).

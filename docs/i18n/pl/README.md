<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Ikona Pulse" />

# Pulse

**Monitor telemetrii sprzętu i czujników dla pulpitu COSMIC™**

*Stabilne wskaźniki górnego paska bez drgań · 440 px pulpit Bento w stylu Frosted Glass · 7 kart diagnostycznych · NVML bezpieczne dla RTD3 · Wyłącznie odczyt*

[![Wersja](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Licencja: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Platforma docelowa: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 języków · 14,289 kluczy](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#obsługiwane-języki)
[![Bez wgpu · Wyłącznie odczyt](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#ścisły-tryb-tylko-do-odczytu-i-zasada-najmniejszych-uprawnień)
[![Bezczynność 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | **Polski** | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Prezentacja](#prezentacja-wizualna) · [Dlaczego Pulse?](#dlaczego-pulse) · [Architektura](#architektura) · [Wydajność](#zweryfikowany-budżet-wydajności-na-żywo) · [Instalacja](#instalacja-i-szybki-start) · [Współtworzenie](#współtworzenie-i-rozwój)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, identyfikator aplikacji `io.github.fernandox7.CosmicExtAppletPulse`) to stworzony od podstaw metodą clean-room aplet panelu do monitorowania telemetrii sprzętu i czujników, działający wyłącznie w trybie odczytu, napisany natywnie w języku Rust dla **Pop!_OS COSMIC™ 26.04+** z użyciem `libcosmic` i `cosmic-config`.

Łączy **stabilny, w pełni konfigurowalny górny pasek bez drgań**, **440-pikselowy Przegląd Bento w stylu Frosted Glass**, **7 szczegółowych kart diagnostycznych**, **wbudowane Ustawienia i Studio kolorów** oraz **świadomy charakterystyki magistral, trójwarstwowy silnik telemetrii dla Linuksa** — zaprojektowany od podstaw tak, aby po zamknięciu pozostawał niemal niezauważalny (`0.083%` CPU w bezczynności, `29.16 MiB` RSS, `8` wątków), nigdy nie inicjalizując `wgpu`, nie uruchamiając podprocesów telemetrycznych ani nie wybudzając dedykowanego GPU uśpionego w stanie D3cold.

---

## Prezentacja wizualna

<table>
  <tr>
    <th width="50%">Ciemny motyw — Przegląd Bento w stylu Frosted Glass</th>
    <th width="50%">Jasny motyw — natywne dopasowanie do COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Przegląd Bento w stylu Frosted Glass w Pulse z ciemnym motywem COSMIC" />
      <br />
      <sub>Stabilne wskaźniki górnego paska na żywo, siatka 24 rdzeni CPU, karta wielu GPU, dwa wskaźniki obrotów wentylatorów, temperatury DDR5/NVMe, segmentowany wykres pierścieniowy RAM ze współczynnikiem ZRAM oraz przegląd pamięci masowej SMART.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Przegląd Bento w stylu Frosted Glass w Pulse z jasnym motywem COSMIC" />
      <br />
      <sub>Na bieżąco śledzi ustawienia COSMIC: motyw jasny, ciemny, wysoki kontrast, kolor akcentu oraz rozmycie Frosted Glass kompozytora za pośrednictwem natywnych powierzchni <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Diagnostyka wielu GPU i ochrona RTD3 D3cold</th>
    <th>Szczegóły czujników i wentylatorów</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Karta diagnostyczna wielu GPU w Pulse" />
      <br />
      <sub>Błyskawiczny przełącznik NVIDIA NVML + Intel/AMD DRM z podziałem VRAM, poborem mocy i limitem, taktowaniem, rozdzielonym PCIe TX/RX oraz ochroną uśpienia PCI D3cold, która nigdy nie wybudza GPU.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Karta diagnostyczna czujników i wentylatorów w Pulse" />
      <br />
      <sub>Półkoliste wskaźniki obrotów wentylatorów z przyciskiem „Przypnij do paska” jednym kliknięciem oraz pełne, pogrupowane drzewo Linux <code>hwmon</code> obejmujące wentylatory, rdzenie CPU, moduły DDR5 DIMM, dyski NVMe i Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Studio miejsca na górnym pasku</th>
    <th>Trójwarstwowe Studio kolorów RGBA / HSVA i WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Studio miejsca na górnym pasku w Pulse" />
      <br />
      <sub>Nieaktywny podgląd górnego paska na żywo, miernik budżetu pikseli w czasie rzeczywistym (<code>483 / 540 px · Mieści się</code>), 5 gotowych układów uwzględniających orientację panelu dostępnych jednym kliknięciem oraz edytor kolejności modułów z automatycznym ukrywaniem przy braku miejsca.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Trójwarstwowe Studio kolorów RGBA i WCAG 2.1 w Pulse" />
      <br />
      <sub>Natywne dla wyskakującego okna suwaki HSVA/RGBA, edytor HEX <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, plakietka kontrastu WCAG 2.1 na żywo (<code>AAA 7.1:1</code>), wybrane próbki kolorów i udostępniane pakiety motywów RON/JSON.</sub>
    </td>
  </tr>
</table>

---

## Dlaczego Pulse?

### Konfigurowalny górny pasek bez drgań i zarządzanie miejscem
- **Natywne panele poziome i pionowe:** Dynamicznie dobiera rozmiar ikon i odstępy za pomocą `suggested_size(bool)` i `suggested_padding(bool)` na górnych, dolnych, lewych i prawych panelach oraz dokach COSMIC.
- **Deterministyczne sloty o stałej szerokości:** `estimate_slot_width_px` rezerwuje stabilne poziome sloty, dzięki czemu zmieniające się na żywo wartości nigdy nie przesuwają sąsiednich apletów, a bramkowanie zmian przez `PanelRenderKey` pomija ponowne rysowanie w Wayland, gdy wyświetlany tekst i minimalne wykresy pozostają bez zmian.
- **Ochrona przed przepełnieniem dzięki kurczliwości:** Deklaruje `X-OverflowMinSize=1` i oblicza uporządkowany według priorytetów `TopBarFitPlan` (`fit_top_bar_to_budget_with_visibility`), płynnie ukrywając końcowe wskaźniki, gdy brakuje miejsca na panelu — i wyłączając powiązane z nimi kolektory, dzięki czemu ukryty z braku miejsca wskaźnik GPU mapuje **`0 kB`** NVML.

### 440-pikselowy Przegląd Bento w stylu Frosted Glass i dopasowanie do różnych urządzeń
- **Autentyczny efekt Frosted Glass COSMIC:** Otwiera się wyłącznie przez `Action::Surface(app_popup / destroy_popup)`, co zapewnia prawdziwe rozmycie kompozytora Wayland i przycinanie narożników `radius_m`, przy konsekwentnej szerokości `440 px`, aby dwukolumnowa siatka Bento i Studio kolorów nigdy nie były przycinane.
- **Dopasowanie do rzeczywistego sprzętu (`DeviceCapabilities`):** Automatycznie wyznacza możliwości sprzętu na podstawie migawek na żywo bez żadnych dodatkowych wywołań systemowych — sprawnie dopasowując się do stacji roboczych z wieloma GPU, laptopów hybrydowych, komputerów bez wentylatorów, płyt ARM64 i maszyn wirtualnych (z płynną obsługą `Zswap`, profili `Oszczędzanie energii`, `Ekran programowy`, grupowania słupków dla CPU z `>64` rdzeniami, kompaktowych 5-cyfrowych wskaźników obrotów wentylatorów oraz wskaźników nieobecnego sprzętu zajmujących `0 px`).

### Bezpieczna dla RTD3 obsługa wielu GPU i telemetria bez podprocesów
- **Nigdy nie wybudza uśpionych dGPU:** Sprawdza `/sys/bus/pci/devices/<bdf>/power/runtime_status` *przed* `Nvml::init()` i przed każdym zapytaniem, po 3 bezczynnych próbkach ogranicza odpytywanie GPU z obciążeniem `0%` do 15-sekundowego interwału zgodnie z ADR 0003, filtruje skoki poboru mocy po wybudzeniu i stosuje bezpieczne zwalnianie w stanie D3cold (`mem::forget`), dzięki czemu Pulse nigdy nie wybudza uśpionego GPU NVIDIA podczas odpytywania ani przy zamykaniu.
- **Zero podprocesów telemetrycznych:** Odczytuje `/proc`, `/sys`, bramkowane przez RTD3 `libnvidia-ml.so.1` oraz D-Bus przez `zbus 6` wyłącznie na Tokio bezpośrednio w bezpiecznym pamięciowo kodzie Rust — zero `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` ani wywołań powłoki.

### Alerty bez uprawnień, świadomość piaskownicy i 11 języków
- **Powiadomienia progowe przede wszystkim przez portal:** Ocenia wbudowane reguły dla CPU (użycie i temperatura), GPU (użycie i temperatura), RAM, przestrzeni wymiany, zapełnienia dysków i niskiego poziomu baterii — a także własne progi czujników `hwmon` (temperatury/wentylatory) — z histerezą i odstępami między powiadomieniami, wysyłając je przez niewymagający uprawnień `org.freedesktop.portal.Notification` (z natywnym przejściem na `org.freedesktop.Notifications`).
- **Przemyślana integracja z Flatpak:** Jednorazowo buforuje stan piaskownicy przez `OnceLock`, wyświetla czytelne komunikaty w stylu Frosted Glass w widokach ograniczonych przez piaskownicę (PID-y i punkty montowania hosta) oraz uruchamia `cosmic-monitor` (lub własne `system_monitor_command`, w Flatpak przez `flatpak-spawn --host`) z tokenami aktywacji XDG Wayland i obsługą procesów potomnych bez zombie przez `pidfd_open` + `AsyncFd`.

> [!TIP]
> Kliknij dowolną kartę podsumowania w siatce Bento **Przegląd**, aby przejść bezpośrednio do odpowiadającej jej szczegółowej karty diagnostycznej — lub skonfiguruj własne zachowanie po kliknięciu i widoczność poszczególnych wskaźników bezpośrednio w **Ustawienia → Pasek**.

<details>
<summary><strong>Poznaj wszystkie 7 szczegółowych kart diagnostycznych</strong></summary>

1. **CPU:** Przełączany wykres obszaru `60s` / `5m`, podział użycia na użytkownika/system/oczekiwanie we/wy, macierz słupków poszczególnych rdzeni (stacje robocze z `>64` rdzeniami są czytelnie grupowane w 64 słupki) z obsługą rzadkich/hybrydowych czujników `coretemp` i zastępczych czujników temperatury ARM64/platformy, regulator/EPP/częstotliwości `cpufreq`, średnie obciążenie oraz 5 procesów najbardziej obciążających CPU.
2. **GPU:** Przełącznik wielu GPU (NVIDIA NVML + Intel/AMD DRM), plakietka RTD3 `Uśpiony (D3)`, wykrywanie `Ekran programowy` (`simpledrm`, `virtio_gpu`, `vmwgfx`), taktowanie, pobór mocy i limit, VRAM/GTT, temperatury hotspot i pamięci, rozdzielona przepustowość `PCIe` TX/RX oraz opcjonalne użycie silników DRM przez `/proc/<pid>/fdinfo` dla procesów o tym samym UID.
3. **Czujniki:** Pasek najważniejszych wentylatorów z półkolistymi wskaźnikami obrotów (w tym telemetria docelowych obrotów i usterek), odczyty wypełnienia PWM, przełączniki **Przypnij do paska** dostępne jednym kliknięciem oraz pełne, pogrupowane drzewo układów Linux `hwmon` (`coretemp`, `acpi_fan`, moduły DDR5 DIMM `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` GPU).
4. **Dyski:** Dwuseryjne wykresy odczytu/zapisu dla każdego urządzenia, powiązanie `dm_name` LUKS/LVM/RAID z dyskami bazowymi, diagnostyka kondycji SMART NVMe/ATA przez `UDisks2` (`60 s` `TtlCache` z ręcznym odświeżaniem jednym kliknięciem) oraz paski zapełnienia lokalnych systemów plików (bez szumu zdalnych punktów montowania i dowiązań Flatpak).
5. **Pamięć:** Segmentowany wykres pierścieniowy RAM (używana/podręczna/wolna), historia `60s` / `5m`, współczynnik kompresji `ZRAM` i oszczędności, telemetria Linux `Zswap`/`Zswapped`, urządzenia wymiany na dysku oraz 5 procesów najbardziej obciążających RAM.
6. **Sieć:** Zbiorcze podsumowanie RX/TX fizycznych interfejsów, filtry interfejsów wirtualnych/kontenerowych i VPN/Tailscale, dwuseryjne wykresy dla każdej karty sieciowej, sumy bajtów od początku sesji i od uruchomienia, liczniki błędów i odrzuconych pakietów oraz warunkowe metadane Wi-Fi z `NetworkManager` (SSID, sygnał i wynegocjowana przepływność).
7. **Zasilanie (`Zasil.`):** Stan zasilania sieciowego, moc ładowania/rozładowywania dla jednej i dwóch baterii, pozostały czas, kondycja baterii i liczba cykli (z dokładnością Wh opartą na nominalnym `voltage_min_design`), progi ładowania w trybie tylko do odczytu, odczyt poboru mocy GPU oraz aktywny profil `system76-power` / `UPower.PowerProfiles` (`Wydajność`, `Zrównoważony`, `Oszczędzanie energii`) i tryb przełączanej grafiki na żywo.

</details>

<details>
<summary><strong>Poznaj 5 gotowych układów górnego paska dostępnych jednym kliknięciem</strong></summary>

Każdy układ jest dostrojony tak, aby swobodnie mieścić się w domyślnym limicie `<= 500 px` skrzydła panelu COSMIC:

| Układ | Domyślna szerokość | Zawarte moduły | Najlepszy do |
| :--- | :---: | :--- | :--- |
| **Minimalistyczny** | `123 px` | CPU % · Pamięć % *(Bez ramki)* | Ultrakompaktowych paneli i wąskich doków |
| **Wydajność Pro** *(domyślny)* | `483 px` | Wykres CPU + % + °C pakietu · GPU % + °C · Pasek pamięci + % · Sieć ↓/↑ | Stacji roboczych, gier i codziennej pracy |
| **Kontrola temp.** | `427 px` | CPU % + °C pakietu · GPU °C + W · Maks. obroty wentylatora · Dyski O/Z *(Osobny)* | Chłodzenia, temperatur i we/wy dysków |
| **Pasek zasilania** | `498 px` | CPU % + °C · GPU %/D3 · Pamięć % · Dyski O/Z · Sieć ↓/↑ · Bateria % + W *(Kompaktowy)* | Laptopów i stacji roboczych z pełną telemetrią |
| **Tylko mikropierścienie** | `146 px` | Pierścienie radialne dla CPU · GPU · Pamięci · Baterii *(Bateria ukrywa się automatycznie na komputerach stacjonarnych)* | Gęstych górnych pasków w stylu ikon |

</details>

<details>
<summary><strong>Poznaj trójwarstwowe Studio kolorów i wszystkie 13 wybranych palet</strong></summary>

Otwórz **Ustawienia → Kolory**, aby dostosować każdą warstwę wizualną bezpośrednio w 440-pikselowym wyskakującym oknie:

- **Warstwa 1 — 13 wybranych palet:** *Systemowa (akcent na żywo)*, *Morski i bursztyn*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Mapa cieplna*, *Monochromatyczna* oraz *Cyberpunkowy neon*.
- **Warstwa 2 — nadpisania dla modułów i elementów:** Niezależnie dostrajaj 9 elementów koloru i krycia wypełnienia (globalnie lub dla poszczególnych modułów) we wszystkich 8 domenach `ModuleId` (**CPU**, **GPU**, **Pamięć**, **Temperatura**, **Wentylator**, **Pamięć masowa**, **Sieć**, **Bateria**).
- **Warstwa 3 — Studio RGBA / HSVA / HEX i ochrona WCAG 2.1:** Reguluj suwaki odcienia/nasycenia/jasności/alfy, wklejaj kody HEX `#RRGGBB` / `#RRGGBBAA`, przełączaj między kolorem jednolitym a progowymi przejściami Normalny→Uwaga→Krytyczny, włącz automatyczną ochronę kontrastu **WCAG 2.1 AA / AAA** oraz eksportuj i importuj zweryfikowane pakiety motywów **RON** lub **JSON** (limit `64 KiB`).

</details>

---

## Architektura

Pulse wymusza ścisłe granice crate'ów na etapie kompilacji, dzięki czemu kolektory sprzętowe i modele konfiguracji pozostają w pełni bezinterfejsowe, testowalne i odizolowane od zestawów narzędzi GUI:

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
> **Dlaczego bez `wgpu`?** Włączenie `wgpu` z Vulkan/Mesa w długo działającym aplecie panelu Wayland zwykle dodaje `~150–300 MiB` rezydentnej pamięci RSS sterownika/kontekstu i wybudza dedykowane GPU. Pulse renderuje ostro dzięki programowej rasteryzacji `iced_tiny_skia`, utrzymując pamięć zamkniętego panelu poniżej `30 MiB` RSS (`24.9 MiB` PSS) i natychmiast zwalniając pełny bufor SHM wyskakującego okna HiDPI o rozmiarze `10.27 MiB` przy każdym zamknięciu.

---

## Zweryfikowany budżet wydajności na żywo

Wszystkie poniższe pomiary zarejestrowano na żywo w Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` na komputerze **System76 Bonobo WS** (Intel Core Ultra 9 275HX, 24 rdzenie, NVIDIA GeForce RTX 5090 Laptop GPU ze sterownikiem `595.104.02`, 3840×2400 przy 200% HiDPI, Linux `7.2.15`). Pełna metodologia, lista wątków z `/proc/<pid>/task/*/comm`, tabele wywołań systemowych `strace -c`, 20-krotny test wycieków i powtarzalne polecenia audytowe są udokumentowane w [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

| Miara | Budżet docelowy | Wynik zmierzony na żywo | Uwagi |
| :--- | :--- | :--- | :--- |
| **Rozmiar binarki release** | Kompaktowa, bez bibliotek GPU | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, z usuniętymi symbolami (w tym 11 języków Fluent / `14,289` kluczy i `DeviceCapabilities`, `+4.31%` względem wersji jednojęzycznej; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` linkuje wyłącznie `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Wątki w bezczynności po zamknięciu (bez GPU / RTD3)** | `<= 8` wątków | **`8` wątków** (`8` min / `8` maks.) | `TOKIO_WORKER_THREADS=1`, pojedynczy wątek systemowy `pulse-poller`; `0` zmapowanych bibliotek NVIDIA/CUDA |
| **Wątki w bezczynności po zamknięciu (NVML w aktywnym D0)** | Udokumentować dokładną różnicę | **`9` wątków** | `+1` wątek sterownika NVIDIA `cuda0000b00002d`, gdy dGPU jest utrzymywany w aktywnym stanie PCI D0 |
| **Ukryty z braku miejsca GPU bez NVML** | Ukryty GPU pomija NVML | **`0 kB` NVML / `8` wątków** | Końcowy włączony wskaźnik GPU ukryty z braku miejsca na panelu mapuje `0` plików `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS w bezczynności po zamknięciu (bez GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD; glibc `M_ARENA_MAX=2` |
| **RSS w bezczynności po zamknięciu (NVML w aktywnym D0)** | Udokumentować dokładną różnicę | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` różnicy od sterownika NVIDIA (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **CPU w bezczynności po zamknięciu (120 s)** | `< 0.5%` jednego rdzenia | **`0.083%`** bez GPU / **`0.108%`** aktywne D0 | **`-23.1%`** / **`-13.4%`** względem stanu sprzed utwardzenia przy interwale odpytywania `2 s` po zamknięciu |
| **Higiena `strace` w stanie ustalonym** | `0` `execve`, `0` pętli `timerfd` | **`0` telemetrycznych `execve`**, **`0` `timerfd_settime`** | `48.19` wywołań systemowych/s bez GPU (`888` `pread64` wobec `10` `openat` w ciągu `62.7 s`); tylko **`2` wywołania `ioctl` NVML w ciągu `32.6 s`** (15-sekundowy interwał ADR 0003) |
| **20-krotny test wycieków przy otwieraniu/zamykaniu okna** | `0` wycieków | **`0` wycieków wątków, SHM i FD** (20/20) | `9 ↔ 10 ↔ 9` wątków, `464 ↔ 10,976 ↔ 464 kB` SHM, natychmiastowy spadek `114 → 83` FD po `+0.3 s` (`5/5` zweryfikowano na `86c0533`); `~12.2 MiB` zwolnione przy każdym zamknięciu |
| **CPU przy otwartym oknie (440 px przy 200% HiDPI)** | Rzetelny pomiar na żywo | **`2.53%`** Przegląd (`1 Hz`, **`-11.8%`**) | Wstrzymano (`0 Hz`): `1.00%` (`0.25%` UI); 7 kart: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Dyski `-46.4%`**, **Zasilanie `-30.1%`**); Ustawienia: **`0.60%`** |
| **Testy przeciążeniowe przepełnienia i odporności P0** | Zero zawieszeń / awarii / paniki | **Wszystkie ZALICZONE** | Wszystkie 5 układów + 8 modułów przy dużej czcionce (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` przy otwartych Ustawieniach (`0` błędów panelu/okna), a także 25 zmian motywu i odzyskiwanie po uszkodzonym pliku RON |

> [!NOTE]
> **Przejrzystość wątków:** Własny stos D-Bus Pulse (`zbus 6.6.0`) działa wyłącznie na Tokio, bez żadnych zależności `async-io`/`blocking`; jedyne wątki `async-io` + `blocking-1` należą wyłącznie do modułu `a11y` w nadrzędnym `libcosmic` (`accesskit_unix@6c20249` → `zbus 5.19.0`). Pełną listę wątków znajdziesz w [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

### Rzetelne porównanie z ekosystemem

Każdy z poniższych monitorów jest przeznaczony dla innego pulpitu lub realizuje inną filozofię projektową. Oto rzetelne porównanie architektury pokazujące miejsce Pulse:

| Możliwość | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Lekkie aplety COSMIC** *(np. `minimon`, oparte na `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Docelowy pulpit** | Natywnie Pop!_OS COSMIC™ 26.04+ (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Panel COSMIC™ (`libcosmic`) |
| **Renderowanie / inicjalizacja GPU** | Renderowanie programowe `tiny-skia` (funkcja `wgpu` niewłączona) | Kompozytor GNOME Shell (Clutter/Cogl) | Zwykle domyślny `libcosmic` (inicjalizacja `wgpu` / Vulkan) lub minimalny tekst |
| **Strojenie wątków i sterty środowiska uruchomieniowego** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Działa w procesie JS `gnome-shell` | Zwykle domyślne środowisko Tokio skalowane do liczby rdzeni |
| **Zbieranie telemetrii** | Świadomy magistral trójwarstwowy kod Rust (`Hot` `OwnedFd`+`pread64` / `Warm` na żądanie / `ColdPush` D-Bus) | GJS + `libgtop` + okresowe sondowanie CLI/sysfs | Zwykle migawki z crate'a `sysinfo` |
| **Zero podprocesów telemetrycznych** | Tak — ściśle zero powłok i narzędzi CLI | Częściowo (narzędzia pomocnicze, takie jak `nvidia-smi` / `sensors`, w niektórych backendach) | Zwykle tak (przez `sysinfo`) |
| **Ochrona NVIDIA RTD3 D3cold** | Bramka PCI `runtime_status` przed inicjalizacją + 15-sekundowy interwał bezczynności ADR 0003 + bezpieczne zwalnianie w D3cold | Konfigurowalne odpytywanie / zewnętrzne narzędzie | Często brak lub wybudzanie dGPU przy odpytywaniu |
| **Szczegółowa diagnostyka i czujniki** | 440-pikselowy Przegląd Bento w stylu Frosted Glass + 7 kart (w tym pełny `hwmon`, SMART, ZRAM/Zswap, zasilanie) | Rozbudowane menu i wykresy GNOME | Kompaktowy górny pasek / lekkie okno z podsumowaniem |
| **Motywy i dostępność** | Wbudowane trójwarstwowe Studio kolorów RGBA/WCAG 2.1, 13 palet, pakiety RON/JSON, `a11y` | Rozbudowane ustawienia stylu GNOME | Dziedziczy podstawowy motyw / akcent COSMIC |
| **Model uprawnień** | Wyłącznie odczyt, zero `sudo`/Polkit, zero `X-HostWaylandDisplay`, Flatpak `--device=dri` | Rozszerzenie GNOME Shell (w procesie powłoki) | Zależy od apletu |

---

## Instalacja i szybki start

### 1. COSMIC Store / Flatpak (instalacja w piaskownicy)

Po opublikowaniu w [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak) wyszukaj **Pulse** w **COSMIC Store** albo dodaj zdalne repozytorium Flatpak COSMIC i zainstaluj aplet z terminala:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> W piaskownicy Flatpak izolacja przestrzeni nazw PID i punktów montowania w Linuksie ogranicza dostęp do list procesów hosta w `/proc/<pid>` oraz do punktów montowania hosta. Pulse utrzymuje piaskownicę ściśle zgodną z zasadą najmniejszych uprawnień (wyłącznie `--device=dri`, zero `--filesystem=host` czy `--filesystem=/sys/*`) i wyświetla w tych widokach dyskretny przycisk **Otwórz Monitor systemu**. Jeśli chcesz mieć pełny wgląd w procesy i punkty montowania hosta bez piaskownicy bezpośrednio w Pulse, zainstaluj poniższy natywny pakiet `.deb`.

### 2. Natywny pakiet `.deb` (pełna telemetria hosta)

Pobierz najnowszy plik `.deb` i `SHA256SUMS` z [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), zweryfikuj sumę kontrolną i zainstaluj:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Możesz też zbudować pakiet `.deb` lokalnie ze źródeł (wymaga [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Kompilacja ze źródeł i pakietowanie offline dla dystrybucji

Zainstaluj stabilny Rust `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) oraz natywne nagłówki do kompilacji w Pop!_OS:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Sklonuj repozytorium, zbuduj binarkę release z fat LTO (`just`) i zainstaluj ją w `~/.local` (domyślnie) lub we własnym prefiksie:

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

**Opiekunowie pakietów dystrybucji (`rootdir` / `DESTDIR` i vendoring offline):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Dodawanie Pulse do panelu / doku COSMIC

1. Otwórz **Ustawienia COSMIC** → **Pulpit** → **Panel** (lub **Dok**).
2. Kliknij **Konfiguruj aplety panelu** → **Dodaj aplet**.
3. Wybierz **Pulse** i umieść go w preferowanej sekcji panelu (**Początek**, **Środek** lub **Koniec**).

---

## Obsługiwane języki

Pulse zawiera **11 kompletnych języków LTR z fali Wave-1** (**łącznie `14,289` zweryfikowanych kluczy Fluent; `1,299` kluczy na język**) osadzonych za pomocą [`i18n-embed`](https://crates.io/crates/i18n-embed) i [Project Fluent](https://projectfluent.org/), a także metadane `.desktop` i AppStream `metainfo.xml` w 11 językach oraz przetłumaczoną dokumentację w [`docs/i18n/`](../):

| Kod | Język | Katalog UI | Dokumentacja |
| :--- | :--- | :--- | :--- |
| `en` | Angielski *(kanoniczny język zapasowy)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Niemiecki (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Hiszpański (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Francuski (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Włoski (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Japoński (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Koreański (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polski (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](./README.md) |
| `pt-BR` | Portugalski — Brazylia (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Rosyjski (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Chiński uproszczony (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Automatyczne negocjowanie języka pulpitu COSMIC:** Czytelnie mapuje regionalne znaczniki pulpitu (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) i ładuje do pamięci wyłącznie aktywny język oraz angielski jako zapasowy (`+844 kB` `RssAnon` zmierzone na żywo w `de_DE.UTF-8`).
- **Ścisła weryfikacja w CI (`just check-i18n`):** Wymusza 100% zgodności kluczy i zmiennych we wszystkich 11 językach, czteroformowe liczby mnogie CLDR dla języków słowiańskich (`ru`, `pl`), limity bajtów UTF-8 `PanelStr` (`<= 32` B) i `A11yStr` (`<= 64` B), zachowanie znaków towarowych oraz budżety szerokości wyskakującego okna `440 px`.

---

## Ścisły tryb tylko do odczytu i zasada najmniejszych uprawnień

Pulse zbudowano wokół weryfikowalnych granic bezpieczeństwa egzekwowanych w CI:

- **Telemetria wyłącznie do odczytu:** Odczytuje tylko `/proc`, `/sys`, bramkowane przez RTD3 `libnvidia-ml.so.1` oraz punkty końcowe D-Bus w trybie tylko do odczytu. Nigdy nie zapisuje do `/sys` ani do węzłów sterujących sprzętem.
- **Zero eskalacji uprawnień:** Nigdy nie żąda uprawnień `root`, `sudo`, `CAP_SYS_RAWIO` ani uwierzytelnienia Polkit.
- **Zero podprocesów telemetrycznych:** Nigdy nie wywołuje powłok, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` ani `ps`.
- **Zero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` całkowicie pomija `X-HostWaylandDisplay`.
- **Minimalna piaskownica Flatpak:** Używa wyłącznie `--device=dri` (nigdy `--device=all`, `--filesystem=/sys/*` ani `--filesystem=host`), ogranicza `--share=network` ściśle do widoczności kart sieciowych hosta w `/proc/net/dev` (zero gniazd wychodzących) i wysyła alerty przez niewymagający uprawnień `org.freedesktop.portal.Notification`.

Pełną tabelę audytu `finish-args` Flatpak, model zagrożeń i SLA prywatnego zgłaszania podatności znajdziesz w [`SECURITY.md`](./SECURITY.md).

---

## Współtworzenie i rozwój

Wkład w projekt jest mile widziany! Wszystkie pull requesty muszą przestrzegać zasad oryginalności clean-room Pulse, nagłówków SPDX, niezmienników architektury oraz **Developer Certificate of Origin (`git commit -s`)**.

### Polecenia weryfikacyjne na szybki start

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Granice crate'ów w przestrzeni roboczej

| Crate | Licencja | Zakres i dozwolone zależności |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Bezinterfejsowy, trójwarstwowy silnik telemetrii dla Linuksa (`Hot` / `Warm` / `ColdPush`, 8 domen sprzętowych, `RingBuffer`). **Zero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` czy `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Wersjonowany schemat `cosmic-config` v1 (RON), trójwarstwowe motywy RGBA/WCAG, `DeviceCapabilities` oraz `TopBarFitPlan`/`PollPlan`. **Wyłącznie** `cosmic-config` (`macro`), `serde`, `ron` i `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Binarka apletu panelu COSMIC: `pulse-poller`, górny pasek bez drgań, 440-pikselowy Przegląd Bento w stylu Frosted Glass, 7 kart, Ustawienia i Studio kolorów, alerty przez portal oraz interfejs Fluent w 11 językach. |

### Dodawanie kolektora czujnika lub tłumaczenia

- **Nowy czujnik sprzętowy / kolektor:** Zaimplementuj czysty, pokryty testami jednostkowymi parser tylko do odczytu w `crates/pulse-telemetry` (wybierając właściwą warstwę `Hot`, `Warm` lub `ColdPush` i weryfikując brak podprocesów i zapisów), udostępnij ewentualną flagę możliwości przez `pulse_config::DeviceCapabilities`, podłącz widok UI z kluczami `fl!()` i wykonaj pomiary na żywo za pomocą `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Nowe lub ulepszone tłumaczenie:** Edytuj katalogi Fluent w `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (lub kopie dokumentacji w `docs/i18n/<locale>/`), zachowaj nazwy marek i znaki towarowe dosłownie i uruchom `just check-i18n && just test`.

### Indeks dokumentacji

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Konfiguracja środowiska programistycznego, granice crate'ów, niezmienniki, przewodnik lokalizacji i zasady DCO
- [`SECURITY.md`](./SECURITY.md) — Model zagrożeń, pełny audyt `finish-args` Flatpak i zgłaszanie podatności
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Testy porównawcze na żywo w Pop!_OS 26.04, lista wątków, audyt `strace` i 20-krotny test wycieków
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — Lista kontrolna wydania i dystrybucji (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Pełna historia wydań

---

## Licencje i znaki towarowe

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** jest objęty licencją **GNU General Public License v3.0 only (`GPL-3.0-only`)** — zobacz [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** i **`crates/pulse-config`** są objęte licencją **Mozilla Public License 2.0 (`MPL-2.0`)** — zobacz [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ jest znakiem towarowym firmy System76, Inc. Pulse (`cosmic-ext-applet-pulse`) jest niezależnym projektem społeczności i nie jest powiązany z firmą System76, Inc. ani przez nią wspierany. Zobacz [`NOTICE`](../../../NOTICE).

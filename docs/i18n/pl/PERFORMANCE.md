<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — audyt wydajności i utwardzania przed wydaniem

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <strong>Polski</strong> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Niniejszy dokument rejestruje produkcyjny audyt wydajności, wywołań systemowych, wycieków pamięci i wątków oraz odporności na żywo w Pop!_OS COSMIC 26.04 dla **Pulse v0.1.0** (`cosmic-ext-applet-pulse`). Każda poniższa liczba została zmierzona empirycznie na rzeczywistym sprzęcie wewnątrz `cosmic-panel`; nic nie jest szacowane ani ekstrapolowane.

---

## 1. Sprzęt testowy, system operacyjny i środowisko kompilacji

| Element | Zweryfikowana wartość |
| :--- | :--- |
| **System** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 rdzenie / 24 wątki) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, sterownik `595.104.02`, PCI runtime PM `active` / `control=on`) |
| **Pamięć** | 188 GiB DDR5 RAM + 91 GiB przestrzeni wymiany / ZRAM (`zram0`) |
| **Wyświetlacz** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **skala HiDPI 200%**) |
| **System i jądro** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Panel** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Zestaw narzędzi** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Przypięcia GUI / runtime** | `libcosmic 1.0.0` i `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (programowy renderer `tiny-skia`, zero `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (wyłącznie Tokio), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Ochrona alokatora / runtime** | `mallopt(M_ARENA_MAX, 2)` przy starcie, `malloc_trim(0)` przy zamykaniu wyskakującego okna, `TOKIO_WORKER_THREADS=1` |

### Audyt binarki release (`cargo build --release -p cosmic-ext-applet-pulse`)

Zbudowano z profilem przestrzeni roboczej `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` na x86_64).

| Miara | Wersja bazowa przed utwardzeniem (`99d013f`) | Finalne wydanie (`86c0533`) | Różnica |
| :--- | :--- | :--- | :--- |
| **Rozmiar na dysku (stripped, z Fluent i18n)** | `21,453,792` B (`20.46 MiB`, 1,268 kluczy) | **`21,491,552` B (`20.50 MiB`, 1,276 kluczy)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, w tym `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Format binarki (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Identyczny |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **Natywny `.deb` (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Zweryfikowano (`dpkg-deb -I/-c`) |
| **Dynamiczne biblioteki współdzielone (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**zero** `libvulkan`, **zero** `libEGL`/`libGL`, **zero** twardo linkowanego `libnvidia-ml`) | Zero nowych zależności |

> **Uwaga dotycząca rozmiaru binarki:** Pomimo dodania pełnego silnika budżetu miejsca na panelu (`pulse_config::budget`), interfejsu Studia miejsca na górnym pasku (plakietek `Ukryty — brak miejsca`, miernika budżetu na żywo, kart szerokości gotowych układów), skwantowanej selektywnej inwalidacji `TabChartCaches`, natychmiastowego zwalniania deskryptorów rdzeni w trybie `PackageOnly` (`86c0533`) oraz 8 nowych kluczy Fluent, wspólne prymitywy stylów (`widgets/primitives.rs`), ujednolicone wywoływanie `ChartProgram` oraz `.sort_unstable_by` ograniczyły przyrost netto binarki release do **`+36.9 KiB` (`+0.18%`)**. Pełne poniższe pomiary na żywo (bezczynność/`strace`/20×/otwarte wyskakujące okno) zarejestrowano na rewizji `5e87307`, a natychmiastowy spadek FD `114 → 83` po zamknięciu sprawdzono wyrywkowo w 5 cyklach na żywo bezpośrednio na `86c0533`. Późniejszy narzut wydania po internacjonalizacji Wave-1 w 11 językach i dodaniu `DeviceCapabilities` (binarka `22,417,632` B / `21.38 MiB`, `.deb` `6,537,296` B / `6.23 MiB`, `14,289` zweryfikowanych kluczy / `1,299` na język) oraz audyt bezczynności na żywo w `de_DE.UTF-8` opisano w [sekcji 9](#9-narzut-wydania-po-internacjonalizacji-w-11-językach-i-dodaniu-devicecapabilities).

---

## 2. Podsumowanie — budżety docelowe a wyniki zmierzone na żywo (`5e87307`)

| Kategoria audytu | Budżet docelowy | Wynik zmierzony na żywo (`5e87307`) | Status |
| :--- | :--- | :--- | :---: |
| **Wątki w bezczynności po zamknięciu (bez GPU / RTD3)** | `<= 8` wątków (`TOKIO_WORKER_THREADS=1`) | **`8` wątków** (`8` min / `8` maks. w ciągu 120 s) | ZALICZONE |
| **Wątki w bezczynności po zamknięciu (NVML w aktywnym D0)** | Udokumentować dokładną różnicę dla aktywnego D0 | **`9` wątków** (`+1` wątek sterownika NVIDIA `cuda0000b00002d`) | ZALICZONE |
| **RSS w bezczynności po zamknięciu (bez GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FD) | ZALICZONE |
| **RSS w bezczynności po zamknięciu (NVML w aktywnym D0)** | Udokumentować dokładną różnicę dla aktywnego D0 | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` narzutu sterownika NVIDIA; `464 kB` Shmem; `74` FD) | ZALICZONE |
| **Dowód braku NVML dla GPU ukrytego z braku miejsca** | Włączony, ale ukryty wskaźnik GPU ładuje `0 kB` NVML | **`0` mapowań `.so` NVIDIA/CUDA (`0 kB`)**, **`8` wątków**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FD | ZALICZONE |
| **CPU w bezczynności po zamknięciu (120 s, bez GPU)** | `< 0.5%` jednego rdzenia | **`0.0833%`** jednego rdzenia (`10` taktów w ciągu `120.001 s` — **`-23.1%`** wobec bazowego `0.1083%`) | ZALICZONE |
| **CPU w bezczynności po zamknięciu (120 s, NVML w aktywnym D0)** | `< 0.5%` jednego rdzenia | **`0.1083%`** jednego rdzenia (`13` taktów w ciągu `120.001 s` — **`-13.4%`** wobec bazowego `0.1250%`) | ZALICZONE |
| **Polityka wątków `zbus 6`** | Zero wątków `async-io` / `blocking` z `zbus 6` | **Zweryfikowano przez `Cargo.lock` + `strace`**: `zbus 6.6.0` używa wyłącznie Tokio; jedyna para `async-io` + `blocking-1` należy do nadrzędnego `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | ZALICZONE |
| **Wywołania `execve` podprocesów telemetrycznych** | `0` podprocesów telemetrycznych w `strace` | **`0`** w stanie ustalonym `62.67 s` przypadku A i `32.64 s` przypadku B (`0` podprocesów telemetrycznych w całym czasie życia procesu) | ZALICZONE |
| **Pętle przerysowywania `timerfd` wysokiej częstotliwości** | Zero pętli `timerfd` co 10–30 ms | **`0`** wywołań `timerfd_settime` w stanie ustalonym `62.67 s` przypadku A i `32.64 s` przypadku B | ZALICZONE |
| **20-krotny test wycieków przy otwieraniu/zamykaniu okna** | `0` wycieków wątków/SHM/FD; natychmiastowy spadek FD i `malloc_trim(0)` | **Zweryfikowano 20/20 (`5e87307`) + kontrola wyrywkowa 5/5 natychmiastowego spadku FD (`86c0533`)**: `9 ↔ 10 ↔ 9` wątków, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FD natychmiast po `+0.3 s`** (`0` przejściowych migawek `107`), `~12.2 MiB` zwolnione przy każdym zamknięciu | ZALICZONE |
| **CPU przy otwartym oknie (440 px przy 200% HiDPI)** | Rzetelny pomiar na żywo we wszystkich widokach | **`2.53%`** Przegląd (`-11.8%` wobec `2.87%`), **`1.00%`** Wstrzymano (`0.25%` UI), **`0.58%–3.00%`** na 7 kartach (**GPU `-31.6%`**, **Dyski `-46.4%`**, **Zasilanie `-30.1%`**, **Pamięć `-13.0%`**), **`0.60%`** Ustawienia | ZALICZONE |
| **Test przeciążeniowy przepełnienia i zmiany orientacji panelu P0** | Zero zawieszeń `cosmic-panel`, awarii ani błędów wyskakującego okna | **100% ZALICZONE**: wszystkie 5 gotowych układów + 8 modułów z dużą czcionką (`1,511/540 px · ukryte: 6`) + `Top→Left→Bottom→Right→Top` przy otwartych Ustawieniach; niezmieniony PID panelu `3710690`, `0` błędów okna w logach | ZALICZONE |
| **Obciążenie: szybkie zmiany motywu / orientacji / uszkodzony RON** | Zero awarii, zero paniki, zero wycieków wątków/FD | **Wszystkie ZALICZONE**: 25 przełączeń motywu COSMIC, 8 przełączeń orientacji panelu, odzyskiwanie po uszkodzonym pliku RON przy zimnym starcie i przeładowaniu na żywo | ZALICZONE |

---

## 3. 120-sekundowy audyt bezczynności przy zamkniętym panelu

W działającym `cosmic-panel` zarejestrowano dwa czyste 120-sekundowe okna bezczynności przy domyślnym interwale odpytywania po zamknięciu `2000 ms` (`closed_poll_ms = 2000`) i zerowej syntetycznej aktywności myszy lub klawiatury:

- **Przypadek A (górny pasek bez GPU):** `PerformancePro` z aktywnymi wskaźnikami CPU (wykres + temperatura pakietu), Pamięci (% + pasek) i Sieci — pominięto wskaźnik GPU, dzięki czemu `PollMask` wyklucza `GPU_NVML`, a `libnvidia-ml.so.1` nigdy nie jest otwierana przez `dlopen`. Reprezentuje systemy bez aktywnego dedykowanego GPU NVIDIA lub laptopy hybrydowe z dGPU uśpionym w PCI D3cold.
- **Przypadek B (GPU NVIDIA w aktywnym stanie D0):** Domyślna konfiguracja fabryczna `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Pamięć + Sieć) na Bonobo WS z kartą RTX 5090 Laptop GPU utrzymywaną w aktywnym stanie PCI D0 (`runtime_status = active`).

### Porównanie pamięci, wątków, FD i 120 s CPU (`5e87307`)

| Miara | Przypadek A: bez GPU (`PID 3885161`) | Przypadek B: aktywne D0 NVML (`PID 3886162`) | Różnica aktywnego D0 NVML | Bazowa przed utwardzeniem (przypadek A / przypadek B) |
| :--- | :---: | :---: | :---: | :---: |
| **Czas trwania audytu** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **120 s CPU w bezczynności (1 rdzeń)** | **`0.0833%`** (`10` taktów: `5u` + `5s`) | **`0.1083%`** (`13` taktów: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Przełączenia kontekstu głównego wątku / s** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(wcześniejszy wynik bazowy sumował wszystkie wątki: `10.86` / `11.22 /s`)* |
| **VmRSS (start → koniec)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (prywatna sterta / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (współdzielony kod / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (szerszy wskaźnik GPU) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Wątki (min / maks. / koniec)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Otwarte deskryptory plików (min / maks. / koniec)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **Zmapowane `.so` NVIDIA/CUDA (`smaps`)** | `0 kB` (`0` mapowań) | `5,628 kB` RSS plików (`11` mapowań: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | Dokładny koszt sterownika | Identyczny |

### Dowód braku NVML dla GPU ukrytego z braku miejsca (`PID 3884294`)

Aby zweryfikować, że `pulse_config::TopBarConfig::required_poll_plan_for_fit` wyklucza `PollMask::GPU_NVML`, ilekroć **włączony** końcowy wskaźnik GPU zostaje ukryty z braku miejsca na zamkniętym panelu, uruchomiono Pulse od zera z 5-modułowym układem przy czcionce `Large` (`CPU | Pamięć | Sieć | Pamięć masowa | GPU`, gdzie `CPU` i `Pamięć` zajmują limit `540 px` panelu, a włączony wskaźnik `GPU` jest ukryty z braku miejsca):

| Miara | Zmierzony wynik (`PID 3884294`, ustabilizowany po 6 zamkniętych taktach) | Werdykt |
| :--- | :--- | :---: |
| **Mapowania NVIDIA / CUDA / NVML w `/proc/<pid>/smaps`** | **`0` mapowań (`0 kB` rozmiaru wirtualnego, `0 kB` RSS)** | **ZALICZONE — zero `dlopen` NVML** |
| **Wątki** | **`8`** (nie utworzono wątku roboczego `cuda0000b00002d`) | **ZALICZONE** |
| **VmRSS / PSS / RssShmem / Otwarte FD** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FD | **ZALICZONE** |

> **Dlaczego aktywne NVML w stanie D0 dodaje ~20 MiB RSS:** Nawet gdy sam Pulse nie alokuje żadnych buforów GPU, biblioteka NVIDIA `libnvidia-ml.so.595.104.02` wczytuje `libcuda.so.595.104.02`, która mapuje `5.50 MiB` współdzielonego kodu oraz `~16 MiB` prywatnego obszaru `.bss`/sterty sterownika i uruchamia jeden wątek zdarzeń `cuda0000b00002d`. Gdy wskaźnik GPU jest wyłączony, ukryty z braku miejsca na panelu albo wszystkie GPU NVIDIA są uśpione w PCI D3cold (`rtd3_sleep_guard = true`), Pulse całkowicie pomija `Nvml::init()` — nie mapuje żadnych bibliotek NVIDIA, a zamknięty proces w bezczynności utrzymuje się na poziomie **`8` wątków / `28.4–29.2 MiB` RSS (`24.1–24.9 MiB` PSS)**.
>
> **Rzetelna uwaga o RSS względem wersji sprzed i18n:** W porównaniu z wersją bazową sprzed i18n (`27.38 MiB` w przypadku A / `47.45 MiB` w przypadku B) RSS po zimnym starcie przy zamkniętym oknie wzrósł o `~1.8 MiB` (`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) za sprawą osadzonego pakietu lokalizacji Fluent z 1,276 kluczami oraz stanu budżetu miejsca i selektywnego buforowania, podczas gdy **120-sekundowe użycie CPU w bezczynności po zamknięciu spadło o `-23.1%` (przypadek A) i `-13.4%` (przypadek B)**, a zajętość Wayland SHM po zamknięciu spadła o **`-16` do `-24 kB`**.

---

## 4. Pełny wykaz wątków z `/proc/<pid>/task/*/comm`

Zweryfikowano za pomocą `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, śladu startowego `strace -f` (`clone3`/`prctl(PR_SET_NAME)`) oraz grafu zależności `Cargo.lock`:

| # | `comm` wątku | `wchan` (bezczynność) | Przypadek A (120 s CPU) | Przypadek B (120 s CPU) | Dokładne pochodzenie i rola |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` taktów) | `0.075%` (`9` taktów) | Główna pętla zdarzeń UI `winit`/`iced`/`tiny-skia` i Wayland |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Pojedynczy wątek roboczy Tokio (`TOKIO_WORKER_THREADS=1`); obsługuje obserwatora `cosmic-config` i leniwe `zbus 6.6.0` warstwy zimnej |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Wątek protokołu Wayland `cosmic_panel_applet` z `libcosmic` / `sctk` `calloop` (zweryfikowany w `strace` przy odbieraniu zdarzeń rejestru `cosmic_panel_applet`) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Wątek data-device Wayland `smithay-clipboard 0.8.0` uruchamiany przez `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` takty) | `0.042%` (`5` taktów) | Jedyny dedykowany wątek systemowy telemetrii Pulse (czysto śpi w `mpsc::recv_timeout` między odpytaniami; zero dodatkowych wątków timerów) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Nadrzędny wątek adaptera AT-SPI2 `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) monitorujący `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Wątek puli `blocking` z nadrzędnego `zbus 5.19.0`, uruchamiany wyłącznie przez #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` taktów) | `0.000%` (`0` taktów) | Wątek reaktora `async-io` z nadrzędnego `zbus 5.19.0`, uruchamiany wyłącznie przez #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(nieobecny)* | `0.000%` (`0` taktów) | **Tylko aktywne D0 NVIDIA:** wewnętrzny wątek zdarzeń sterownika `libcuda.so.595.104.02` dla magistrali PCI `0000:02` |
| 10 | `tokio-rt-worker` *(przejściowy, tylko przy otwartym oknie)* | `ep_poll` | *(nieobecny)* | *(nieobecny)* | **Tylko przy otwartym oknie:** wątek obsługi Wayland `activation_token_subscription` z `libcosmic` (dziedziczy nazwę `comm` `tokio-rt-worker` po `std::thread::spawn` z Tokio); kończy się czysto po `token_tx = None` przy każdym zamknięciu wyskakującego okna |

### Weryfikacja `zbus 6` wyłącznie z Tokio (`Cargo.lock`)

Bezpośrednia inspekcja `Cargo.lock` potwierdza, że własny stos D-Bus Pulse ma **zero** zależności `async-io` lub `blocking`:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (zależy WYŁĄCZNIE od `zbus_macros`, `zbus_utils`; działa wyłącznie na pojedynczym wątku roboczym Tokio Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (zależy od `async-io` + `blocking`). Ta nadrzędna zależność `a11y` z `libcosmic` jest jedynym źródłem wątków #6–#8.

### Weryfikacja trwałych `OwnedFd` warstwy gorącej (przypadek A, `55` FD)

Inspekcja `/proc/3885161/fd` podczas przypadku A potwierdza **zero** trwałych deskryptorów plików na wolnych magistralach `hwmon` (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- Trwałe `OwnedFd` warstwy gorącej z `/proc` i `/sys`: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — wyłącznie pojedynczy czujnik pakietu), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` oraz węzły `{operstate,carrier}` dla poszczególnych kart sieciowych.
- Deskryptory środowiska uruchomieniowego: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (wszystkie rozbrojone), `3` `pipe`, `5` SHM/memfd.

---

## 5. Audyt wywołań systemowych `strace` w stanie ustalonym

Ponieważ Pop!_OS jest dostarczany z `kernel.yama.ptrace_scope = 1`, polecenie `strace -f -ttt -T` uruchomiono jako bezpośredniego rodzica `cosmic-ext-applet-pulse` wewnątrz `cosmic-panel` (w 100% zgodne z YAMA bez `sudo`, z zachowaniem dziedziczonego deskryptora `WAYLAND_SOCKET`) w osobnych przebiegach, oddzielnych od nieśledzonych 120-sekundowych pomiarów CPU. Wykluczono pierwsze `15.0 s` rozruchu i wstępnego ładowania, aby wyizolować rzeczywistą aktywność zamkniętego panelu w stanie ustalonym.

### Przypadek A — bezczynność po zamknięciu bez GPU (okno stanu ustalonego `62.67 s`: `t = 15.0 s .. 77.67 s`)

- **Łączna liczba wywołań systemowych:** `3,020` wywołań w `62.67 s` = **`48.19 wywołań/s`** we wszystkich 8 wątkach (wobec `48.45/s` przed utwardzeniem)
- **`execve` / `execveat` w stanie ustalonym:** **`0`** (zero podprocesów telemetrycznych w całym czasie życia; jedyne startowe `execve` to nadrzędne wyszukiwania czcionek/portalu z `winit-wayland`/`sctk-adwaita`: `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` w stanie ustalonym:** **`0`**
- **`ioctl` NVML w stanie ustalonym:** **`0`** (`0` otwartych FD `/dev/nvidia*`)

| Wywołanie systemowe | Wywołania (`62.67 s`) | Wywołania / s | Rola |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Odczyty telemetrii warstwy gorącej przez trwałe `OwnedFd` |
| `futex` | 724 | 11.55 | Uśpienie `mpsc::recv_timeout(2s)` wątku `pulse-poller` + przekazania muteksów |
| `read` | 313 | 4.99 | Wybudzenia eventfd/potoków (nieblokujące opróżnianie `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | Uzbrajanie pętli zdarzeń `calloop` / `winit` |
| `epoll_pwait` | 251 | 4.01 | Oczekiwanie w bezczynności głównego UI + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Powiadomienia wybudzające przez eventfd |
| `epoll_wait` | 140 | 2.23 | Oczekiwanie w bezczynności wątku roboczego Tokio + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Odczyty z gniazda Wayland |
| `brk` | 60 | 0.96 | Drobne korekty sterty glibc (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Dokładne zatwierdzenia klatek Wayland zamkniętego panelu co 2.0 s (`31` w `62.67 s`)** |
| `madvise` | 18 | 0.29 | Odzyskiwanie stron sterty |
| `openat` | 10 | 0.16 | **Odczyt `/sys/class/net/<nic>/speed` warstwy ciepłej raz na `6.0 s`** |
| `close` | 10 | 0.16 | Odpowiadające zamknięcie dla sprawdzenia prędkości karty sieciowej warstwy ciepłej |
| `mprotect` | 2 | 0.03 | Aktualizacje ochrony stron alokatora |

### Przypadek B — bezczynność po zamknięciu z aktywnym NVML w D0 (okno stanu ustalonego `32.64 s`: `t = 15.0 s .. 47.64 s`)

- **Łączna liczba wywołań systemowych:** `1,849` wywołań w `32.64 s` = **`56.64 wywołań/s`** we wszystkich 9 wątkach (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` w stanie ustalonym:** **`0`** | **`timerfd_settime` w stanie ustalonym:** **`0`**
- **Częstotliwość `ioctl` NVML (dowód ADR 0003):** **`2` wywołania w `32.64 s` (`0.061 /s`)** — empiryczne potwierdzenie, że po `3` kolejnych próbkach użycia GPU `0%` **15-sekundowy interwał bezczynności ADR 0003** spowalnia zapytania NVML w aktywnym D0 z raz na `2 s` do raz na `15 s`, dzięki czemu zarządzanie energią PCI runtime PM w jądrze może bez przeszkód przejść do D3cold.

---

## 6. 20-krotny test wycieków przy otwieraniu i zamykaniu wyskakującego okna

### Metodologia

Przeprowadzono na żywo na świeżej instancji Pulse z domyślną konfiguracją w rewizji `5e87307` (`PID 3886162`, włączony RTX 5090 w aktywnym D0) z użyciem `/dev/uinput` (wirtualny wskaźnik bezwzględny `python3-evdev` w ramach standardowych uprawnień ACL sesji, zero root/`sudo`), wysyłając prawdziwe kliknięcia wskaźnika Wayland przez `cosmic-comp` → `cosmic-panel`, a następnie wykonano 5-cyklową kontrolę wyrywkową natychmiastowego spadku FD na finalnym `86c0533` (`PID 3917621`):
1. Przesunięcie kursora na neutralne współrzędne i kliknięcie wskaźnika CPU Pulse na górnym panelu, aby otworzyć `440 px` wyskakujące okno Bento w stylu Frosted Glass.
2. Maszynowa weryfikacja stanu otwartego (`RssShmem > 4,000 kB` i `Threads >= 10`), próbkowanie stanu otwartego (`+1.5 s`) oraz zapis `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Kliknięcie przycisku Zamknij (`×`) w nagłówku wyskakującego okna.
4. Maszynowa weryfikacja stanu zamkniętego (`RssShmem < 1,000 kB` i `Threads == 9`), próbkowanie natychmiast po zamknięciu (`+0.3 s` dla `malloc_trim(0)`, zakończenia wątku Wayland i spadku FD) oraz po ustabilizowaniu (`+1.5 s`), z zapisem `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Powtórzenie przez **20 kolejnych cykli** (zweryfikowano `20/20` otwarć i `20/20` zamknięć), a następnie ustabilizowanie przez `+5.0 s` w stanie zamkniętym.

### Tabela testu wycieków (`PID 3886162`, po utwardzeniu `5e87307`)

| Punkt kontrolny | VmRSS | RssAnon | RssShmem | PSS | Wątki | Otwarte FD (+0.3 s → +1.5 s) | Uwagi |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Stan bazowy (0 otwarć, zamknięte)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Zimny stan zamknięty przed otwarciem okna |
| **Cykl 1 — otwarte** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` wątek tokenów, `+10.27 MiB` SHM 2× HiDPI, leniwe `zbus 6` + FD `AllCores` |
| **Cykl 1 — zamknięte** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | Odzyskano `-12,292 kB` przez `malloc_trim(0)` + zwolnienie SHM; `+9` jednorazowych leniwych FD `zbus 6` / warstwy ciepłej |
| **Cykl 5 — otwarte** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Identyczne `10` wątków, `10,976 kB` SHM, `114` FD |
| **Cykl 5 — zamknięte** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` różnicy wątków/SHM/FD względem cyklu 1 |
| **Cykl 10 — otwarte** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Identyczne `10` wątków, `10,976 kB` SHM, `114` FD |
| **Cykl 10 — zamknięte** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Wypłaszczający się wzrost RSS (`+128 kB` w ciągu 5 cykli) |
| **Cykl 15 — otwarte** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Identyczne `10` wątków, `10,976 kB` SHM, `114` FD |
| **Cykl 15 — zamknięte** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Zaledwie `+32 kB` w cyklach 10–15 |
| **Cykl 20 — otwarte** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Identyczne `10` wątków, `10,976 kB` SHM, `114` FD |
| **Cykl 20 — zamknięte** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` wycieku wątków, `0 kB` wycieku SHM, `0` wycieku FD we wszystkich 20 cyklach** |
| **Ustabilizowane po 20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **Zweryfikowano 20/20 cykli; `+552 kB` łącznie od cyklu 1 do 20 (`-88 kB` ciaśniej niż bazowe `+640 kB`)** |

### Analiza wycieków
- **Zero wycieków wątków (`9 → 10 → 9` w 20/20 cyklach):** Dowodzi, że bramkowanie `activation_token_subscription` przez `self.nav.popup` w `PulseApplet::subscription` wraz z ustawieniem `self.token_tx = None` w `finish_popup_close()` czysto zamyka wątek obsługi tokenów aktywacji Wayland z `libcosmic` przy każdym zamknięciu.
- **Zero wycieków Wayland SHM (`464 → 10,976 → 464 kB` w 20/20 cyklach):** Cała alokacja bufora wyskakującego okna `softbuffer` o rozmiarze `10.27 MiB` jest zwalniana przy każdym `destroy_popup`.
- **Natychmiastowe uzgadnianie FD po zamknięciu (`114 → 83` natychmiast po `+0.3 s`, zweryfikowane na `86c0533`):** Na rewizji `5e87307` deskryptory powierzchni Wayland spadały natychmiast (`114 → 107` po `+0.3 s`), podczas gdy `CpuCollector` zamykał 24 deskryptory `coretemp` poszczególnych rdzeni przy kolejnym odpytaniu (`107 → 83` do `+1.5 s`). Po zmianie w `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` wywołujące natychmiast `close_core_fds()` bez czekania na kolejne odpytanie) 5-cyklowa kontrola wyrywkowa na żywo na `PID 3917621` potwierdziła **`114 → 83` FD natychmiast po `+0.3 s` w `5/5` cyklach** (`0` przejściowych migawek `107`, `9 ↔ 10 ↔ 9` wątków, `464 ↔ 10,976 ↔ 464 kB` SHM, niezmieniony PID `cosmic-panel` `3710690`, `0` błędów okna w logach). Przełączenie na karty nietermiczne (GPU, Dyski, Pamięć, Sieć, Zasilanie, Ustawienia) również natychmiast obniża liczbę FD z `114` do `90`.
- **Asymptotyczne plateau RSS dzięki `malloc_trim(0)`:** RSS po zamknięciu spada natychmiast o **`~12.2 MiB`** przy każdym zamknięciu. Pozostała różnica `+552 kB` między cyklem 1 po zamknięciu (`52,300 kB`) a cyklem 20 po zamknięciu (`52,852 kB`) wyraźnie wygasa (`+300 kB` w cyklach 1–5 → `+128 kB` w cyklach 5–10 → `+32 kB` w cyklach 10–15 → `+92 kB` w cyklach 15–20) w miarę stabilizowania się buforów pierścieniowych historii i pamięci podręcznych glifów `cosmic-text`.

---

## 7. Testy przeciążeniowe odporności

### 7.1 Szybkie przełączanie motywów COSMIC
Na żywo przełączano konfiguracje motywu pulpitu (`com.system76.CosmicTheme.{Mode,Dark,Light}`) między trybem **Jasnym**, **Ciemnym**, **Wysokiego kontrastu (`is_high_contrast = true`)**, **Frosted Glass Wył./Wł. (`frosted_applets = false/true`, `frosted = Low/High`)** oraz **Własnym akcentem (`#FF9F1CFF` Bursztynowy / `#2EC4B6FF` Szmaragdowy)** na działającym panelu `PID 3509237` (łącznie 25 szybkich przejść w 2 seriach weryfikacyjnych w odstępie `0.7–0.8 s`):
- **Liczba awarii / restartów:** `0` (`same_pid = true` przez wszystkie 25 przejść)
- **Stabilność wątków / FD / SHM:** Niezmienne `9` wątków, `74` FD, `488 kB` SHM podczas każdego przełączenia
- **Zakres RSS:** `48,916 kB` przed testem → `49,016 kB` po przywróceniu (`+100 kB` łącznie po 25 pełnych przeładowaniach motywu)

### 7.2 Przełączanie orientacji panelu poziomy ↔ pionowy
Przełączano `com.system76.CosmicPanel.Panel/v1/anchor` na żywo przez cykl `Top → Left → Bottom → Right → Top` w 2 pełnych rundach (`8` przejść, po `1.5 s` w każdej pozycji) na `PID 3509237`:
- **Liczba awarii / zacięć układu:** `0` (`same_pid = true` przez wszystkie 8 przejść)
- **Stabilność zasobów:** Identyczne `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` wątków i `74` FD w każdej orientacji poziomej i pionowej.

### 7.3 Odzyskiwanie po uszkodzonej i niepełnej konfiguracji RON
1. **Test uszkodzenia przy zimnym starcie:** Zatrzymano Pulse, a następnie zapisano uszkodzone pliki RON w `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`:
   - `top_bar`: ucięty w połowie struktury (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: nieprawidłowa składnia (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: niezgodność typu (`"not_a_u64_interval"`)
   - `units`: **prawidłowy** częściowy klucz (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Wynik:** Pulse uruchomił się czysto na zimno (`PID 3540951`), wrócił do domyślnych ustawień `PerformancePro` dla uszkodzonych kluczy, jednocześnie **zachowując prawidłowe `units`** (wizualnie potwierdzono renderowanie `°F` i `Kbps` na żywym panelu), i działał bezproblemowo w 10-sekundowym teście (`0.10%` CPU, `48,752 kB` RSS, `9` wątków, `74` FD, zero paniki w `journalctl`).
2. **Test uszkodzenia przy przeładowaniu na żywo:** Podczas działania `PID 3540951` zapisano nieprawidłowe `alerts` (`CORRUPT_HOT_WRITE(((`) oraz przepełnioną wartość `open_poll_ms` (`42949672959999999999999999`) bezpośrednio w `v1/`.
   - **Wynik:** Zero awarii (`same_pid = true`), stałe `9` wątków i `74` FD, `48,884 kB` RSS, zero paniki w `journalctl`.

### 7.4 Test przeciążeniowy przepełnienia panelu i zawieszeń przy zmianie orientacji P0 (`5e87307`)
Przy zainstalowanym `X-OverflowMinSize=1` i działającym `cosmic-panel` PID `3710690` otwarto okno **Ustawienia → Pasek** Pulse i utrzymywano je stale otwarte podczas:
1. Kolejnego klikania na żywo wszystkich **5 gotowych układów jednym kliknięciem** (*Minimalistyczny*, *Wydajność Pro*, *Kontrola temp.*, *Pasek zasilania*, *Tylko mikropierścienie*).
2. **8-modułowego układu obciążeniowego z czcionką `Large`** (`1,511 / 540 px · ukryte z braku miejsca: 6`), wizualnie potwierdzając aktywne ukrywanie nadmiarowych wskaźników na górnym pasku (`2/8` mieszczących się wskaźników wyrenderowanych czysto w limicie `540 px`) oraz bursztynowe plakietki modułów `Ukryty — brak miejsca` na żywo w Ustawieniach.
3. Pełnego **cyklu 4 orientacji panelu na żywo** (`Top → Left → Bottom → Right → Top`), gdy Ustawienia pozostawały otwarte.
4. Kontroli responsywności po teście: zegar panelu tykał płynnie (`03:48:59 → 03:49:01`), a kliknięcie Pulse czysto przełączało wyskakujące okno (`4,304 ↔ 14,816 kB` SHM).
- **Wynik: 100% ZALICZONE.** PID `cosmic-panel` `3710690` nigdy się nie zmienił, `journalctl --user` odnotował **`0`** komunikatów `No parent surface found for popup` i **`0`** `surface missing from known popups`, nie wystąpiły żadne zawieszenia ani awarie apletu.

---

## 8. Analiza CPU przy otwartym wyskakującym oknie oraz `Autosize` w `libcosmic` (`5e87307`)

Zmierzono na żywo na `PID 3886162` (szerokość logiczna `440 px` = `880 px` fizycznych przy skali HiDPI 200%, włączony Frosted Glass, aktywny RTX 5090 w D0, `open_poll_ms = 1000`), utrzymując kursor w neutralnej pozycji `(40, 1200)` w celu wyeliminowania zdarzeń najechania, w bezpośrednim porównaniu z wersją bazową `99d013f` sprzed utwardzenia:

| Widok wyskakującego okna | Okno | CPU po utwardzeniu (`5e87307`) | Bazowe przed utwardzeniem | Różnica | Główny UI / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Wątki / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Przegląd (na żywo 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Przegląd (wstrzymano 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **Karta CPU (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **Karta GPU (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Karta Czujniki / Wentylatory (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Karta Dyski (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Karta Pamięć (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Karta Sieć (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Karta Zasilanie (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Studio ustawień** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Po zamknięciu kart (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Rzetelna analiza CPU przy otwartym wyskakującym oknie i `Autosize` w `libcosmic`
1. **Znaczące zyski z selektywnego buforowania na kartach szczegółowych i w Przeglądzie:** Zastąpienie ślepego `clear_all()` przy każdym takcie 1 Hz skwantowaną, selektywną inwalidacją aktywnej karty `TabChartCaches`, ograniczenie `OverviewChartCaches` do `TabId::Overview`, grupowanie wypełnień siatki rdzeni oraz scalanie płaskich odcinków minimalnych wykresów obniżyło zużycie CPU na żywo o **`-46.4%` na karcie Dyski (`1.25% → 0.67%`)**, **`-31.6%` na karcie GPU (`1.58% → 1.08%`)**, **`-30.1%` na karcie Zasilanie (`0.83% → 0.58%`)**, **`-13.0%` na karcie Pamięć (`1.92% → 1.67%`)**, **`-11.8%` w Przeglądzie (`2.87% → 2.53%`, `-22.5%` w wątku UI)** oraz **`-6.8%` na karcie Czujniki (`2.50% → 2.33%`)**, utrzymując jednocześnie **Studio ustawień na dokładnie takim samym poziomie `0.60%`** mimo dodania wizualizacji budżetu miejsca na żywo.
2. **Brak niekontrolowanej pętli przerysowywania `Autosize` w bezczynności:** W `libcosmic@3479b2fd` funkcja `popup_container()` owija wyskakujące okno w `Autosize` (`src/widget/autosize.rs`), a `iced/winit/src/lib.rs:1423–1467` wstrzykuje `Event::Wayland(RequestResize)` w każdym aktywnym przebiegu aktualizacji okna, porównując `requested_size.cast::<u32>()` z fizycznymi wymiarami powierzchni. Wstrzymanie telemetrii na żywo w Przeglądzie obniża użycie głównego wątku UI z `2.07%` do **`0.25%`** (3 takty w `12.0 s`), potwierdzając, że układ Pulse o stałej szerokości `440 px` (`POPUP_TARGET_WIDTH`) nigdy nie wywołuje pętli sprzężenia zwrotnego configure/resize.
3. **Skąd bierze się pozostałe `~2.1%` kosztu UI w Przeglądzie na żywo:** Ponieważ Pulse celowo wyłącza `wgpu`, aby uniknąć `~150–300 MiB` pamięci RSS kontekstu GPU Vulkan/Mesa wewnątrz apletu panelu, każda aktualizacja telemetrii `1 Hz` rasteryzuje półprzezroczysty pulpit Bento w stylu Frosted Glass o wymiarach logicznych `440×~750` (`880×~1500` fizycznych przy 200% HiDPI) na CPU za pomocą `iced_tiny_skia`, wykonuje jeden przebieg układu `Autosize` i kopiuje obraz przez `softbuffer` SHM. Ponieważ `libcosmic` utrzymuje wyskakujące okno wyłącznie wtedy, gdy użytkownik aktywnie je przegląda, całkowity narzut na pulpicie wraca do **`0.083%–0.108%`** natychmiast po zamknięciu okna.
4. **Bramkowanie zasobów aktywnej karty działa kompleksowo:** Przełączenie z Przeglądu/CPU/Czujników (`114` FD) na GPU, Dyski, Pamięć, Sieć, Zasilanie lub Ustawienia natychmiast zwalnia wszystkie 24 deskryptory `coretemp` `AllCores` (`114 → 90` FD), a `pulse-poller` spada do `0.08%` na kartach, które nie skanują `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Narzut wydania po internacjonalizacji w 11 językach i dodaniu `DeviceCapabilities`

Po jednojęzycznej wersji bazowej (`86c0533`) w Pulse zrealizowano dwa końcowe kamienie milowe v0.1.0 przy **zerowych zmianach zależności w `Cargo.lock`** (plik Flatpak `cargo-sources.json` pozostał niezmieniony):

1. **Lokalizacja Wave-1 w 11 językach (`cf39170` / `176def4`):** Dodano 10 kompletnych katalogów LTR Fluent (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; historyczny kamień milowy `14,036` osadzonych kluczy łącznie / `1,276` na język), zlokalizowane metadane `.desktop` oraz dopracowania po audycie wizualnym na żywo w szerokości 440 px.
2. **Wieloplatformowe utwardzanie `DeviceCapabilities` i 11-językowe metadane AppStream (`5505ec6`..`1e0aec7`):** Dodano niewywołujące syscalli modelowanie `DeviceCapabilities`, budżetowanie górnego paska uwzględniające widoczność (`fit_top_bar_to_budget_with_visibility`), utwardzanie kolektorów Zswap/dwóch baterii/DRM/ARM64, zmianę nazwy karty na `Sensors` (`Czujniki`), adaptacyjne stany `Power Saver` i `Software Display`, 11-językowy plik `metainfo.xml` oraz `+23` klucze Fluent netto na język (**łącznie `14,289` zweryfikowanych kluczy; `1,299` na język**).

### Ewolucja rozmiaru binarki release i pakietu `.deb`

| Miara | Bazowa 1-językowa (`86c0533`) | Wave-1 11-językowa (`1,276` kluczy/język) | Finalna v0.1.0 (`1,299` kluczy/język, `1e0aec7`) | Różnica vs. 1-językowa bazowa |
| :--- | :---: | :---: | :---: | :---: |
| **Binarka stripped (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, w tym `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Osadzone katalogi FTL znajdują się w `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **SHA-256 binarki** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Zweryfikowano (`just build-release`) |
| **Natywny `.deb` (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Dynamiczne biblioteki współdzielone (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Identyczne | **Identyczne (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Zero nowych zależności |

> **Koszt przyrostowy po dodaniu `DeviceCapabilities`:** W porównaniu z kompilacją 11-językową Wave-1 (`22,297,312` B binarka / `6,489,756` B `.deb`) wieloplatformowy silnik `DeviceCapabilities`, utwardzone kolektory, adaptacyjne stany UI, `+253` klucze Fluent w 11 językach (`14,036 → 14,289`) oraz 11-językowy AppStream `metainfo.xml` dodały zaledwie **`+120,320` B (`+117.50 KiB`, `+0.54%`)** do binarki release z usuniętymi symbolami i **`+47,540` B (`+46.43 KiB`, `+0.73%`)** do skompresowanego pakietu `.deb`.

### Kontrolny pomiar na żywo w języku nieangielskim w bezczynności po zamknięciu (`de_DE.UTF-8`, zimny start, 25 s ściśle zamknięte)

Zmierzono na żywo na tym samym Bonobo WS wewnątrz `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, domyślna konfiguracja `PerformancePro` z aktywnym RTX 5090 w D0, `25 s` ściśle zamknięte):

| Miara | Na żywo `de_DE.UTF-8` (`PID 1881378`) | 1-językowa bazowa w aktywnym D0 (przypadek B) | Różnica |
| :--- | :---: | :---: | :---: |
| **Stan GPU** | Aktywne D0 RTX 5090 (`0000:02:00.0`, `active`/`on`, 11 mapowań) | Aktywne D0 RTX 5090 (11 mapowań) | Identyczny |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Wątki / Otwarte FD** | **`9` wątków / `74` FD** | `9` wątków / `74` FD | **`0` / `0`** |

> **Potwierdzenie ładowania jednego języka na stercie:** Niewielki przyrost `RssAnon` o **`+844 kB`** potwierdza, że `LANGUAGE_LOADER` parsuje do pamięci na stercie wyłącznie jeden aktywny nieangielski pakiet Fluent wraz z angielskim zapasowym — nigdy wszystkich 11 osadzonych katalogów. Audyty wizualne na żywo w `de`, `ru`, `zh-Hans` i `ja` wewnątrz `cosmic-panel` (niezmieniony PID panelu `3710690`, `0` błędów okna w logach, 12/12 widoków zweryfikowanych po `cf39170` i `176def4`) potwierdziły brak przycinania i zawijania przy szerokości 440 px.

---

## 10. Powtarzalne polecenia audytowe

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

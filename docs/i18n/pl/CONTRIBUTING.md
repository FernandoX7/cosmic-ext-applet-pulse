# Współtworzenie Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <strong>Polski</strong> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Dziękujemy za zainteresowanie współtworzeniem **Pulse** — działającego wyłącznie w trybie odczytu apletu do monitorowania telemetrii sprzętu i czujników dla pulpitu COSMIC™ (wyłącznie Pop!_OS 26.04+).

---

## Wymagania wstępne

- **Docelowy system / pulpit:** Pop!_OS COSMIC 26.04+ (natywny dla Wayland `cosmic-panel`; bez wersji zapasowej dla GNOME, GTK ani X11).
- **Zestaw narzędzi Rust:** Stabilny Rust `>= 1.93` (`edition = "2024"`, `resolver = "3"`) z narzędziami `rustfmt` i `clippy`.
- **Systemowe biblioteki do kompilacji (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Zalecane narzędzia programistyczne:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, opcjonalnie do budowania pakietów `.deb`)
  - Opcjonalne szybsze linkowanie na `x86_64`: zainstalowane narzędzia `clang` i `mold` są automatycznie wykrywane lokalnie przez `justfile` bez wpisywania ich na stałe do `.cargo/config.toml`.

---

## Architektura przestrzeni roboczej i granice crate'ów

Pulse wymusza ścisłą izolację crate'ów, dzięki czemu logika telemetrii i konfiguracji pozostaje całkowicie oddzielona od bibliotek GUI:

| Crate | Licencja | Zakres odpowiedzialności i granica zależności |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Bezinterfejsowa, działająca wyłącznie w trybie odczytu telemetria sprzętu Linux w 8 domenach (CPU, pamięć/ZRAM, `hwmon`, NVIDIA NVML z ochroną RTD3, Intel/AMD DRM, pamięć masowa/SMART, sieć/Wi-Fi, zasilanie/bateria). **Zero** zależności od `libcosmic`, `iced`, `wgpu`, `sysinfo` czy `regex`. Opcjonalna funkcja `dbus` używa wyłącznie opartego na Tokio `zbus 6`. |
| `crates/pulse-config` | `MPL-2.0` | Wersjonowany schemat `cosmic-config` v1 (RON), trójwarstwowy silnik motywów RGBA/WCAG 2.1 (13 wybranych palet + pakiety motywów RON/JSON), niewywołujący syscalli model `DeviceCapabilities` oraz świadomy widoczności planer budżetu miejsca i odpytywania `TopBarFitPlan`. Zależy **wyłącznie** od `cosmic-config` (`macro`), `serde`, `ron` oraz `pulse-telemetry`. **Zero** zależności GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Lekka binarka apletu panelu COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): wątek systemowy `pulse-poller`, stabilne wskaźniki górnego paska bez drgań, 440-pikselowy Przegląd Bento w stylu Frosted Glass, 7 szczegółowych kart diagnostycznych, wbudowane Ustawienia i Studio kolorów, powiadomienia przez portal D-Bus oraz lokalizacja Fluent (`i18n/`). |

---

## Zablokowane niezmienniki architektury i zasad

Pull requesty naruszające którykolwiek z poniższych niezmienników zostaną odrzucone:

1. **Dokładne przypięcie `libcosmic` i brak funkcji `wgpu`:**
   - `libcosmic` i `cosmic-config` są przypięte w `[workspace.dependencies]` do rewizji Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` używa `default-features = false` z `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Nigdy** nie włączaj `"wgpu"` ani `"no-wgpu"`.
2. **Jednowątkowe Tokio i ograniczone areny glibc:**
   - Funkcja `main()` ustawia `TOKIO_WORKER_THREADS="1"` (o ile użytkownik jawnie tego nie nadpisze) oraz `M_ARENA_MAX=2` przed wywołaniem `cosmic::applet::run`, a także wywołuje `malloc_trim(0)` przy zamykaniu wyskakującego okna. Nie twórz nieograniczonych pul wątków w tle.
3. **`zbus 6` wyłącznie z Tokio:**
   - `zbus` musi pozostać z `default-features = false, features = ["tokio"]`. Nigdy nie dodawaj zależności `async-io` ani `blocking`.
4. **Telemetria wyłącznie w trybie odczytu i zero eskalacji uprawnień:**
   - **Nigdy** nie uruchamiaj podprocesów (`Command`, powłok, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) w celu zbierania telemetrii.
   - **Nigdy** nie żądaj `sudo`, Polkit ani nie zapisuj do `/sys` czy węzłów sterujących sprzętem (bez zapisywania krzywych wentylatorów, podkręcania czy modyfikowania profili zasilania).
   - **Nigdy** nie wybudzaj GPU NVIDIA uśpionego w RTD3 (gdy `power/runtime_status != "active"`, należy pominąć NVML; zachowaj interwał bezczynności ADR 0003 oraz bezpieczną semantykę zwalniania w D3cold).
   - Nigdy nie otwieraj trwałych deskryptorów plików (FD) na wolnych magistralach `hwmon` I2C/NVMe/ACPI; zachowaj wyraźny podział na warstwy `Hot` (`OwnedFd` + `pread`), `Warm` (otwieranie na żądanie) oraz `ColdPush` (D-Bus / bufor TTL).
5. **Plik `.desktop` i uprawnienia Flatpak według zasady najmniejszych uprawnień:**
   - **Nigdy** nie dodawaj `X-HostWaylandDisplay` do `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Utrzymuj minimalne uprawnienia Flatpak (`--device=dri`, nigdy `--device=all` ani `--filesystem=/sys/*`).
6. **Zgodność ze znakami towarowymi (`NOTICE`):**
   - Zachowaj wyświetlaną nazwę `Pulse` (nigdy `COSMIC Pulse`), prefiks pakietu/binarki `cosmic-ext-`, opis `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` oraz niezmienny `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`.

---

## Oryginalność clean-room i nagłówki SPDX

- Cały kod, shadery/płótna, ikony i dokumentacja muszą być **oryginalnym dziełem stworzonym metodą clean-room**. **Nie** kopiuj kodu ani zasobów z repozytoriów System76, rozszerzeń GNOME (takich jak Astra Monitor) ani apletów firm trzecich.
- Każdy plik źródłowy `.rs` **musi** rozpoczynać się pasującym identyfikatorem SPDX i nagłówkiem praw autorskich:
  - W `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - W `crates/pulse-telemetry/` i `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Wszystkie nowe zewnętrzne crate'y muszą przejść `cargo deny check` zgodnie z listą dozwolonych licencji kompatybilnych z GPL-3.0-only / MPL-2.0 w `deny.toml`.

---

## Wkład w lokalizację (`i18n/` i `docs/i18n/`)

### Lokalizacja interfejsu użytkownika (`i18n/`)

Pulse używa [Project Fluent](https://projectfluent.org/) za pośrednictwem `i18n-embed` i `rust-embed`, dostarczając 11 katalogów tłumaczeń LTR z fali Wave-1 w `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; łącznie `14,289` kluczy; `1,299` kluczy na język).

Aby dodać lub ulepszyć tłumaczenie interfejsu użytkownika:

1. Skopiuj `i18n/en/cosmic_ext_applet_pulse.ftl` do `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (lub edytuj istniejący katalog w `i18n/`).
2. Przetłumacz wartości komunikatów, zachowując dosłownie klucze Fluent, znaczniki zmiennych `{ $variable }` oraz nazwy marek i znaków towarowych (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`).
3. Dbaj o zwięzłość krótkich etykiet panelu, tytułów kart i plakietek, aby spełniały limity bajtów `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) oraz budżet szerokości `440 px` wyskakującego okna.
4. Uruchom `just check-i18n` i `just test`, aby sprawdzić, czy wszystkie katalogi FTL parsują się bezbłędnie, ze 100% zgodnością kluczy i zmiennych oraz zerową liczbą błędów formatowania.

Dodając nowe teksty widoczne dla użytkownika w `crates/cosmic-ext-applet-pulse/src/`, zawsze dodaj klucz do `i18n/en/cosmic_ext_applet_pulse.ftl` (utrzymując synchronizację wszystkich 11 języków) i odwołuj się do niego przez makro `fl!()` zamiast wpisywać na sztywno angielskie ciągi znaków.

### Tłumaczenia dokumentacji (`docs/i18n/`)

Kanoniczna dokumentacja angielska znajduje się w katalogu głównym repozytorium (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) oraz w `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Przetłumaczone wersje dokumentacji znajdują się w `docs/i18n/<locale>/` dla wszystkich 10 nieangielskich języków z fali Wave-1 (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Aby dodać lub zaktualizować tłumaczenie dokumentacji:

1. Traktuj odpowiadający plik angielski jako autorytatywne źródło prawdy.
2. Zachowaj dosłownie wszystkie bloki kodu, polecenia powłoki, flagi CLI, empiryczne wyniki benchmarków, diagramy Mermaid oraz nazwy marek i znaków towarowych (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Zachowaj poprawne odnośniki względne z poziomu `docs/i18n/<locale>/` (na przykład `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` oraz sąsiednie odnośniki przełącznika języków `../<other-locale>/...`).
4. Przesyłaj spójne commity `docs(i18n): ...` podpisane zgodnie z DCO.

---

## Procedura weryfikacji

Przed otwarciem pull requesta uruchom pełny pakiet weryfikacyjny:

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests, and check-i18n
just check-i18n            # Strict 11-locale Fluent catalog audit (--require-all)
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just verify-agents         # Confirm zero drift across generated AI harness adapters
just check-metainfo        # Validate .desktop entry and AppStream metainfo.xml (--pedantic --no-net)
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### Pakietowanie offline i weryfikacja instalacji etapowej

Dla opiekunów pakietów dystrybucji oraz do testów wydań `justfile` obsługuje vendoring Cargo offline (`vendor.tar` z `vendor/config.toml`, bez modyfikowania `.cargo/config.toml`) oraz instalację etapową przez `rootdir`, `DESTDIR` i `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Jeśli modyfikujesz architekturę, niezmienniki, reguły `just` lub definicje `.agents/`, edytuj wyłącznie `AGENTS.md` (utrzymując rozmiar poniżej 10 KB) i `.agents/` — nigdy nie edytuj ręcznie `.claude/`, `.codex/`, `.opencode/` ani `opencode.jsonc` — a następnie uruchom `just sync-agents && just verify-agents`.

---

## Konwencje commitów i Developer Certificate of Origin (DCO)

1. **Conventional Commits:** Rozpoczynaj tytuły commitów czytelnym typem i opcjonalnym zakresem:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Podpis DCO (wymagany):** Każdy commit musi zawierać stopkę `Signed-off-by:`, poświadczającą prawo do wniesienia wkładu na licencjach Pulse (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Utrzymuj pull requesty skupione na jednym zagadnieniu, dołączaj testy jednostkowe dla parserów oraz zmian konfiguracji lub stanu interfejsu i dokumentuj ewentualny wpływ wydajnościowy na wątki w bezczynności, RSS lub wybudzenia CPU.

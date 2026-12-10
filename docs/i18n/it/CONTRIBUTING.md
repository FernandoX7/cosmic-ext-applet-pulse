# Contribuire a Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <strong>Italiano</strong> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Grazie per il tuo interesse a contribuire a **Pulse**, un'applet rigorosamente in sola lettura per il monitoraggio della telemetria hardware e dei sensori per il desktop COSMIC™ (esclusivamente Pop!_OS 26.04+).

---

## Prerequisiti

- **Sistema operativo / desktop di destinazione:** Pop!_OS COSMIC 26.04+ (`cosmic-panel` nativo Wayland; nessun ripiego su GNOME, GTK o X11).
- **Toolchain Rust:** Rust stabile `>= 1.93` (`edition = "2024"`, `resolver = "3"`) con `rustfmt` e `clippy`.
- **Librerie di sistema per la compilazione (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Strumenti di sviluppo consigliati:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, opzionale per compilare i `.deb`)
  - Linking più veloce opzionale su `x86_64`: se installi `clang` e `mold`, il `justfile` li rileva automaticamente in locale senza doverli impostare in modo fisso in `.cargo/config.toml`.

---

## Architettura del workspace e confini dei crate

Pulse impone un isolamento rigoroso tra i crate, così che la logica di telemetria e di configurazione resti completamente disaccoppiata dai toolkit grafici:

| Crate | Licenza | Responsabilità e confini delle dipendenze |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Telemetria hardware Linux headless e rigorosamente in sola lettura su 8 domini (CPU, Memoria/ZRAM, `hwmon`, NVML NVIDIA protetto da RTD3, DRM Intel/AMD, Dischi/SMART, Rete/Wi-Fi, Energia/Batteria). **Zero** dipendenze da `libcosmic`, `iced`, `wgpu`, `sysinfo` o `regex`. La funzionalità opzionale `dbus` usa `zbus 6` solo Tokio. |
| `crates/pulse-config` | `MPL-2.0` | Schema versionato `cosmic-config` v1 (RON), motore di temi RGBA/WCAG 2.1 a 3 livelli (13 palette selezionate + pacchetti tema RON/JSON), modello `DeviceCapabilities` senza syscall e pianificatore dello spazio / del polling `TopBarFitPlan` sensibile alla visibilità. Dipende **solo** da `cosmic-config` (`macro`), `serde`, `ron` e `pulse-telemetry`. **Zero** dipendenze da GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Binario leggero dell'applet di pannello COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): thread di sistema `pulse-poller`, indicatori della barra superiore senza oscillazioni, Riepilogo Bento in vetro satinato da 440 px, 7 schede diagnostiche approfondite, Impostazioni e Studio colori integrati, notifiche D-Bus tramite portale e localizzazione Fluent (`i18n/`). |

---

## Invarianti architetturali e di policy vincolanti

Le pull request che violano uno qualsiasi di questi invarianti verranno respinte:

1. **Pin esatto di `libcosmic` e zero funzionalità `wgpu`:**
   - `libcosmic` e `cosmic-config` sono fissati in `[workspace.dependencies]` alla revisione Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` usa `default-features = false` con `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Non** abilitare **mai** `"wgpu"` o `"no-wgpu"`.
2. **Tokio a thread singolo e arene glibc limitate:**
   - `main()` imposta `TOKIO_WORKER_THREADS="1"` (salvo override esplicito dell'utente) e `M_ARENA_MAX=2` prima di invocare `cosmic::applet::run`, e chiama `malloc_trim(0)` alla chiusura del riquadro. Non avviare pool di thread in background illimitati.
3. **`zbus 6` solo Tokio:**
   - `zbus` deve restare `default-features = false, features = ["tokio"]`. Non introdurre mai `async-io` o `blocking`.
4. **Telemetria rigorosamente in sola lettura e zero escalation dei privilegi:**
   - **Non** avviare **mai** sottoprocessi (`Command`, shell, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) per la telemetria.
   - **Non** richiedere **mai** `sudo` o Polkit e non scrivere in `/sys` / nei nodi di controllo dell'hardware (nessuna scrittura di curve delle ventole, nessun overclock, nessuna modifica dei profili energetici).
   - **Non** risvegliare **mai** una GPU NVIDIA sospesa tramite RTD3 (`power/runtime_status != "active"` deve saltare NVML; preserva il backoff a riposo dell'ADR 0003 e la semantica di rilascio sicuro in D3cold).
   - Non aprire mai FD persistenti sui bus `hwmon` lenti I2C/NVMe/ACPI; mantieni puliti i livelli `Hot` (`OwnedFd` + `pread`), `Warm` (apertura su richiesta) e `ColdPush` (D-Bus / cache TTL).
5. **Desktop entry e permessi Flatpak ai privilegi minimi:**
   - **Non** aggiungere **mai** `X-HostWaylandDisplay` a `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Mantieni minimi i permessi Flatpak (`--device=dri`, mai `--device=all` o `--filesystem=/sys/*`).
6. **Conformità ai marchi (`NOTICE`):**
   - Mantieni il nome visualizzato `Pulse` (mai `COSMIC Pulse`), il prefisso di pacchetto/binario `cosmic-ext-`, il sommario `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` e l'`APP_ID = io.github.fernandox7.CosmicExtAppletPulse` permanente.

---

## Originalità clean room e header SPDX

- Tutto il codice, gli shader/canvas, le icone e la documentazione devono essere **opera originale realizzata in clean room**. **Non** copiare codice o risorse dai repository di System76, da estensioni GNOME (come Astra Monitor) o da applet di terze parti.
- Ogni file sorgente `.rs` **deve** iniziare con l'identificatore SPDX e l'header di copyright corrispondenti:
  - In `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - In `crates/pulse-telemetry/` e `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Tutti i nuovi crate di terze parti devono superare `cargo deny check` rispetto all'elenco di licenze consentite di `deny.toml`, compatibili con GPL-3.0-only / MPL-2.0.

---

## Contributi alla localizzazione (`i18n/` e `docs/i18n/`)

### Localizzazione dell'interfaccia (`i18n/`)

Pulse usa [Project Fluent](https://projectfluent.org/) tramite `i18n-embed` e `rust-embed` con 11 cataloghi di traduzione LTR della Wave-1 memorizzati in `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; `14,289` chiavi in totale; `1,299` chiavi per lingua).

Per aggiungere o migliorare una traduzione dell'interfaccia:

1. Copia `i18n/en/cosmic_ext_applet_pulse.ftl` in `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (oppure modifica un catalogo esistente in `i18n/`).
2. Traduci i valori dei messaggi preservando le chiavi dei messaggi Fluent, i segnaposto `{ $variable }` e i token di marchio/brand (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`) senza alcuna modifica.
3. Mantieni concise le etichette brevi del pannello, i titoli delle schede e le etichette dei badge, così da rispettare i limiti di `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) e della larghezza del riquadro da `440 px`.
4. Esegui `just check-i18n` e `just test` per verificare che tutti i cataloghi FTL vengano analizzati correttamente, con parità del 100% di chiavi/variabili e zero errori di formattazione.

Quando aggiungi nuove stringhe dell'interfaccia visibili all'utente in `crates/cosmic-ext-applet-pulse/src/`, aggiungi sempre la chiave a `i18n/en/cosmic_ext_applet_pulse.ftl` (mantenendo sincronizzate tutte le 11 lingue) e richiamala tramite la macro `fl!()` invece di inserire stringhe letterali in inglese direttamente nel codice.

### Traduzioni della documentazione (`docs/i18n/`)

La documentazione canonica in inglese si trova nella radice del repository (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) e in `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). I mirror tradotti della documentazione si trovano in `docs/i18n/<locale>/` per tutte le 10 lingue non inglesi della Wave-1 (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Per contribuire o aggiornare una traduzione della documentazione:

1. Usa il file canonico inglese corrispondente come unica fonte autorevole.
2. Preserva senza modifiche tutti i blocchi di codice, i comandi di shell, i flag CLI, i dati empirici dei benchmark, i diagrammi Mermaid e i nomi di marchi/brand (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Mantieni validi i link relativi a partire da `docs/i18n/<locale>/` (ad esempio `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` e i link `../<other-locale>/...` del selettore di lingua).
4. Invia commit mirati `docs(i18n): ...` firmati con DCO.

---

## Flusso di verifica

Esegui l'intera suite di verifica prima di aprire una pull request:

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

### Pacchettizzazione offline e verifica dell'installazione in staging

Per i manutentori dei pacchetti delle distribuzioni e per i test di rilascio, il `justfile` supporta il vendoring offline di Cargo (`vendor.tar` con `vendor/config.toml`, lasciando invariato `.cargo/config.toml`) e le installazioni in staging tramite `rootdir`, `DESTDIR` e `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Se modifichi l'architettura, gli invarianti, le ricette o le definizioni in `.agents/`, aggiorna solo `AGENTS.md` (mantenendolo sotto i 10 KB) e `.agents/` — non modificare mai a mano `.claude/`, `.codex/`, `.opencode/` o `opencode.jsonc` — quindi esegui `just sync-agents && just verify-agents`.

---

## Convenzioni dei commit e Developer Certificate of Origin (DCO)

1. **Conventional Commits:** anteponi ai titoli dei commit un tipo chiaro e un ambito opzionale:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Firma DCO (obbligatoria):** ogni commit deve includere un trailer `Signed-off-by:` che certifichi che hai il diritto legale di fornire il tuo contributo con le licenze di Pulse (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Mantieni le pull request concentrate su un unico aspetto, includi test unitari per le modifiche a parser/configurazione/stato dell'interfaccia e documenta qualsiasi impatto sulle prestazioni in termini di thread a riposo, RSS o risvegli della CPU.

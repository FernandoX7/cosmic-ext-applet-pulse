# Zu Pulse (`cosmic-ext-applet-pulse`) beitragen

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <strong>Deutsch</strong> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Vielen Dank für Ihr Interesse daran, zu **Pulse** beizutragen — einem ausschließlich lesenden Hardware-Telemetrie- und Sensormonitor-Applet für den COSMIC™-Desktop (ausschließlich Pop!_OS 26.04+).

---

## Voraussetzungen

- **Ziel-Betriebssystem / Desktop:** Pop!_OS COSMIC 26.04+ (Wayland-natives `cosmic-panel`; kein GNOME-, GTK- oder X11-Fallback).
- **Rust-Toolchain:** Stabiles Rust `>= 1.93` (`edition = "2024"`, `resolver = "3"`) mit `rustfmt` und `clippy`.
- **System-Build-Bibliotheken (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Empfohlene Entwicklerwerkzeuge:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, optional für `.deb`-Pakete)
  - Optional schnelleres Linken auf `x86_64`: Installiertes `clang` und `mold` werden von `justfile` lokal automatisch erkannt, ohne sie fest in `.cargo/config.toml` einzutragen.

---

## Workspace-Architektur & Crate-Grenzen

Pulse erzwingt eine strikte Crate-Trennung, sodass Telemetrie- und Konfigurationslogik vollständig von GUI-Toolkits entkoppelt bleiben:

| Crate | Lizenz | Zuständigkeit & Abhängigkeitsgrenze |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Headless, ausschließlich lesende Linux-Hardware-Telemetrie über 8 Domänen (CPU, Arbeitsspeicher/ZRAM, `hwmon`, NVIDIA RTD3-geschütztes NVML, Intel/AMD DRM, Datenträger/SMART, Netzwerk/WLAN, Strom/Akku). **Keinerlei** Abhängigkeiten von `libcosmic`, `iced`, `wgpu`, `sysinfo` oder `regex`. Das optionale Feature `dbus` nutzt ausschließlich Tokio-basiertes `zbus 6`. |
| `crates/pulse-config` | `MPL-2.0` | Versioniertes `cosmic-config`-v1-Schema (RON), 3-Stufen-RGBA-/WCAG-2.1-Theming-Engine (13 kuratierte Paletten + RON-/JSON-Designpakete), syscall-freies `DeviceCapabilities`-Modell sowie sichtbarkeitsbewusster `TopBarFitPlan`-Leistenplatz- und Abfrageplaner. Hängt **ausschließlich** von `cosmic-config` (`macro`), `serde`, `ron` und `pulse-telemetry` ab. **Keinerlei** GUI-/`libcosmic`-/`iced`-Abhängigkeiten. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Schlanke COSMIC-Panel-Applet-Binärdatei (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): `pulse-poller`-OS-Thread, wackelfreie Leistenelemente, 440 px Frosted-Glass-Bento-Überblick, 7 detaillierte Diagnose-Reiter, integrierte Einstellungen & Farbstudio, D-Bus-Portal-Benachrichtigungen sowie Fluent-Lokalisierung (`i18n/`). |

---

## Festgelegte Architektur- & Richtlinien-Invarianten

Pull Requests, die gegen eine dieser Invarianten verstoßen, werden abgelehnt:

1. **Exakter `libcosmic`-Pin & kein `wgpu`-Feature:**
   - `libcosmic` und `cosmic-config` sind in `[workspace.dependencies]` auf den Pop!_OS-26.04-Commit `3479b2fdd44c91d573628afd28888beefbb62ddc` gepinnt.
   - `libcosmic` nutzt `default-features = false` mit `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. Aktivieren Sie **niemals** `"wgpu"` oder `"no-wgpu"`.
2. **Einzel-Thread-Tokio & begrenzte glibc-Arenen:**
   - `main()` setzt `TOKIO_WORKER_THREADS="1"` (sofern vom Benutzer nicht explizit überschrieben) und `M_ARENA_MAX=2` vor dem Aufruf von `cosmic::applet::run` und ruft beim Schließen des Popups `malloc_trim(0)` auf. Starten Sie keine unbegrenzten Hintergrund-Thread-Pools.
3. **Tokio-exklusives `zbus 6`:**
   - `zbus` muss bei `default-features = false, features = ["tokio"]` bleiben. Ziehen Sie niemals `async-io` oder `blocking` als Abhängigkeit hinzu.
4. **Ausschließlich lesende Telemetrie & keine Rechteausweitung:**
   - Starten Sie **niemals** Unterprozesse (`Command`, Shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) zur Telemetrie-Erfassung.
   - Fordern Sie **niemals** `sudo` oder Polkit an und schreiben Sie niemals nach `/sys` oder in Hardware-Steuerungsknoten (kein Schreiben von Lüfterkurven, kein Übertakten, keine Änderung von Energieprofilen).
   - Wecken Sie **niemals** eine per RTD3 ruhende NVIDIA-GPU auf (`power/runtime_status != "active"` muss NVML überspringen; behalten Sie das ADR-0003-Leerlauf-Backoff und die sichere D3cold-Drop-Semantik bei).
   - Öffnen Sie niemals dauerhafte Dateideskriptoren (FDs) auf langsamen I2C-/NVMe-/ACPI-`hwmon`-Bussen; halten Sie die Trennung zwischen `Hot` (`OwnedFd` + `pread`), `Warm` (bei Bedarf öffnen) und `ColdPush` (D-Bus / TTL-Cache) sauber.
5. **Minimal privilegierte Desktop-Datei & Flatpak-Berechtigungen:**
   - Fügen Sie **niemals** `X-HostWaylandDisplay` zu `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` hinzu.
   - Halten Sie die Flatpak-Berechtigungen minimal (`--device=dri`, niemals `--device=all` oder `--filesystem=/sys/*`).
6. **Markenkonformität (`NOTICE`):**
   - Behalten Sie den Anzeigenamen `Pulse` (niemals `COSMIC Pulse`), das Paket-/Binärpräfix `cosmic-ext-`, die Zusammenfassung `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` sowie die dauerhafte `APP_ID = io.github.fernandox7.CosmicExtAppletPulse` bei.

---

## Clean-Room-Originalität & SPDX-Header

- Sämtlicher Code, Shader/Canvases, Symbole und Dokumentation müssen **eigenständige Clean-Room-Arbeit** sein. Kopieren Sie **keinen** Code und keine Assets aus System76-Repositories, GNOME-Erweiterungen (wie Astra Monitor) oder Drittanbieter-Applets.
- Jede `.rs`-Quelldatei **muss** mit dem passenden SPDX-Bezeichner und Copyright-Header beginnen:
  - In `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - In `crates/pulse-telemetry/` und `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Alle neuen Drittanbieter-Crates müssen `cargo deny check` gegen die GPL-3.0-only- / MPL-2.0-kompatible Lizenz-Allowlist in `deny.toml` bestehen.

---

## Lokalisierungsbeiträge (`i18n/` & `docs/i18n/`)

### UI-Lokalisierung (`i18n/`)

Pulse nutzt [Project Fluent](https://projectfluent.org/) über `i18n-embed` und `rust-embed` mit 11 Wave-1-LTR-Übersetzungskatalogen unter `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; `14,289` Schlüssel insgesamt; `1,299` Schlüssel pro Sprache).

So fügen Sie eine UI-Übersetzung hinzu oder verbessern eine bestehende:

1. Kopieren Sie `i18n/en/cosmic_ext_applet_pulse.ftl` nach `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (oder bearbeiten Sie einen bestehenden Katalog unter `i18n/`).
2. Übersetzen Sie die Nachrichtentexte, während Sie Fluent-Nachrichtenschlüssel, `{ $variable }`-Platzhalter sowie Marken-/Warenzeichenbegriffe (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`) unverändert im Wortlaut belassen.
3. Halten Sie kurze Panel-Beschriftungen, Reitertitel und Plaketten prägnant, damit sie die Grenzen von `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) und das `440 px`-Popup-Breitenbudget einhalten.
4. Führen Sie `just check-i18n` und `just test` aus, um zu prüfen, dass alle FTL-Kataloge fehlerfrei mit 100 % Schlüssel-/Variablen-Parität und ohne Formatierungsfehler geparst werden.

Wenn Sie neue benutzerorientierte UI-Zeichenketten in `crates/cosmic-ext-applet-pulse/src/` hinzufügen, ergänzen Sie den Schlüssel stets in `i18n/en/cosmic_ext_applet_pulse.ftl` (und halten Sie alle 11 Sprachen synchron) und referenzieren Sie ihn über das Makro `fl!()`, anstatt englische Literale fest einzucodieren.

### Dokumentationsübersetzungen (`docs/i18n/`)

Die kanonische englische Dokumentation befindet sich im Repository-Stammverzeichnis (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) sowie unter `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Die übersetzten Dokumentationsspiegel liegen unter `docs/i18n/<locale>/` für alle 10 nicht-englischen Wave-1-Sprachen (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

So tragen Sie zu einer Dokumentationsübersetzung bei oder aktualisieren sie:

1. Nutzen Sie die entsprechende kanonische englische Datei als maßgebliche Quelle.
2. Behalten Sie sämtliche Codeblöcke, Shell-Befehle, CLI-Flags, empirische Benchmark-Zahlen, Mermaid-Diagramme sowie Marken- und Warenzeichennamen (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`) unverändert im Wortlaut bei.
3. Achten Sie auf gültige relative Links aus Sicht von `docs/i18n/<locale>/` (zum Beispiel `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` sowie die Sprachumschalter-Links `../<other-locale>/...`).
4. Reichen Sie fokussierte, DCO-signierte `docs(i18n): ...`-Commits ein.

---

## Verifizierungs-Workflow

Führen Sie vor dem Öffnen eines Pull Requests die vollständige Prüfsuite aus:

```bash
just check                 # Typprüfung für alle Workspace-Crates und Targets
just test                  # Workspace-Tests, pulse-telemetry --all-features, Schutztests und check-i18n
just check-i18n            # Striktes 11-Sprachen-Fluent-Katalog-Audit (--require-all)
just lint                  # cargo fmt --check, clippy -D warnings und cargo-deny Lizenz-/Advisory-Prüfung
just verify-agents         # Keine Abweichungen in generierten KI-Harness-Adaptern bestätigen
just check-metainfo        # .desktop-Datei und AppStream-metainfo.xml prüfen (--pedantic --no-net)
just check-flatpak-sources # 100 % Cargo.lock <-> Flatpak-Parität, Manifest-Härtung & COSMIC-Orbit-Schema prüfen
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### Offline-Paketierung & Verifikation gestageter Installationen

Für Distributions-Paketierer und Release-Tests unterstützt `justfile` Offline-Cargo-Vendoring (`vendor.tar` mit `vendor/config.toml`, wobei `.cargo/config.toml` unberührt bleibt) sowie gestagete Installationen über `rootdir`, `DESTDIR` und `prefix`:

```bash
just vendor                                       # Offline-vendor.tar aus Cargo.lock erzeugen
just build-vendored                               # Release-Binärdatei mit --frozen --offline bauen
just rootdir=/tmp/pulse-root prefix=/usr install  # Binärdatei, .desktop, SVGs und metainfo.xml kopieren
```

Wenn Sie Architektur, Invarianten, Rezepte oder `.agents/`-Definitionen ändern, aktualisieren Sie ausschließlich `AGENTS.md` (unter 10 KB halten) und `.agents/` — bearbeiten Sie `.claude/`, `.codex/`, `.opencode/` oder `opencode.jsonc` niemals manuell — und führen Sie anschließend `just sync-agents && just verify-agents` aus.

---

## Commit-Konventionen & Developer Certificate of Origin (DCO)

1. **Conventional Commits:** Versehen Sie Commit-Titel mit einem eindeutigen Typ und optionalem Bereich (Scope):
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **DCO-Sign-Off (erforderlich):** Jeder Commit muss einen `Signed-off-by:`-Zusatz enthalten, mit dem Sie bestätigen, dass Sie rechtlich befugt sind, den Beitrag unter den Lizenzen von Pulse (`GPL-3.0-only` / `MPL-2.0`) einzureichen:

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Beschränken Sie Pull Requests auf ein einzelnes Anliegen, fügen Sie Unit-Tests für Parser-, Konfigurations- oder UI-Zustandsänderungen hinzu und dokumentieren Sie etwaige Auswirkungen auf Leerlauf-Threads, RSS oder CPU-Aufwachvorgänge.

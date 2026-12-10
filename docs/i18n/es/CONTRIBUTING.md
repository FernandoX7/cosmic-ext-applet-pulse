# Contribuir a Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <strong>Español</strong> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Gracias por tu interés en contribuir a **Pulse**, un applet estrictamente de solo lectura para la monitorización de telemetría de hardware y sensores del escritorio COSMIC™ (exclusivamente para Pop!_OS 26.04+).

---

## Requisitos previos

- **Sistema operativo / escritorio objetivo:** Pop!_OS COSMIC 26.04+ (`cosmic-panel` nativo en Wayland; sin respaldo para GNOME, GTK ni X11).
- **Cadena de herramientas Rust:** Rust estable `>= 1.93` (`edition = "2024"`, `resolver = "3"`) con `rustfmt` y `clippy`.
- **Bibliotecas de compilación del sistema (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Herramientas de desarrollo recomendadas:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, opcional para compilar `.deb`)
  - Enlazado más rápido opcional en `x86_64`: si instalas `clang` y `mold`, `justfile` los detecta localmente de forma automática sin fijarlos en `.cargo/config.toml`.

---

## Arquitectura del espacio de trabajo y límites entre crates

Pulse impone un aislamiento estricto entre crates para que la lógica de telemetría y configuración permanezca completamente desacoplada de los toolkits gráficos:

| Crate | Licencia | Responsabilidad y límite de dependencias |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Telemetría de hardware Linux sin interfaz y estrictamente de solo lectura en 8 dominios (CPU, Memoria/ZRAM, `hwmon`, NVML de NVIDIA protegido por RTD3, DRM de Intel/AMD, Almacenamiento/SMART, Red/Wi-Fi, Energía/Batería). **Cero** dependencias de `libcosmic`, `iced`, `wgpu`, `sysinfo` ni `regex`. La característica opcional `dbus` usa `zbus 6` exclusivamente con Tokio. |
| `crates/pulse-config` | `MPL-2.0` | Esquema versionado `cosmic-config` v1 (RON), motor de temas RGBA/WCAG 2.1 en 3 niveles (13 paletas seleccionadas + paquetes de tema RON/JSON), modelo `DeviceCapabilities` con cero llamadas al sistema y planificador `TopBarFitPlan` de presupuesto de espacio y sondeo consciente de la visibilidad. **Solo** depende de `cosmic-config` (`macro`), `serde`, `ron` y `pulse-telemetry`. **Cero** dependencias GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Binario ligero del applet de panel de COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): hilo OS `pulse-poller`, indicadores de barra superior sin saltos, Resumen Bento de cristal esmerilado de 440 px, 7 pestañas de diagnóstico en profundidad, Estudio integrado de ajustes y color, notificaciones por Portal D-Bus y localización Fluent (`i18n/`). |

---

## Invariantes arquitectónicas y de política bloqueadas

Las solicitudes de incorporación (PR) que infrinjan cualquiera de estas invariantes serán rechazadas:

1. **Anclaje exacto de `libcosmic` y sin la característica `wgpu`:**
   - `libcosmic` y `cosmic-config` están fijados en `[workspace.dependencies]` a la revisión de Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` utiliza `default-features = false` con `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Nunca** habilites `"wgpu"` ni `"no-wgpu"`.
2. **Tokio de un solo hilo y arenas glibc acotadas:**
   - `main()` establece `TOKIO_WORKER_THREADS="1"` (salvo que la persona usuaria lo anule explícitamente) y `M_ARENA_MAX=2` antes de invocar `cosmic::applet::run`, y llama a `malloc_trim(0)` al cerrar el panel emergente. No crees grupos de hilos en segundo plano sin límite.
3. **`zbus 6` exclusivamente con Tokio:**
   - `zbus` debe mantenerse con `default-features = false, features = ["tokio"]`. Nunca incorpores `async-io` ni `blocking`.
4. **Telemetría estrictamente de solo lectura y cero escalada de privilegios:**
   - **Nunca** lances subprocesos (`Command`, shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) para telemetría.
   - **Nunca** solicites `sudo`, Polkit ni escribas en `/sys` o nodos de control de hardware (sin escritura de curvas de ventiladores, sin overclocking ni modificación de perfiles de energía).
   - **Nunca** despiertes una GPU NVIDIA suspendida en RTD3 (`power/runtime_status != "active"` debe omitir NVML; preserva el retroceso inactivo ADR 0003 y la semántica de desmontaje seguro en D3cold).
   - Nunca abras descriptores de archivo persistentes en buses `hwmon` lentos (I2C/NVMe/ACPI); mantén limpios los niveles `Hot` (`OwnedFd` + `pread`), `Warm` (apertura bajo demanda) y `ColdPush` (D-Bus / caché TTL).
5. **Entrada de escritorio y permisos Flatpak de privilegios mínimos:**
   - **Nunca** añadas `X-HostWaylandDisplay` a `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Mantén los permisos de Flatpak al mínimo (`--device=dri`, nunca `--device=all` ni `--filesystem=/sys/*`).
6. **Cumplimiento de marcas comerciales (`NOTICE`):**
   - Conserva el nombre visible `Pulse` (nunca `COSMIC Pulse`), el prefijo de paquete y binario `cosmic-ext-`, el resumen `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` y el identificador permanente `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`.

---

## Originalidad desde cero y cabeceras SPDX

- El código, los lienzos/shaders, los iconos y la documentación deben ser íntegramente **trabajo original creado desde cero**. **No** copies código ni recursos de repositorios de System76, extensiones de GNOME (como Astra Monitor) ni applets de terceros.
- Cada archivo fuente `.rs` **debe** comenzar con el identificador SPDX y la cabecera de derechos de autor correspondientes:
  - En `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - En `crates/pulse-telemetry/` y `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Todos los crates nuevos de terceros deben superar `cargo deny check` frente a la lista de licencias compatibles con GPL-3.0-only / MPL-2.0 definida en `deny.toml`.

---

## Contribuciones de localización (`i18n/` y `docs/i18n/`)

### Localización de la interfaz (`i18n/`)

Pulse utiliza [Project Fluent](https://projectfluent.org/) mediante `i18n-embed` y `rust-embed` con 11 catálogos de traducción LTR de la Ola 1 almacenados en `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; `14,289` claves en total; `1,299` claves por idioma).

Para añadir o mejorar una traducción de la interfaz:

1. Copia `i18n/en/cosmic_ext_applet_pulse.ftl` en `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (o edita un catálogo existente en `i18n/`).
2. Traduce los valores de los mensajes conservando literalmente las claves Fluent, los marcadores `{ $variable }` y los nombres y marcas comerciales (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`).
3. Mantén concisas las etiquetas cortas del panel, los títulos de pestañas y las insignias para cumplir los límites de `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) y el ancho de `440 px` del panel emergente.
4. Ejecuta `just check-i18n` y `just test` para verificar que todos los catálogos FTL se analicen correctamente con un 100% de paridad de claves y variables y cero errores de formato.

Al añadir nuevas cadenas visibles en `crates/cosmic-ext-applet-pulse/src/`, agrega siempre la clave a `i18n/en/cosmic_ext_applet_pulse.ftl` (manteniendo sincronizados los 11 idiomas) y referénciala mediante la macro `fl!()` en lugar de escribir literales en inglés directamente en el código.

### Traducciones de la documentación (`docs/i18n/`)

La documentación canónica en inglés se encuentra en la raíz del repositorio (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) y en `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Las réplicas traducidas de la documentación residen en `docs/i18n/<locale>/` para los 10 idiomas de la Ola 1 distintos del inglés (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Para contribuir o actualizar una traducción de la documentación:

1. Usa el archivo canónico correspondiente en inglés como fuente de referencia.
2. Conserva literalmente los bloques de código, comandos de terminal, opciones CLI, cifras empíricas de rendimiento, diagramas Mermaid y nombres de marcas comerciales (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Mantén válidos los enlaces relativos desde `docs/i18n/<locale>/` (por ejemplo, `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` y los enlaces hermanos `../<other-locale>/...` del selector de idiomas).
4. Envía commits enfocados firmados con DCO bajo el formato `docs(i18n): ...`.

---

## Flujo de verificación

Ejecuta el conjunto completo de verificaciones antes de abrir una solicitud de incorporación (PR):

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

### Empaquetado sin conexión y verificación de instalación en etapa

Para empaquetadores de distribuciones y pruebas de lanzamiento, `justfile` admite vendorización Cargo sin conexión (`vendor.tar` con `vendor/config.toml`, dejando `.cargo/config.toml` intacto) e instalaciones en etapa mediante `rootdir`, `DESTDIR` y `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Si modificas la arquitectura, las invariantes, las recetas o las definiciones de `.agents/`, actualiza únicamente `AGENTS.md` (manteniéndolo por debajo de 10 KB) y `.agents/` — nunca edites a mano `.claude/`, `.codex/`, `.opencode/` ni `opencode.jsonc` — y ejecuta después `just sync-agents && just verify-agents`.

---

## Convenciones de commits y Developer Certificate of Origin (DCO)

1. **Conventional Commits:** Antepón a los títulos de commit un tipo claro y un ámbito opcional:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Firma DCO (obligatoria):** Cada commit debe incluir un pie `Signed-off-by:` que certifique que tienes el derecho legal de contribuir el trabajo bajo las licencias de Pulse (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Mantén las solicitudes de incorporación centradas en un único objetivo, incluye pruebas unitarias para cambios en analizadores, configuración o estado de interfaz y documenta cualquier impacto de rendimiento sobre hilos en reposo, RSS o despertares de CPU.

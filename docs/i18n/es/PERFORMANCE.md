<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Auditoría de rendimiento y endurecimiento para lanzamiento

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <strong>Español</strong> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <a href="../pt-BR/PERFORMANCE.md">Português (Brasil)</a> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Este documento registra la auditoría en vivo de rendimiento de producción, llamadas al sistema, fugas de memoria/hilos y resiliencia en Pop!_OS COSMIC 26.04 para **Pulse v0.1.0** (`cosmic-ext-applet-pulse`). Cada cifra a continuación se midió empíricamente sobre hardware real dentro de `cosmic-panel`; nada ha sido estimado ni extrapolado.

---

## 1. Hardware de prueba, SO y entorno de compilación

| Componente | Valor verificado |
| :--- | :--- |
| **Sistema** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 núcleos / 24 hilos) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, controlador `595.104.02`, gestión PM PCI `active` / `control=on`) |
| **Memoria** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM (`zram0`) |
| **Pantalla** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **escala 200% HiDPI**) |
| **SO y núcleo** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Panel** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Compilador** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Versiones fijadas GUI / Runtime** | `libcosmic 1.0.0` y `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (renderizador por software `tiny-skia`, cero `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (solo Tokio), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Asignador / Protecciones de ejecución** | `mallopt(M_ARENA_MAX, 2)` al inicio, `malloc_trim(0)` al cerrar el panel emergente, `TOKIO_WORKER_THREADS=1` |

### Auditoría del binario release (`cargo build --release -p cosmic-ext-applet-pulse`)

Compilado con `[profile.release]` del espacio de trabajo: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` en x86_64).

| Métrica | Línea base previa al endurecimiento (`99d013f`) | Versión final (`86c0533`) | Delta |
| :--- | :--- | :--- | :--- |
| **Tamaño en disco (sin símbolos, con Fluent i18n)** | `21,453,792` B (`20.46 MiB`, 1,268 claves) | **`21,491,552` B (`20.50 MiB`, 1,276 claves)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Formato binario (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Idéntico |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **`.deb` nativo (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Verificado (`dpkg-deb -I/-c`) |
| **Bibliotecas dinámicas compartidas (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**cero** `libvulkan`, **cero** `libEGL`/`libGL`, **cero** `libnvidia-ml` enlazada en duro) | Cero deps nuevas |

> **Nota sobre la huella binaria:** Pese a incorporar el motor completo de presupuesto de espacio del panel (`pulse_config::budget`), la interfaz del Estudio de espacio de la barra superior (insignias `Oculto — sin espacio`, medidor de espacio en vivo, tarjetas de ancho de preajustes), la invalidación selectiva cuantizada de `TabChartCaches`, la liberación instantánea de FD por núcleo en `PackageOnly` (`86c0533`) y 8 nuevas claves Fluent, las primitivas de estilo compartidas (`widgets/primitives.rs`), el despacho unificado `ChartProgram` y `.sort_unstable_by` mantuvieron el crecimiento neto de release en **`+36.9 KiB` (`+0.18%`)**. Las mediciones completas en vivo de reposo/`strace`/20×/panel emergente abierto a continuación se registraron en `5e87307`, y la caída instantánea `114 → 83` de FD tras el cierre se comprobó puntualmente en 5 ciclos en vivo directamente sobre `86c0533`. Para consultar la huella de la posterior internacionalización de 11 idiomas de la Ola 1 y el endurecimiento tras `DeviceCapabilities` (binario de `22,417,632` B / `21.38 MiB`, `.deb` de `6,537,296` B / `6.23 MiB`, `14,289` claves validadas / `1,299` por idioma) junto con la auditoría en reposo cerrado en vivo bajo `de_DE.UTF-8`, consulta la [Sección 9](#9-huella-de-versión-con-internacionalización-en-11-idiomas-y-devicecapabilities).

---

## 2. Resumen ejecutivo — Objetivos de presupuesto frente a resultados medidos en vivo (`5e87307`)

| Categoría de auditoría | Presupuesto objetivo | Resultado medido en vivo (`5e87307`) | Estado |
| :--- | :--- | :--- | :---: |
| **Hilos en reposo cerrado (sin GPU / RTD3)** | `<= 8` hilos (`TOKIO_WORKER_THREADS=1`) | **`8` hilos** (`8` mín. / `8` máx. durante 120 s) | APROBADO |
| **Hilos en reposo cerrado (NVML en D0 activo)** | Documentar delta exacto en D0 activo | **`9` hilos** (`+1` hilo del controlador NVIDIA `cuda0000b00002d`) | APROBADO |
| **RSS en reposo cerrado (sin GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FD) | APROBADO |
| **RSS en reposo cerrado (NVML en D0 activo)** | Documentar delta exacto en D0 activo | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` delta del controlador NVIDIA; `464 kB` Shmem; `74` FD) | APROBADO |
| **Prueba cero NVML en GPU descartada por espacio** | Indicador GPU activo descartado carga `0 kB` NVML | **`0` mapeos `.so` NVIDIA/CUDA (`0 kB`)**, **`8` hilos**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FD | APROBADO |
| **CPU en reposo cerrado (120 s, sin GPU)** | `< 0.5%` de 1 núcleo | **`0.0833%`** de 1 núcleo (`10` ticks en `120.001 s` — **`-23.1%`** frente a la línea base de `0.1083%`) | APROBADO |
| **CPU en reposo cerrado (120 s, NVML en D0 activo)** | `< 0.5%` de 1 núcleo | **`0.1083%`** de 1 núcleo (`13` ticks en `120.001 s` — **`-13.4%`** frente a la línea base de `0.1250%`) | APROBADO |
| **Política de hilos `zbus 6`** | Cero hilos `async-io` / `blocking` de `zbus 6` | **Verificado vía `Cargo.lock` + `strace`**: `zbus 6.6.0` usa estrictamente Tokio; el único par `async-io` + `blocking-1` pertenece a `a11y` de `libcosmic` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | APROBADO |
| **Llamadas `execve` de subprocesos de telemetría** | `0` subprocesos de telemetría en `strace` | **`0`** en `62.67 s` Caso A y `32.64 s` Caso B en régimen estable (`0` subprocesos de telemetría durante la vida completa) | APROBADO |
| **Bucles de redibujado `timerfd` de alta frecuencia** | Cero bucles `timerfd` de 10–30 ms | **`0`** llamadas `timerfd_settime` en `62.67 s` Caso A y `32.64 s` Caso B en régimen estable | APROBADO |
| **Prueba de fugas 20× apertura/cierre** | `0` fugas de hilos/SHM/FD; bajada instantánea de FD y `malloc_trim(0)` | **20/20 verificado (`5e87307`) + comprobación puntual 5/5 de FD instantáneo (`86c0533`)**: `9 ↔ 10 ↔ 9` hilos, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FD de inmediato a `+0.3 s`** (`0` capturas transitorias `107`), `~12.2 MiB` recortados por cierre | APROBADO |
| **CPU con panel emergente abierto (440 px @ 200% HiDPI)** | Medición honesta en vivo en todas las vistas | **`2.53%`** Resumen (`-11.8%` frente a `2.87%`), **`1.00%`** en pausa (`0.25%` UI), **`0.58%–3.00%`** en las 7 pestañas (**GPU `-31.6%`**, **Discos `-46.4%`**, **Energía `-30.1%`**, **Memoria `-13.0%`**), **`0.60%`** Ajustes | APROBADO |
| **Prueba P0 de tortura por desbordamiento y orientación** | Cero bloqueos, cierres ni errores emergentes en `cosmic-panel` | **100% APROBADO**: los 5 preajustes + 8 módulos con fuente Grande (`1,511/540 px · 6 ocultos`) + `Top→Left→Bottom→Right→Top` con Ajustes abierto; PID del panel sin cambios `3710690`, `0` errores emergentes en registro | APROBADO |
| **Estrés: tema rápido / orientación / RON corrupto** | Cero cierres, cero pánicos, cero fugas de hilos/FD | **Todas APROBADAS**: 25 cambios de tema de COSMIC, 8 cambios de orientación del panel, recuperación de RON corrupto en arranque en frío y recarga en caliente | APROBADO |

---

## 3. Auditoría de reposo de 120 segundos con panel cerrado

Se registraron dos ventanas limpias de 120 segundos en reposo dentro de `cosmic-panel` en vivo con la cadencia predeterminada de sondeo cerrado de `2000 ms` (`closed_poll_ms = 2000`) y cero actividad sintética de ratón o teclado:

- **Caso A (barra superior sin GPU):** `PerformancePro` con los indicadores de CPU (minigráfico + temperatura del paquete), Memoria (% + barra) y Red activos — indicador de GPU omitido para que `PollMask` excluya `GPU_NVML` y nunca haga `dlopen` de `libnvidia-ml.so.1`. Representa sistemas sin GPU NVIDIA dedicada activa o portátiles híbridos con la dGPU suspendida en PCI D3cold.
- **Caso B (GPU NVIDIA en D0 activo):** Configuración predeterminada `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Memoria + Red) en el Bonobo WS con la RTX 5090 Laptop GPU mantenida en PCI D0 activo (`runtime_status = active`).

### Comparativa de memoria, hilos, FD y CPU en 120 s (`5e87307`)

| Métrica | Caso A: Sin GPU (`PID 3885161`) | Caso B: NVML en D0 activo (`PID 3886162`) | Delta NVML D0 activo | Base previa al endurecimiento (Caso A / Caso B) |
| :--- | :---: | :---: | :---: | :---: |
| **Duración de auditoría** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **CPU en reposo 120 s (1 núcleo)** | **`0.0833%`** (`10` ticks: `5u` + `5s`) | **`0.1083%`** (`13` ticks: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Cambios de contexto hilo principal / s** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(la línea base previa sumaba todos los hilos: `10.86` / `11.22 /s`)* |
| **VmRSS (inicio → final)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (montón privado / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (código compartido / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (indicador GPU más ancho) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Hilos (mín. / máx. / final)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Descriptores abiertos (mín. / máx. / final)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **`.so` NVIDIA/CUDA mapeadas (`smaps`)** | `0 kB` (`0` mapeos) | `5,628 kB` file RSS (`11` mapeos: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | Coste exacto del controlador | Idéntico |

### Prueba de cero NVML en GPU descartada por espacio (`PID 3884294`)

Para verificar que `pulse_config::TopBarConfig::required_poll_plan_for_fit` excluye `PollMask::GPU_NVML` siempre que un indicador de GPU **activado** al final de la barra se oculte por espacio con el panel cerrado, se inició Pulse desde cero con un diseño de 5 módulos en fuente `Grande` (`CPU | Memoria | Red | Almacenamiento | GPU`, donde `CPU` y `Memoria` agotan el límite de `540 px` del panel y el indicador `GPU` activado queda oculto por espacio):

| Métrica | Resultado medido (`PID 3884294`, estabilizado tras 6 ticks cerrados) | Veredicto |
| :--- | :--- | :---: |
| **Mapeos NVIDIA / CUDA / NVML en `/proc/<pid>/smaps`** | **`0` mapeos (`0 kB` tamaño virtual, `0 kB` RSS)** | **APROBADO — Cero `dlopen` de NVML** |
| **Hilos** | **`8`** (cero hilo auxiliar `cuda0000b00002d` lanzado) | **APROBADO** |
| **VmRSS / PSS / RssShmem / FD abiertos** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FD | **APROBADO** |

> **Por qué NVML en D0 activo añade ~20 MiB de RSS:** Incluso cuando el propio Pulse reserva cero búferes GPU, `libnvidia-ml.so.595.104.02` de NVIDIA arrastra `libcuda.so.595.104.02`, que mapea `5.50 MiB` de código compartido más `~16 MiB` de `.bss`/montón privado del controlador y crea un hilo de eventos `cuda0000b00002d`. Cuando el indicador de GPU está desactivado, descartado por espacio del panel o todas las GPU NVIDIA se encuentran suspendidas en PCI D3cold (`rtd3_sleep_guard = true`), Pulse omite por completo `Nvml::init()` — no se mapea ninguna biblioteca NVIDIA y el reposo cerrado se mantiene en **`8` hilos / `28.4–29.2 MiB` RSS (`24.1–24.9 MiB` PSS)**.
>
> **Nota honesta sobre RSS frente a la base previa a i18n:** En comparación con la línea base previa a i18n (`27.38 MiB` Caso A / `47.45 MiB` Caso B), el RSS cerrado en arranque en frío aumentó `~1.8 MiB` (`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) debido al catálogo de localización Fluent integrado de 1,276 claves y al estado de presupuesto de espacio y caché selectiva, mientras que **la CPU en reposo cerrado de 120 s cayó un `-23.1%` (Caso A) y un `-13.4%` (Caso B)** y la SHM cerrada de Wayland bajó entre **`-16` y `-24 kB`**.

---

## 4. Desglose completo de hilos `/proc/<pid>/task/*/comm`

Verificado mediante `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, traza de inicio `strace -f` de `clone3`/`prctl(PR_SET_NAME)` y el grafo de dependencias de `Cargo.lock`:

| # | `comm` del hilo | `wchan` (reposo) | Caso A (CPU 120 s) | Caso B (CPU 120 s) | Procedencia exacta y función |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` ticks) | `0.075%` (`9` ticks) | Bucle principal de eventos Wayland e interfaz `winit`/`iced`/`tiny-skia` |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Único trabajador del entorno Tokio (`TOKIO_WORKER_THREADS=1`); ejecuta el observador de `cosmic-config` y `zbus 6.6.0` diferido de nivel frío |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Hilo de protocolo Wayland `cosmic_panel_applet` de `libcosmic` / `sctk` `calloop` (verificado en `strace` recibiendo eventos de registro `cosmic_panel_applet`) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Hilo de dispositivo de datos Wayland `smithay-clipboard 0.8.0` lanzado por `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` ticks) | `0.042%` (`5` ticks) | Único hilo OS dedicado de telemetría de Pulse (`mpsc::recv_timeout` durmiendo limpiamente entre sondeos; cero hilos temporizadores extra) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Hilo adaptador AT-SPI2 de `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) observando `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Hilo del grupo bloqueante de `zbus 5.19.0` lanzado estrictamente por el hilo #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Hilo reactor `async-io` de `zbus 5.19.0` lanzado estrictamente por el hilo #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(no presente)* | `0.000%` (`0` ticks) | **Solo NVIDIA en D0 activo:** hilo interno de eventos del controlador `libcuda.so.595.104.02` para el bus PCI `0000:02` |
| 10 | `tokio-rt-worker` *(transitorio, solo panel emergente abierto)* | `ep_poll` | *(no presente)* | *(no presente)* | **Solo con panel emergente abierto:** hilo manejador Wayland `activation_token_subscription` de `libcosmic` (hereda el `comm` `tokio-rt-worker` vía `std::thread::spawn` desde Tokio); finaliza limpiamente con `token_tx = None` en cada cierre del panel emergente |

### Verificación de `zbus 6` exclusivamente con Tokio (`Cargo.lock`)

La inspección directa de `Cargo.lock` confirma que la pila D-Bus propia de Pulse tiene **cero** dependencias de `async-io` o `blocking`:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (depende ÚNICAMENTE de `zbus_macros`, `zbus_utils`; se ejecuta estrictamente en el único trabajador Tokio de Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (depende de `async-io` + `blocking`). Esta dependencia `a11y` aguas arriba de `libcosmic` es la única fuente de los hilos #6–#8.

### Verificación de `OwnedFd` persistentes de nivel rápido (Caso A, `55` FD)

La inspección de `/proc/3885161/fd` durante el Caso A confirma **cero** FD persistentes sobre buses `hwmon` lentos (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- `OwnedFd` persistentes de nivel rápido en `/proc` y `/sys`: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — únicamente el sensor del paquete), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` y nodos `{operstate,carrier}` por interfaz de red.
- FD de ejecución: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (todos desarmados), `3` `pipe`, `5` SHM/memfd.

---

## 5. Auditoría de llamadas al sistema en régimen estable con `strace`

Dado que Pop!_OS se distribuye con `kernel.yama.ptrace_scope = 1`, `strace -f -ttt -T` se ejecutó como proceso padre directo de `cosmic-ext-applet-pulse` dentro de `cosmic-panel` (100% conforme con YAMA sin `sudo`, preservando el descriptor heredado `WAYLAND_SOCKET`) en ejecuciones dedicadas independientes de las mediciones sin traza de 120 s de CPU. Se excluyeron los primeros `15.0 s` de arranque y preparación para aislar la verdadera actividad en régimen estable con el panel cerrado.

### Caso A — Reposo cerrado sin GPU (ventana estable de `62.67 s`: `t = 15.0 s .. 77.67 s`)

- **Llamadas al sistema totales:** `3,020` llamadas en `62.67 s` = **`48.19 llamadas/s`** entre los 8 hilos (frente a `48.45/s` en la línea base previa al endurecimiento)
- **`execve` / `execveat` en régimen estable:** **`0`** (cero subprocesos de telemetría durante la vida completa; los únicos `execve` de arranque fueron consultas de fuentes/portal de `winit-wayland`/`sctk-adwaita`: `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` en régimen estable:** **`0`**
- **`ioctl` NVML en régimen estable:** **`0`** (`0` descriptores `/dev/nvidia*` abiertos)

| Llamada al sistema | Llamadas (`62.67 s`) | Llamadas / s | Función |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Lecturas de telemetría con `OwnedFd` persistentes de nivel rápido |
| `futex` | 724 | 11.55 | Espera `mpsc::recv_timeout(2s)` de `pulse-poller` + sincronización mutex |
| `read` | 313 | 4.99 | Despertares eventfd/pipe (drenajes no bloqueantes `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | Armado del bucle de eventos `calloop` / `winit` |
| `epoll_pwait` | 251 | 4.01 | Esperas inactivas de interfaz principal + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Notificaciones de despertar por eventfd |
| `epoll_wait` | 140 | 2.23 | Esperas inactivas del trabajador Tokio + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Lecturas del socket Wayland |
| `brk` | 60 | 0.96 | Ajustes menores del montón glibc (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Envíos exactos de fotogramas Wayland del panel cerrado cada 2.0 s (`31` en `62.67 s`)** |
| `madvise` | 18 | 0.29 | Recuperación de páginas del montón |
| `openat` | 10 | 0.16 | **Nivel intermedio `/sys/class/net/<nic>/speed` una vez cada `6.0 s`** |
| `close` | 10 | 0.16 | Cierre correspondiente a la comprobación de velocidad NIC de nivel intermedio |
| `mprotect` | 2 | 0.03 | Actualizaciones de protección de páginas del asignador |

### Caso B — Reposo cerrado con NVML en D0 activo (ventana estable de `32.64 s`: `t = 15.0 s .. 47.64 s`)

- **Llamadas al sistema totales:** `1,849` llamadas en `32.64 s` = **`56.64 llamadas/s`** entre los 9 hilos (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` en régimen estable:** **`0`** | **`timerfd_settime` en régimen estable:** **`0`**
- **Cadencia `ioctl` de NVML (prueba ADR 0003):** **`2` llamadas en `32.64 s` (`0.061 /s`)** — confirmando empíricamente que, tras `3` muestras consecutivas de uso de GPU al `0%`, el **retroceso inactivo ADR 0003 de 15 segundos** reduce las consultas NVML en D0 activo de cada `2 s` a una vez cada `15 s` para que la gestión PCI runtime PM del núcleo pueda entrar en D3cold sin interrupciones.

---

## 6. Prueba de fugas en 20× aperturas y cierres del panel emergente

### Metodología

Ejecutada en vivo sobre una instancia limpia de Pulse `5e87307` con configuración predeterminada (`PID 3886162`, RTX 5090 en D0 activo habilitada) mediante `/dev/uinput` (puntero absoluto virtual `python3-evdev` bajo la ACL de sesión estándar, cero `root`/`sudo`) enviando clics reales de puntero Wayland a través de `cosmic-comp` → `cosmic-panel`, seguida de una comprobación puntual de 5 ciclos con caída instantánea de FD en la versión final `86c0533` (`PID 3917621`):
1. Mover el cursor a una coordenada neutra y hacer clic en el indicador de CPU de Pulse en el panel superior para abrir el panel emergente Bento de cristal esmerilado de `440 px`.
2. Verificar automáticamente el estado abierto (`RssShmem > 4,000 kB` y `Threads >= 10`), muestrear Abierto (`+1.5 s`) y registrar `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Hacer clic en el botón Cerrar (`×`) de la cabecera del panel emergente.
4. Verificar automáticamente el estado cerrado (`RssShmem < 1,000 kB` y `Threads == 9`), muestrear inmediatamente tras Cerrar (`+0.3 s` para `malloc_trim(0)`, cierre del hilo Wayland y liberación de FD) y tras estabilizar cerrado (`+1.5 s`), registrando `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Repetir durante **20 ciclos consecutivos** (`20/20` aperturas verificadas, `20/20` cierres verificados) y estabilizar `+5.0 s` en cerrado.

### Tabla de prueba de fugas (`PID 3886162`, posterior al endurecimiento `5e87307`)

| Punto de control | VmRSS | RssAnon | RssShmem | PSS | Hilos | FD abiertos (+0.3 s → +1.5 s) | Notas |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Línea base (0 aperturas, cerrado)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Estado cerrado en frío previo al panel emergente |
| **Ciclo 1 — Abierto** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` hilo de token, `+10.27 MiB` SHM 2× HiDPI, `zbus 6` diferido + FD `AllCores` |
| **Ciclo 1 — Cerrado** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` recuperados vía `malloc_trim(0)` + liberación SHM; `+9` FD únicos diferidos de `zbus 6` / nivel intermedio |
| **Ciclo 5 — Abierto** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Idénticos `10` hilos, `10,976 kB` SHM, `114` FD |
| **Ciclo 5 — Cerrado** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | `0` delta de hilos/SHM/FD frente al Ciclo 1 |
| **Ciclo 10 — Abierto** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Idénticos `10` hilos, `10,976 kB` SHM, `114` FD |
| **Ciclo 10 — Cerrado** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Meseta RSS en desaceleración (`+128 kB` en 5 ciclos) |
| **Ciclo 15 — Abierto** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Idénticos `10` hilos, `10,976 kB` SHM, `114` FD |
| **Ciclo 15 — Cerrado** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Solo `+32 kB` entre los ciclos 10 y 15 |
| **Ciclo 20 — Abierto** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Idénticos `10` hilos, `10,976 kB` SHM, `114` FD |
| **Ciclo 20 — Cerrado** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` fugas de hilos, `0 kB` de fuga SHM, `0` fugas de FD en los 20 ciclos** |
| **Estabilizado tras 20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 ciclos verificados; `+552 kB` totales Ciclo 1→20 (`-88 kB` más ajustado que la base `+640 kB`)** |

### Análisis de fugas
- **Cero fugas de hilos (`9 → 10 → 9` en 20/20 ciclos):** Demuestra que condicionar `activation_token_subscription` a `self.nav.popup` en `PulseApplet::subscription`, junto con liberar `self.token_tx = None` en `finish_popup_close()`, detiene limpiamente el hilo manejador de tokens de activación Wayland de `libcosmic` en cada cierre.
- **Cero fugas SHM de Wayland (`464 → 10,976 → 464 kB` en 20/20 ciclos):** La asignación completa del búfer emergente `softbuffer` de `10.27 MiB` se libera en cada `destroy_popup`.
- **Reconciliación instantánea de FD tras el cierre (`114 → 83` de inmediato a `+0.3 s`, verificado en `86c0533`):** En `5e87307`, los FD de superficie Wayland caían inmediatamente (`114 → 107` a `+0.3 s`) mientras `CpuCollector` cerraba sus 24 FD `coretemp` por núcleo en el siguiente barrido (`107 → 83` a `+1.5 s`). Tras `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` invocando `close_core_fds()` de inmediato sin esperar al siguiente sondeo), una comprobación puntual en vivo de 5 ciclos en `PID 3917621` confirmó **`114 → 83` FD inmediatamente a `+0.3 s` en `5/5` ciclos** (`0` capturas transitorias `107`, `9 ↔ 10 ↔ 9` hilos, `464 ↔ 10,976 ↔ 464 kB` SHM, PID de `cosmic-panel` inalterado `3710690`, `0` errores emergentes en registro). Cambiar a pestañas no térmicas (GPU, Discos, Memoria, Red, Energía, Ajustes) también reduce instantáneamente `114 → 90` FD.
- **Meseta asintótica de RSS mediante `malloc_trim(0)`:** El RSS cerrado cae **`~12.2 MiB`** inmediatamente en cada cierre. El delta residual de `+552 kB` desde el Ciclo 1 Cerrado (`52,300 kB`) hasta el Ciclo 20 Cerrado (`52,852 kB`) desacelera limpiamente (`+300 kB` en Ciclos 1–5 → `+128 kB` en 5–10 → `+32 kB` en 10–15 → `+92 kB` en 15–20) a medida que se estabilizan los búferes circulares de historial y las cachés de glifos de `cosmic-text`.

---

## 7. Pruebas de estrés de resiliencia

### 7.1 Cambios rápidos de tema de COSMIC
Se alternaron en vivo las configuraciones de tema del escritorio (`com.system76.CosmicTheme.{Mode,Dark,Light}`) entre **Claro**, **Oscuro**, **Alto Contraste (`is_high_contrast = true`)**, **Cristal esmerilado No/Sí (`frosted_applets = false/true`, `frosted = Low/High`)** y **Acento personalizado (`#FF9F1CFF` Ámbar / `#2EC4B6FF` Esmeralda)** en el panel en vivo `PID 3509237` (25 transiciones rápidas en total en 2 tandas de verificación, separadas `0.7–0.8 s`):
- **Recuento de cierres inesperados / reinicios:** `0` (`same_pid = true` en las 25 transiciones)
- **Estabilidad de hilos / FD / SHM:** Sólidos `9` hilos, `74` FD y `488 kB` SHM durante cada cambio
- **Envolvente RSS:** `48,916 kB` base → `49,016 kB` tras restaurar (`+100 kB` en total tras 25 recargas completas de tema)

### 7.2 Cambios de orientación del panel Horizontal ↔ Vertical
Se cicló `com.system76.CosmicPanel.Panel/v1/anchor` en vivo por `Top → Left → Bottom → Right → Top` durante 2 rondas completas (`8` transiciones, `1.5 s` de permanencia en cada una) sobre `PID 3509237`:
- **Recuento de bloqueos / fallos de diseño:** `0` (`same_pid = true` en las 8 transiciones)
- **Estabilidad de recursos:** Idénticos `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` hilos y `74` FD en cada orientación horizontal y vertical.

### 7.3 Recuperación ante configuración RON corrupta y parcial
1. **Prueba de corrupción en arranque en frío:** Se detuvo Pulse y se escribieron archivos RON dañados en `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`:
   - `top_bar`: truncado a mitad de estructura (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: sintaxis malformada (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: discordancia de tipo (`"not_a_u64_interval"`)
   - `units`: clave parcial **válida** (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Resultado:** Pulse arrancó en frío limpiamente (`PID 3540951`), aplicó los valores predeterminados de `PerformancePro` para las claves corruptas mientras **preservaba `units` válido** (verificado visualmente mostrando `°F` y `Kbps` en el panel en vivo) y operó con estabilidad durante una prueba de 10 s (`0.10%` CPU, `48,752 kB` RSS, `9` hilos, `74` FD, cero pánicos en `journalctl`).
2. **Prueba de corrupción en recarga en caliente:** Mientras `PID 3540951` estaba en ejecución, se escribieron `alerts` inválido (`CORRUPT_HOT_WRITE(((`) y `open_poll_ms` desbordado (`42949672959999999999999999`) directamente en `v1/`.
   - **Resultado:** Cero cierres (`same_pid = true`), constantes `9` hilos y `74` FD, `48,884 kB` RSS, cero pánicos en `journalctl`.

### 7.4 Prueba P0 de tortura por desbordamiento y bloqueo de orientación (`5e87307`)
Con `X-OverflowMinSize=1` instalado y `cosmic-panel` PID `3710690` en vivo, se abrió el panel emergente de Pulse en **Ajustes → Barra** y se mantuvo abierto de forma continua durante:
1. Los **5 preajustes de un clic** (*Minimalista*, *Rendimiento Pro*, *Monitor térmico*, *Barra de energía*, *Solo microanillos*) pulsados en vivo en secuencia.
2. Un **diseño de estrés de 8 módulos con fuente `Grande`** (`1,511 / 540 px · 6 ocultos por espacio`), confirmando visualmente el descarte activo en la barra superior (`2/8` indicadores ajustados limpiamente dentro del límite de `540 px`) y las insignias ámbar `Oculto — sin espacio` en vivo dentro de Ajustes.
3. Ciclo completo de las **4 orientaciones del panel en vivo** (`Top → Left → Bottom → Right → Top`) mientras Ajustes permanecía abierto.
4. Comprobación de respuesta posterior a la tortura: el reloj del panel avanzó con normalidad (`03:48:59 → 03:49:01`) y hacer clic en Pulse alternó limpiamente el panel emergente (`4,304 ↔ 14,816 kB` SHM).
- **Resultado: 100% APROBADO.** El PID `3710690` de `cosmic-panel` jamás cambió, `journalctl --user` registró **`0`** mensajes `No parent surface found for popup` y **`0`** `surface missing from known popups`, y no ocurrió ningún bloqueo ni cierre del applet.

---

## 8. Análisis de CPU con panel emergente abierto y `Autosize` de `libcosmic` (`5e87307`)

Medido en vivo sobre `PID 3886162` (`440 px` de ancho lógico = `880 px` físicos a escala 200% HiDPI, cristal esmerilado activado, RTX 5090 en D0 activo, `open_poll_ms = 1000`), manteniendo el cursor neutro en `(40, 1200)` para eliminar tráfico de paso de cursor, comparado directamente con la línea base previa al endurecimiento `99d013f`:

| Vista del panel emergente | Ventana | CPU tras endurecimiento (`5e87307`) | Base previa al endurecimiento | Delta | UI principal / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Hilos / FD |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Resumen (en vivo 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Resumen (en pausa 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **Pestaña CPU (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **Pestaña GPU (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Pestaña Sensores / Ventiladores (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Pestaña Discos (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Pestaña Memoria (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Pestaña Red (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Pestaña Energía (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Estudio de ajustes** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Cerrado tras pestañas (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Análisis honesto de la CPU con panel emergente abierto y `Autosize` de `libcosmic`
1. **Mejoras sustanciales por caché selectiva en pestañas de detalle y Resumen:** Sustituir `clear_all()` ciego en cada tick de 1 Hz por la invalidación selectiva cuantizada `TabChartCaches` por pestaña activa, limitar `OverviewChartCaches` a `TabId::Overview`, agrupar por lotes el relleno de la matriz por núcleo y compactar tramos planos en los minigráficos redujo la CPU en vivo un **`-46.4%` en Discos (`1.25% → 0.67%`)**, **`-31.6%` en GPU (`1.58% → 1.08%`)**, **`-30.1%` en Energía (`0.83% → 0.58%`)**, **`-13.0%` en Memoria (`1.92% → 1.67%`)**, **`-11.8%` en Resumen (`2.87% → 2.53%`, `-22.5%` en el hilo UI)** y **`-6.8%` en Sensores (`2.50% → 2.33%`)**, manteniendo el **Estudio de ajustes completamente estable en `0.60%`** pese a añadir el visualizador en vivo del presupuesto de espacio.
2. **Cero bucle desbocado de redibujado `Autosize` en reposo:** En `libcosmic@3479b2fd`, `popup_container()` envuelve el panel emergente en `Autosize` (`src/widget/autosize.rs`), y `iced/winit/src/lib.rs:1423–1467` inyecta `Event::Wayland(RequestResize)` en cada pasada de actualización de ventana activa, comparando `requested_size.cast::<u32>()` frente a las dimensiones físicas de la superficie. Pausar la telemetría en vivo de Resumen reduce el hilo UI principal de `2.07%` a **`0.25%`** (3 ticks en `12.0 s`), confirmando que el diseño fijo de `440 px` de Pulse (`POPUP_TARGET_WIDTH`) nunca desencadena un bucle de realimentación de configuración y redimensionado.
3. **De dónde procede el `~2.1%` restante de coste UI en Resumen en vivo:** Dado que Pulse desactiva deliberadamente `wgpu` para evitar `~150–300 MiB` de RSS de contexto GPU Vulkan/Mesa dentro de un applet de panel, cada actualización de telemetría a `1 Hz` rasteriza en CPU el panel translúcido Bento de cristal esmerilado de `440×~750` lógicos (`880×~1500` físicos @ 200% HiDPI) mediante `iced_tiny_skia`, realiza una pasada de disposición `Autosize` y transfiere el resultado vía `softbuffer` SHM. Como `libcosmic` solo mantiene viva la superficie emergente mientras la persona usuaria la inspecciona activamente, el impacto sobre el escritorio regresa a **`0.083%–0.108%`** en el instante en que el panel emergente se cierra.
4. **La compuerta de recursos por pestaña activa funciona de extremo a extremo:** Cambiar desde Resumen/CPU/Sensores (`114` FD) hacia GPU, Discos, Memoria, Red, Energía o Ajustes libera inmediatamente los 24 FD `coretemp` de `AllCores` (`114 → 90` FD), y `pulse-poller` desciende a `0.08%` en las pestañas que no escanean `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Huella de versión con internacionalización en 11 idiomas y `DeviceCapabilities`

Tras la línea base de 1 idioma (`86c0533`), Pulse completó dos hitos finales de v0.1.0 con **cero cambios de dependencias en `Cargo.lock`** (`cargo-sources.json` de Flatpak sin modificaciones):

1. **Localización en 11 idiomas de la Ola 1 (`cf39170` / `176def4`):** Añadidos 10 catálogos LTR Fluent completos (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; hito histórico de `14,036` claves integradas totales / `1,276` por idioma), metadatos `.desktop` localizados y refinamientos de auditoría visual en vivo a 440 px.
2. **Endurecimiento entre dispositivos `DeviceCapabilities` y AppStream Metainfo en 11 idiomas (`5505ec6`..`1e0aec7`):** Añadidos el modelado `DeviceCapabilities` con cero llamadas al sistema, el presupuesto de barra superior consciente de visibilidad (`fit_top_bar_to_budget_with_visibility`), endurecimiento de recolectores Zswap/doble batería/DRM/ARM64, renombre de la pestaña `Sensores`, estados adaptables `Ahorro de energía` y `Pantalla por software`, `metainfo.xml` en 11 idiomas y `+23` claves Fluent netas por idioma (**`14,289` claves validadas en total; `1,299` por idioma**).

### Progresión de huella del binario release y del paquete `.deb`

| Métrica | Base de 1 idioma (`86c0533`) | Ola 1 en 11 idiomas (`1,276` claves/idioma) | Final v0.1.0 (`1,299` claves/idioma, `1e0aec7`) | Delta frente a base de 1 idioma |
| :--- | :---: | :---: | :---: | :---: |
| **Binario sin símbolos (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Los catálogos FTL integrados residen en `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **SHA-256 del binario** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Verificado (`just build-release`) |
| **`.deb` nativo (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Bibliotecas dinámicas compartidas (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Idénticas | **Idénticas (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Cero deps nuevas |

> **Coste incremental tras `DeviceCapabilities`:** Frente a la compilación de 11 idiomas de la Ola 1 (`22,297,312` B binario / `6,489,756` B `.deb`), el motor entre dispositivos `DeviceCapabilities`, los recolectores endurecidos, los estados de interfaz adaptables, `+253` claves Fluent en 11 idiomas (`14,036 → 14,289`) y `metainfo.xml` AppStream en 11 idiomas añadieron tan solo **`+120,320` B (`+117.50 KiB`, `+0.54%`)** al binario release sin símbolos y **`+47,540` B (`+46.43 KiB`, `+0.73%`)** al paquete `.deb` comprimido.

### Comprobación puntual en vivo en idioma distinto del inglés (`de_DE.UTF-8`, arranque en frío, 25 s estrictamente cerrado)

Medido en vivo en el mismo Bonobo WS dentro de `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, configuración predeterminada `PerformancePro` con RTX 5090 en D0 activo, `25 s` estrictamente cerrado):

| Métrica | En vivo `de_DE.UTF-8` (`PID 1881378`) | Base D0 activo de 1 idioma (Caso B) | Delta |
| :--- | :---: | :---: | :---: |
| **Estado de GPU** | RTX 5090 en D0 activo (`0000:02:00.0`, `active`/`on`, 11 mapeos) | RTX 5090 en D0 activo (11 mapeos) | Idéntico |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Hilos / FD abiertos** | **`9` hilos / `74` FD** | `9` hilos / `74` FD | **`0` / `0`** |

> **Confirmación de montón de un solo idioma:** El modesto delta de **`+844 kB`** en `RssAnon` confirma que `LANGUAGE_LOADER` analiza en memoria únicamente el catálogo Fluent activo distinto del inglés más el respaldo en inglés — nunca los 11 catálogos integrados. Las auditorías visuales en vivo de `de`, `ru`, `zh-Hans` y `ja` dentro de `cosmic-panel` (PID del panel sin cambios `3710690`, `0` errores emergentes en registro, 12/12 vistas verificadas tras `cf39170` y `176def4`) confirmaron cero recortes ni saltos de línea indeseados a 440 px.

---

## 10. Comandos de auditoría reproducibles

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

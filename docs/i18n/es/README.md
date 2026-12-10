<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Icono de Pulse" />

# Pulse

**Monitor de telemetría de hardware y sensores para el escritorio COSMIC™**

*Indicadores de barra superior sin saltos · Panel Bento de cristal esmerilado de 440 px · 7 pestañas de diagnóstico · NVML seguro para RTD3 · Estrictamente de solo lectura*

[![Versión](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Licencia: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Destino: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 idiomas · 14 289 claves](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#idiomas-compatibles)
[![Cero wgpu · Estrictamente de solo lectura](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#garantía-estrictamente-de-solo-lectura-y-privilegios-mínimos)
[![Reposo 0.083% CPU · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | **Español** | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Galería](#galería-visual) · [¿Por qué Pulse?](#por-qué-pulse) · [Arquitectura](#arquitectura) · [Rendimiento](#presupuesto-de-rendimiento-verificado-en-vivo) · [Instalación](#instalación-e-inicio-rápido) · [Contribuir](#contribución-y-desarrollo)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) es un applet de panel de monitorización de telemetría de hardware y sensores, estrictamente de solo lectura y desarrollado desde cero, creado de forma nativa en Rust para **Pop!_OS COSMIC™ 26.04+** mediante `libcosmic` y `cosmic-config`.

Combina una **barra superior componible sin saltos**, un **Resumen Bento de cristal esmerilado de 440 px**, **7 pestañas de diagnóstico en profundidad**, un **Estudio de ajustes y color integrado** y un **motor de telemetría Linux de 3 niveles consciente del bus** — diseñado desde su base para permanecer silencioso cuando el panel emergente está cerrado (`0.083%` de CPU en reposo, `29.16 MiB` de RSS, `8` hilos) sin inicializar nunca `wgpu`, sin lanzar subprocesos de telemetría y sin despertar una GPU dedicada suspendida en D3cold.

---

## Galería visual

<table>
  <tr>
    <th width="50%">Tema oscuro — Resumen Bento de cristal esmerilado</th>
    <th width="50%">Tema claro — Adaptación nativa a COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Resumen Bento de cristal esmerilado de Pulse en el tema oscuro de COSMIC" />
      <br />
      <sub>Indicadores de barra superior en vivo sin saltos, matriz por núcleo de CPU de 24 núcleos, tarjeta multi-GPU, medidores duales de RPM de ventiladores, temperaturas DDR5/NVMe, anillo segmentado de RAM con relación ZRAM y resumen de almacenamiento SMART.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Resumen Bento de cristal esmerilado de Pulse en el tema claro de COSMIC" />
      <br />
      <sub>Sigue en tiempo real los temas Claro, Oscuro y Alto Contraste de COSMIC, el color de acento y el desenfoque de cristal esmerilado del compositor mediante superficies nativas <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Diagnóstico multi-GPU y protección RTD3 D3cold</th>
    <th>Análisis detallado de Sensores y Ventiladores</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Pestaña de diagnóstico multi-GPU de Pulse" />
      <br />
      <sub>Selector instantáneo entre NVIDIA NVML y DRM de Intel/AMD con desglose de VRAM, consumo/límite de potencia, frecuencias, tráfico PCIe TX/RX desacoplado y protección de suspensión PCI D3cold sin despertares.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Pestaña de diagnóstico de Sensores y Ventiladores de Pulse" />
      <br />
      <sub>Medidores semicirculares de RPM con botón rápido de fijado en la barra superior y un árbol completo de Linux <code>hwmon</code> agrupado por chip que cubre ventiladores, núcleos de CPU, módulos DDR5 DIMM, unidades NVMe y Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Estudio de espacio de la barra superior</th>
    <th>Estudio de color RGBA / HSVA en 3 niveles y WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Estudio de espacio de la barra superior de Pulse" />
      <br />
      <sub>Vista previa inerte en vivo de la barra superior, medidor de espacio en píxeles en tiempo real (<code>483 / 540 px · Cabe</code>), 5 preajustes de un clic sensibles a la orientación y compositor de módulos por prioridad con descarte automático por desbordamiento.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Estudio de color RGBA en 3 niveles y WCAG 2.1 de Pulse" />
      <br />
      <sub>Deslizadores HSVA/RGBA nativos en el panel emergente, editor hexadecimal <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, insignia de contraste WCAG 2.1 en vivo (<code>AAA 7.1:1</code>), muestras seleccionadas y paquetes de tema compartibles en RON/JSON.</sub>
    </td>
  </tr>
</table>

---

## ¿Por qué Pulse?

### Barra superior componible sin saltos y presupuesto de espacio
- **Paneles horizontales y verticales nativos:** Ajusta dinámicamente iconos y espaciado mediante `suggested_size(bool)` y `suggested_padding(bool)` en paneles y docks de COSMIC situados arriba, abajo, a la izquierda o a la derecha.
- **Ranuras deterministas de ancho fijo:** `estimate_slot_width_px` reserva ranuras horizontales estables para que las métricas en vivo nunca desplacen los applets vecinos, mientras el filtrado por cambios de `PanelRenderKey` omite redibujados Wayland siempre que el texto y los minigráficos no hayan variado.
- **Protección contra desbordamiento adaptable:** Declara `X-OverflowMinSize=1` y calcula un `TopBarFitPlan` ordenado por prioridad (`fit_top_bar_to_budget_with_visibility`), ocultando los indicadores finales de forma elegante cuando el espacio del panel se estrecha — y podando sus recolectores para que un indicador de GPU oculto por espacio mapee **`0 kB`** de NVML.

### Resumen Bento de cristal esmerilado de 440 px y adaptación entre dispositivos
- **Auténtico cristal esmerilado de COSMIC:** Se abre exclusivamente mediante `Action::Surface(app_popup / destroy_popup)` para obtener desenfoque nativo del compositor Wayland y recorte de esquinas `radius_m`, ampliado de forma uniforme a `440 px` para que la cuadrícula Bento de 2 columnas y el Estudio de color nunca se recorten.
- **Adaptación al hardware real (`DeviceCapabilities`):** Deduce automáticamente las capacidades del equipo a partir de las capturas en vivo con cero llamadas al sistema adicionales — adaptándose con naturalidad a estaciones de trabajo multi-GPU, portátiles híbridos, equipos sin ventiladores, placas ARM64 y máquinas virtuales (gestionando `Zswap`, perfiles de `Ahorro de energía`, `Pantalla por software`, agrupación en 64 barras para CPU de `>64` núcleos, medidores compactos de ventiladores de 5 dígitos e indicadores de hardware ausente que consumen `0 px`).

### Multi-GPU seguro para RTD3 y telemetría sin subprocesos
- **Nunca despierta GPU dedicadas suspendidas:** Comprueba `/sys/bus/pci/devices/<bdf>/power/runtime_status` *antes* de `Nvml::init()` y antes de cada consulta, espacia el sondeo de las GPU inactivas (uso al `0%`) con un retroceso ADR 0003 de 15 segundos tras 3 muestras inactivas, filtra picos de consumo tras despertar y aplica un desmontaje seguro en D3cold (`mem::forget`) para que Pulse jamás despierte una GPU NVIDIA suspendida al sondear ni al salir.
- **Cero subprocesos de telemetría:** Lee `/proc`, `/sys`, `libnvidia-ml.so.1` protegida por RTD3 y D-Bus con `zbus 6` exclusivamente sobre Tokio directamente en Rust con seguridad de memoria — cero invocaciones a `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` ni intérpretes de comandos.

### Alertas sin permisos extra, compatibilidad con entornos aislados y 11 idiomas
- **Notificaciones por umbral priorizando el portal:** Evalúa reglas integradas de CPU (uso y temperatura), GPU (uso y temperatura), RAM, Swap, capacidad de disco y batería baja — además de reglas personalizadas para sensores `hwmon` (temperaturas y ventiladores) — con bandas de histéresis y tiempos de espera, enviando alertas mediante `org.freedesktop.portal.Notification` sin permisos adicionales (con respaldo nativo en `org.freedesktop.Notifications`).
- **Integración cuidada con Flatpak:** Almacena en caché el estado del entorno aislado una sola vez mediante `OnceLock`, muestra avisos limpios de cristal esmerilado en las vistas restringidas por el entorno aislado (PID y montajes del anfitrión) y abre `cosmic-monitor` (o un `system_monitor_command` personalizado, mediante `flatpak-spawn --host` en Flatpak) con tokens de activación XDG de Wayland y recolección sin procesos zombi mediante `pidfd_open` + `AsyncFd`.

> [!TIP]
> Haz clic en cualquier tarjeta de resumen de la cuadrícula Bento en **Resumen** para saltar directamente a su pestaña de diagnóstico en profundidad — o configura el comportamiento al hacer clic y la visibilidad de cada indicador en **Ajustes → Barra**.

<details>
<summary><strong>Explorar las 7 pestañas de diagnóstico en profundidad</strong></summary>

1. **CPU:** Minigráfico de área conmutable entre `60s` y `5m`, desglose de uso en usuario/sistema/espera E/S, matriz de barras por núcleo (agrupando limpiamente estaciones de trabajo de `>64` núcleos en 64 barras) con respaldo térmico para `coretemp` dispersos/híbridos y plataformas ARM64, gobernador/EPP/frecuencias de `cpufreq`, carga media y los 5 procesos con más uso de CPU.
2. **GPU:** Selector multi-GPU (NVIDIA NVML + DRM de Intel/AMD), insignia RTD3 `Suspendida (D3)`, detección de `Pantalla por software` (`simpledrm`, `virtio_gpu`, `vmwgfx`), frecuencias, consumo y límite de potencia, VRAM/GTT, temperaturas de punto caliente y memoria, tráfico `PCIe` TX/RX desacoplado y uso opcional por motor DRM mediante `/proc/<pid>/fdinfo` del mismo UID.
3. **Sensores:** Franja superior rápida de ventiladores con medidores semicirculares de RPM (incluyendo RPM objetivo y estado de fallo), lecturas de ciclo PWM, botones de un clic **Fijar en la barra** y árbol completo de chips Linux `hwmon` agrupados (`coretemp`, `acpi_fan`, módulos DDR5 `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` de GPU).
4. **Discos:** Minigráficos de doble serie Lectura/Escritura por dispositivo, correlación de discos físicos con `dm_name` para LUKS/LVM/RAID, diagnósticos de salud SMART NVMe/ATA vía `UDisks2` (`TtlCache` de `60 s` con actualización manual en un clic) y barras de capacidad de sistemas de archivos locales (excluyendo ruido de montajes remotos o de enlace en Flatpak).
5. **Memoria:** Gráfico circular segmentado Usada/Caché/Libre de RAM, historial de `60s` / `5m`, relación de compresión y ahorro de `ZRAM`, telemetría Linux `Zswap`/`Zswapped`, dispositivos de Swap en disco y los 5 procesos con más uso de RAM.
6. **Red:** Resumen físico agregado de RX/TX, filtros de interfaces Virtuales/Contenedores y VPN/Tailscale, minigráficos de doble serie por interfaz, totales de bytes por sesión y desde el inicio, contadores de errores/descartes y metadatos condicionales de `NetworkManager` para SSID Wi-Fi, señal y tasa negociada.
7. **Energía:** Estado de corriente alterna (CA), potencia de carga/descarga para una o dos baterías, tiempo restante, salud y ciclos de carga (con precisión en Wh mediante `voltage_min_design` nominal), umbrales de carga de solo lectura, consumo de GPU y perfil activo en vivo de `system76-power` / `UPower.PowerProfiles` (`Rendimiento`, `Equilibrado`, `Ahorro de energía`) junto con el modo gráfico conmutable.

</details>

<details>
<summary><strong>Explorar los 5 preajustes de diseño de barra superior de un clic</strong></summary>

Cada preajuste está calibrado para encajar con holgura dentro del límite predeterminado de `<= 500 px` por ala del panel de COSMIC:

| Preajuste | Ancho predeterminado | Módulos incluidos | Ideal para |
| :--- | :---: | :--- | :--- |
| **Minimalista** | `123 px` | CPU % · Memoria % *(Sin borde)* | Paneles ultracompactos y docks estrechos |
| **Rendimiento Pro** *(Predeterminado)* | `483 px` | Minigráfico CPU + % + °C paq. · GPU % + °C · Barra de Memoria + % · Red ↓/↑ | Estaciones de trabajo, juegos y uso diario |
| **Monitor térmico** | `427 px` | CPU % + °C paq. · GPU °C + W · RPM máx. de ventilador · Almacenamiento L/E *(Individual)* | Refrigeración, temperaturas y E/S de disco |
| **Barra de energía** | `498 px` | CPU % + °C · GPU %/D3 · Memoria % · Almacenamiento L/E · Red ↓/↑ · Batería % + W *(Pequeña)* | Portátiles y estaciones con telemetría completa |
| **Solo microanillos** | `146 px` | Anillos radiales para CPU · GPU · Memoria · Batería *(Batería se oculta automáticamente en sobremesa)* | Barras superiores densas estilo icono |

</details>

<details>
<summary><strong>Explorar el Estudio de color en 3 niveles y las 13 paletas seleccionadas</strong></summary>

Abre **Ajustes → Colores** para personalizar cada capa visual directamente dentro del panel emergente de 440 px:

- **Nivel 1 — 13 paletas seleccionadas:** *Nativo del sistema (acento vivo)*, *Turquesa y ámbar*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Mapa térmico*, *Monocromo* y *Neón cyberpunk*.
- **Nivel 2 — Ajustes por módulo y por elemento:** Afina de forma independiente 9 elementos de color y opacidad alfa de relleno (de forma global o por módulo) en los 8 dominios `ModuleId` (**CPU**, **GPU**, **Memoria**, **Térmico**, **Ventilador**, **Almacenamiento**, **Red**, **Batería**).
- **Nivel 3 — Estudio RGBA / HSVA / HEX y guardia WCAG 2.1:** Ajusta los deslizadores de Tono/Saturación/Brillo/Alfa, pega códigos hexadecimales `#RRGGBB` / `#RRGGBBAA`, alterna entre modo Sólido y rampas de umbral Normal→Aviso→Crítico, activa la guardia automática de contraste **WCAG 2.1 AA / AAA** y exporta o importa paquetes de tema validados en **RON** o **JSON** (limitados a `64 KiB`).

</details>

---

## Arquitectura

Pulse aplica límites estrictos entre crates en tiempo de compilación para que los recolectores de hardware y los modelos de configuración permanezcan completamente desacoplados, verificables sin interfaz gráfica y aislados de los toolkits de UI:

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
> **¿Por qué cero `wgpu`?** Activar `wgpu` con Vulkan/Mesa dentro de un applet de panel Wayland de larga duración suele añadir `~150–300 MiB` de RSS residente de controladores y contexto, además de despertar GPU dedicadas. Pulse renderiza con nitidez mediante rasterización por software `iced_tiny_skia`, manteniendo la memoria con el panel cerrado por debajo de `30 MiB` de RSS (`24.9 MiB` de PSS) y liberando de inmediato el búfer SHM HiDPI completo de `10.27 MiB` en cada cierre.

---

## Presupuesto de rendimiento verificado en vivo

Todas las mediciones siguientes se registraron en vivo dentro de Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` en un **System76 Bonobo WS** (Intel Core Ultra 9 275HX de 24 núcleos, GPU portátil NVIDIA GeForce RTX 5090 con controlador `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). La metodología completa, la relación de hilos `/proc/<pid>/task/*/comm`, las tablas de llamadas al sistema `strace -c`, la prueba de fugas de 20 ciclos y los comandos de auditoría reproducibles están documentados en [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

| Métrica | Presupuesto objetivo | Resultado medido en vivo | Notas |
| :--- | :--- | :--- | :--- |
| **Tamaño del binario release** | Compacto, cero bibliotecas GPU | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, sin símbolos (incl. 11 idiomas Fluent / `14,289` claves y `DeviceCapabilities`, `+4.31%` frente a la base de 1 idioma; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` enlaza solo `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Hilos en reposo cerrado (sin GPU / RTD3)** | `<= 8` hilos | **`8` hilos** (`8` mín. / `8` máx.) | `TOKIO_WORKER_THREADS=1`, un único hilo OS `pulse-poller`; `0` bibliotecas NVIDIA/CUDA mapeadas |
| **Hilos en reposo cerrado (NVML en D0 activo)** | Documentar delta exacto | **`9` hilos** | `+1` hilo del controlador NVIDIA `cuda0000b00002d` cuando la dGPU permanece en PCI D0 activo |
| **GPU descartada por espacio con cero NVML** | GPU descartada omite NVML | **`0 kB` NVML / `8` hilos** | Un indicador de GPU activo oculto al final por espacio del panel mapea `0` archivos `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS en reposo cerrado (sin GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD; glibc `M_ARENA_MAX=2` |
| **RSS en reposo cerrado (NVML en D0 activo)** | Documentar delta exacto | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | Delta del controlador NVIDIA de `+20.09 MiB` (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **CPU en reposo cerrado (120 s)** | `< 0.5%` de 1 núcleo | **`0.083%`** sin GPU / **`0.108%`** D0 activo | **`-23.1%`** / **`-13.4%`** frente a la línea base previa al endurecimiento con cadencia cerrada de `2 s` |
| **Higiene en régimen estable con `strace`** | `0` `execve`, `0` bucles `timerfd` | **`0` `execve` de telemetría**, **`0` `timerfd_settime`** | `48.19` llamadas/s sin GPU (`888` `pread64` frente a `10` `openat` en `62.7 s`); solo **`2` `ioctl` NVML en `32.6 s`** (retroceso ADR 0003 de 15 s) |
| **Prueba de fugas 20× apertura/cierre** | `0` fugas | **`0` fugas de hilos, SHM ni FD** (20/20) | `9 ↔ 10 ↔ 9` hilos, `464 ↔ 10,976 ↔ 464 kB` SHM, bajada instantánea `114 → 83` FD a `+0.3 s` (`5/5` verificado en `86c0533`); `~12.2 MiB` recortados por cierre |
| **CPU con panel emergente abierto (440 px @ 200% HiDPI)** | Medición honesta en vivo | **`2.53%`** Resumen (`1 Hz`, **`-11.8%`**) | En pausa (`0 Hz`): `1.00%` (`0.25%` UI); 7 pestañas: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Discos `-46.4%`**, **Energía `-30.1%`**); Ajustes: **`0.60%`** |
| **Pruebas de estrés P0 de desbordamiento y resiliencia** | Cero bloqueos / cierres / pánicos | **Todas APROBADAS** | Los 5 preajustes + 8 módulos con fuente Grande (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` con Ajustes abierto (`0` errores de panel/emergente), además de 25 cambios de tema y recuperación de RON corrupto |

> [!NOTE]
> **Transparencia sobre hilos:** La pila D-Bus propia de Pulse (`zbus 6.6.0`) funciona estrictamente sobre Tokio con cero dependencias de `async-io`/`blocking`; el único par `async-io` + `blocking-1` pertenece exclusivamente a `a11y` de `libcosmic` (`accesskit_unix@6c20249` → `zbus 5.19.0`). Consulta [`docs/PERFORMANCE.md`](./PERFORMANCE.md) para ver la lista completa de hilos.

### Comparativa honesta del ecosistema

Cada monitor siguiente responde a un escritorio o filosofía de diseño distinta. Esta es una comparativa arquitectónica honesta de dónde encaja Pulse:

| Capacidad | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Applets ligeros de COSMIC** *(p. ej. `minimon`, basados en `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Escritorio objetivo** | Pop!_OS COSMIC™ 26.04+ nativo (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Panel de COSMIC™ (`libcosmic`) |
| **Renderizador / Inicio GPU** | Renderizado por software `tiny-skia` (sin la característica `wgpu` habilitada) | Compositor de GNOME Shell (Clutter/Cogl) | Habitualmente `libcosmic` por defecto (`wgpu` / inicio Vulkan) o texto mínimo |
| **Ajuste de hilos y montón en ejecución** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Se ejecuta dentro del proceso JS de `gnome-shell` | Habitualmente entorno Tokio por defecto escalado por núcleos |
| **Recolección de telemetría** | Rust en 3 niveles consciente del bus (`Hot` `OwnedFd`+`pread64` / `Warm` bajo demanda / `ColdPush` D-Bus) | GJS + `libgtop` + sondas CLI/sysfs periódicas | Habitualmente capturas del crate `sysinfo` |
| **Cero subprocesos de telemetría** | Sí — estrictamente cero shells ni herramientas CLI | Parcial (herramientas auxiliares como `nvidia-smi` / `sensors` en algunos motores) | Generalmente sí (vía `sysinfo`) |
| **Protección NVIDIA RTD3 D3cold** | Compuerta PCI `runtime_status` previa a init + retroceso inactivo ADR 0003 de 15 s + desmontaje seguro D3cold | Sondeo configurable / herramienta externa | A menudo ausente o despierta la dGPU al sondear |
| **Diagnóstico profundo y sensores** | Resumen Bento de cristal esmerilado de 440 px + 7 pestañas (incl. `hwmon` completo, SMART, ZRAM/Zswap, Energía) | Menús emergentes y gráficos completos de GNOME | Barra superior compacta / resumen emergente ligero |
| **Temas y accesibilidad** | Estudio de color integrado RGBA/WCAG 2.1 en 3 niveles, 13 paletas, paquetes RON/JSON, `a11y` | Amplios ajustes de estilo de GNOME | Hereda el tema / acento básico de COSMIC |
| **Postura de privilegios** | Estrictamente de solo lectura, cero `sudo`/Polkit, cero `X-HostWaylandDisplay`, Flatpak `--device=dri` | Extensión de GNOME Shell (en proceso) | Varía según el applet |

---

## Instalación e inicio rápido

### 1. COSMIC Store / Flatpak (instalación en entorno aislado)

Una vez publicado en [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), busca **Pulse** en **COSMIC Store**, o añade el repositorio remoto Flatpak de COSMIC e instálalo desde la terminal:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Dentro del entorno aislado Flatpak, el aislamiento de espacios de nombres PID y de montaje de Linux restringe las listas de procesos `/proc/<pid>` y los montajes del anfitrión. Pulse mantiene su entorno estrictamente de privilegios mínimos (solo `--device=dri`, cero `--filesystem=host` ni `--filesystem=/sys/*`) y muestra un acceso directo discreto **Abrir Monitor del sistema** en esas vistas. Si quieres inspeccionar desde el propio Pulse todos los procesos y montajes del anfitrión sin aislamiento, instala el paquete nativo `.deb` que se describe a continuación.

### 2. Paquete nativo `.deb` (telemetría completa del anfitrión)

Descarga el último paquete `.deb` y el archivo `SHA256SUMS` desde [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), verifica la suma de comprobación e instala:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

O compila el paquete `.deb` localmente desde el código fuente (requiere [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Compilar desde el código fuente y empaquetado sin conexión para distribuciones

Instala Rust estable `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) y las cabeceras de compilación nativas de Pop!_OS:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clona el repositorio, compila el binario release con fat-LTO (`just`) e instálalo en `~/.local` (predeterminado) o en un prefijo personalizado:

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

**Empaquetadores de distribuciones (`rootdir` / `DESTDIR` y vendorización sin conexión):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Añadir Pulse al panel o dock de COSMIC

1. Abre **Configuración de COSMIC** → **Escritorio** → **Panel** (o **Dock**).
2. Haz clic en **Configurar applets del panel** → **Añadir applet**.
3. Selecciona **Pulse** y colócalo en la sección del panel que prefieras (**Inicio**, **Centro** o **Final**).

---

## Idiomas compatibles

Pulse incluye **11 idiomas LTR completos de la Ola 1** (**`14,289` claves Fluent validadas en total; `1,299` claves por idioma**) integrados mediante [`i18n-embed`](https://crates.io/crates/i18n-embed) y [Project Fluent](https://projectfluent.org/), junto con metadatos `.desktop` y AppStream `metainfo.xml` en 11 idiomas y documentación traducida en [`docs/i18n/`](..):

| Código | Idioma | Catálogo de interfaz | Documentación |
| :--- | :--- | :--- | :--- |
| `en` | Inglés *(respaldo canónico)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Alemán (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Español (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](./README.md) |
| `fr` | Francés (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Italiano (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Japonés (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Coreano (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polaco (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Portugués — Brasil (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Ruso (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Chino simplificado (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Negociación automática de idioma del escritorio COSMIC:** Asigna limpiamente etiquetas regionales del escritorio (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) y carga en memoria únicamente el idioma activo más el respaldo en inglés (`+844 kB` de `RssAnon` medidos en vivo en `de_DE.UTF-8`).
- **Verificación estricta en CI (`just check-i18n`):** Exige paridad del 100% de claves y variables en los 11 idiomas, plurales eslavos CLDR de 4 formas (`ru`, `pl`), topes en bytes UTF-8 de `PanelStr` (`<= 32` B) y `A11yStr` (`<= 64` B), preservación de marcas comerciales y presupuestos de ancho del panel emergente de `440 px`.

---

## Garantía estrictamente de solo lectura y privilegios mínimos

Pulse está diseñado en torno a límites de seguridad verificables y aplicados en CI:

- **Telemetría estrictamente de solo lectura:** Lee únicamente `/proc`, `/sys`, `libnvidia-ml.so.1` con compuerta RTD3 y puntos finales D-Bus de solo lectura. Nunca escribe en `/sys` ni en nodos de control de hardware.
- **Cero escalada de privilegios:** Nunca solicita `root`, `sudo`, `CAP_SYS_RAWIO` ni autenticación Polkit.
- **Cero subprocesos de telemetría:** Nunca invoca shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` ni `ps`.
- **Cero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omite por completo `X-HostWaylandDisplay`.
- **Entorno aislado Flatpak mínimo:** Usa solo `--device=dri` (nunca `--device=all`, `--filesystem=/sys/*` ni `--filesystem=host`), acota `--share=network` estrictamente a la visibilidad de interfaces del anfitrión en `/proc/net/dev` (cero sockets salientes) y envía alertas a través de `org.freedesktop.portal.Notification` sin permisos extra.

Consulta [`SECURITY.md`](./SECURITY.md) para ver la tabla completa de auditoría `finish-args` de Flatpak, el modelo de amenazas y el SLA de notificación privada de vulnerabilidades.

---

## Contribución y desarrollo

¡Las contribuciones son bienvenidas! Todas las solicitudes de incorporación (PR) deben cumplir las reglas de originalidad desde cero de Pulse, las cabeceras SPDX, las invariantes arquitectónicas y el **Developer Certificate of Origin (`git commit -s`)**.

### Comandos rápidos de verificación

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Límites entre crates del espacio de trabajo

| Crate | Licencia | Alcance y dependencias permitidas |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Motor de telemetría Linux de 3 niveles sin interfaz (`Hot` / `Warm` / `ColdPush`, 8 dominios de hardware, `RingBuffer`). **Cero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` ni `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Esquema versionado `cosmic-config` v1 (RON), motor de temas RGBA/WCAG en 3 niveles, `DeviceCapabilities` y `TopBarFitPlan`/`PollPlan`. **Únicamente** `cosmic-config` (`macro`), `serde`, `ron` y `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Binario del applet de panel de COSMIC: `pulse-poller`, barra superior sin saltos, Resumen Bento de cristal esmerilado de 440 px, 7 pestañas, Estudio de ajustes y color, alertas por Portal e interfaz Fluent en 11 idiomas. |

### Añadir un recolector de sensores o una traducción

- **Nuevo sensor o recolector de hardware:** Implementa un analizador puro de solo lectura con pruebas unitarias en `crates/pulse-telemetry` (eligiendo el nivel adecuado `Hot`, `Warm` o `ColdPush` y verificando cero subprocesos y cero escrituras), expón cualquier indicador de capacidad mediante `pulse_config::DeviceCapabilities`, conecta la vista de interfaz con claves `fl!()` y mide en vivo con `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Traducción nueva o mejorada:** Edita los catálogos Fluent en `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (o las traducciones de documentación en `docs/i18n/<locale>/`), conserva intactas las marcas comerciales y ejecuta `just check-i18n && just test`.

### Índice de documentación

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Configuración de desarrollo, límites de crates, invariantes, guía de localización y política DCO
- [`SECURITY.md`](./SECURITY.md) — Modelo de amenazas, auditoría completa de `finish-args` de Flatpak y notificación de vulnerabilidades
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Pruebas de rendimiento en vivo en Pop!_OS 26.04, relación de hilos, auditoría `strace` y prueba de fugas de 20 ciclos
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — Lista de verificación de lanzamiento y distribución (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Historial completo de versiones

---

## Licencias y atribución de marcas comerciales

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** está licenciado bajo la **GNU General Public License v3.0 only (`GPL-3.0-only`)** — consulta [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** y **`crates/pulse-config`** están licenciados bajo la **Mozilla Public License 2.0 (`MPL-2.0`)** — consulta [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ es una marca comercial de System76, Inc. Pulse (`cosmic-ext-applet-pulse`) es un proyecto comunitario independiente y no está afiliado a System76, Inc. ni cuenta con su respaldo. Consulta [`NOTICE`](../../../NOTICE).

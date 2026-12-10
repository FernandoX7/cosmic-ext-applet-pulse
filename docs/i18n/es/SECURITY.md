# Política de seguridad

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <strong>Español</strong> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Versiones con soporte

| Versión | Con soporte |
| :--- | :--- |
| `0.1.x` | Sí |

Las correcciones de seguridad se retroportan a la rama de versiones menores vigente y se distribuyen a través de GitHub Releases (`.deb`) y `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Arquitectura de seguridad y modelo de amenazas

Pulse está diseñado desde sus cimientos como un applet de telemetría de hardware **de privilegios mínimos y estrictamente de solo lectura** para el escritorio Pop!_OS COSMIC™.

### Invariantes fundamentales de seguridad

1. **Telemetría de hardware estrictamente de solo lectura (cero escrituras, cero escalada):**
   - Pulse lee únicamente pseudosistemas de archivos estándar sin privilegios del núcleo Linux (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), la biblioteca dinámica `libnvidia-ml.so.1` (solo cuando una GPU ya está activa en PCI D0, sin despertar jamás GPU en D3cold) y propiedades o señales D-Bus de solo lectura.
   - Pulse **nunca** solicita `root`, `sudo`, autenticación Polkit, `CAP_SYS_RAWIO` ni acceso de escritura a `/sys` o a nodos de control de hardware (sin curvas de ventiladores, ajuste de voltajes, overclocking ni escritura de perfiles de energía).

2. **Cero subprocesos de telemetría:**
   - Pulse **nunca** ejecuta intérpretes de comandos ni utilidades CLI externas (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) para recopilar telemetría. El análisis completo está implementado en Rust con seguridad de memoria directamente sobre archivos del núcleo, descriptores de archivo (`pread64`), enlaces C de NVML y llamadas D-Bus de `zbus 6` exclusivamente con Tokio.

3. **Inicio acotado y saneado del Monitor del sistema a petición de la persona usuaria:**
   - El único lanzamiento de un proceso externo en Pulse es el botón **Abrir Monitor del sistema** del pie del panel emergente cuando la persona usuaria hace clic en él (valor predeterminado: `cosmic-monitor`, configurable mediante `system_monitor_command`).
   - Las cadenas de comando se rechazan si contienen caracteres NUL o saltos de línea y se ejecutan directamente mediante `execve` (dividiendo los espacios ASCII en `argv` sin invocar ningún shell).
   - Dentro de Flatpak, el lanzamiento emplea `flatpak-spawn --host` con propagación del token de activación XDG de Wayland (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), y los procesos hijos se recolectan de forma asíncrona mediante `pidfd_open` de Linux + `AsyncFd` (`epoll`) de Tokio, con cero procesos zombi y cero hilos OS adicionales.

4. **Entrada de escritorio de privilegios mínimos (cero `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omite por completo `X-HostWaylandDisplay`, impidiendo escapes privilegiados de pantalla del compositor Wayland.

5. **Permisos mínimos del entorno aislado Flatpak (aplicados en CI):**
   - El manifiesto de Flatpak (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) se compila estrictamente sin conexión (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), instala los avisos de licencia en `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` y es auditado en cada commit por `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - Pulse prohíbe explícitamente `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` y el innecesario `--system-talk-name=org.freedesktop.UPower`.
   - Las notificaciones de alerta de escritorio utilizan primero la interfaz sin permisos del XDG Portal (`org.freedesktop.portal.Notification`), recurriendo a `org.freedesktop.Notifications` únicamente en instalaciones nativas sin portal.

   **Inventario completo de `finish-args` de Flatpak (100% de paridad con el manifiesto):**

   | Opción | Alcance | Justificación estrictamente de solo lectura |
   | :--- | :--- | :--- |
   | `--share=ipc` | IPC del entorno aislado | Transporte de superficies de memoria compartida Wayland (`softbuffer` / SHM) con el compositor. |
   | `--share=network` | Espacio de nombres de red del anfitrión | Necesario estrictamente para la visibilidad del espacio de nombres de red del anfitrión Linux de modo que `/proc/net/dev` exponga los contadores de bytes/paquetes de interfaces físicas, virtuales y VPN (sin ello, bubblewrap aísla el proceso en un espacio de nombres únicamente loopback). **Pulse abre cero sockets salientes y realiza cero peticiones de red, analíticas o comprobaciones de actualización.** |
   | `--socket=wayland` | Pantalla | Renderizado nativo del panel Wayland de COSMIC y del panel emergente de cristal esmerilado (cero respaldo X11). |
   | `--device=dri` | Nodo GPU | Telemetría DRM sysfs/GPU de solo lectura y acceso a búferes Wayland (nunca `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | Configuración de COSMIC | Seguimiento de solo lectura del tema claro/oscuro/alto contraste, acento y disposición del panel del escritorio COSMIC. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Configuración de Pulse | Persistencia acotada exclusivamente a los ajustes `cosmic-config` v1 RON propios de Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | D-Bus de sesión | Integración en tiempo real con los ajustes y temas del escritorio COSMIC. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | D-Bus de sesión | Subservicios en tiempo real del demonio de ajustes de COSMIC. |
   | `--talk-name=org.freedesktop.Flatpak` | D-Bus de sesión | Lanzamiento mediante `flatpak-spawn --host` del Monitor del sistema de COSMIC (`cosmic-monitor`) cuando la persona usuaria hace clic. |
   | `--system-talk-name=org.freedesktop.UDisks2` | D-Bus del sistema | Salud SMART NVMe/ATA de solo lectura y respaldo de capacidad de unidades (caché TTL de 60 s). |
   | `--system-talk-name=com.system76.PowerDaemon` | D-Bus del sistema | Perfil de energía activo de Pop!_OS, modo gráfico conmutable y umbrales de carga en modo de solo lectura. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | D-Bus del sistema | Consultas estándar de perfiles de energía de solo lectura y actualizaciones mediante la señal `ActiveProfile`. |
   | `--system-talk-name=net.hadess.PowerProfiles` | D-Bus del sistema | Respaldo de solo lectura para sistemas que ejecutan el servicio heredado `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | D-Bus del sistema | Metadatos de solo lectura del SSID Wi-Fi activo, intensidad de señal y tasa de bits negociada. |

6. **Endurecimiento frente a entradas no confiables:**
   - Los paquetes de tema RON/JSON importados aplican un límite estricto de tamaño de `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), validación explícita de la versión de esquema y análisis puro y seguro con cero ejecución de código.
   - Los archivos `cosmic-config` v1 RON corruptos o truncados recurren de forma limpia a los valores predeterminados validados sin entrar en pánico.
   - La cadena de suministro de dependencias se audita de forma continua en CI con `cargo-deny` (`advisories`, `licenses`, `sources`).

### Fuera de alcance / Límites conocidos de la plataforma

- Dentro de Flatpak, el aislamiento del espacio de nombres PID del anfitrión limita la inspección de `/proc/<pid>` y la visibilidad de los montajes del anfitrión al entorno aislado; Pulse muestra un aviso integrado explícito y remite a las personas usuarias al Monitor del sistema de COSMIC o al paquete nativo `.deb` en lugar de solicitar permisos amplios como `--filesystem=host` o escapes de `--talk-name`.
- Los valores locales de telemetría de hardware (carga de CPU, estadísticas de RAM, temperaturas, contadores de bytes de red, SSID Wi-Fi cuando se concede lectura a NetworkManager) se muestran únicamente en la sesión local del escritorio de la persona usuaria; Pulse efectúa cero telemetría de red, analíticas ni solicitudes de comprobación remota.

---

## Notificación de una vulnerabilidad

**Por favor, no informes de vulnerabilidades de seguridad a través de GitHub Issues públicos ni de solicitudes de incorporación (PR).**

Notifica las posibles vulnerabilidades de forma privada mediante **GitHub Security Advisories** en el repositorio canónico:

- **URL de notificación privada:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Incluye, si es posible:

- La versión afectada (p. ej. `v0.1.0`) y el método de instalación (Flatpak, `.deb` o compilación desde el código fuente).
- Una descripción clara de la vulnerabilidad y su impacto de seguridad (p. ej. omisión de límites de privilegios, escape del entorno aislado, inyección de comandos, fallo/DoS del analizador o aviso en una dependencia).
- Pasos mínimos de reproducción o entrada de prueba de concepto (como un paquete RON/JSON malformado o una muestra de `sysfs`).

### Acuerdo de nivel de respuesta (SLA)

- **Acuse de recibo:** En un plazo máximo de **72 horas** desde la recepción del informe.
- **Evaluación inicial y gravedad:** En un plazo máximo de **7 días**.
- **Corrección y divulgación coordinada:** Los problemas Críticos/Altos se priorizan para una versión de parche en un plazo de **14–30 días**, coordinada con la persona informante antes de la publicación pública del aviso. Se otorgará crédito en el aviso y en `CHANGELOG.md`, salvo que se solicite anonimato.

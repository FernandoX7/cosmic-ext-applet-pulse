# Publicación de Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <strong>Español</strong> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Esta guía es la lista de verificación canónica de lanzamiento para publicar **Pulse** (`v0.1.0` y futuras versiones) preservando su identidad permanente en GitHub, COSMIC Store / `pop-os/cosmic-flatpak` y COSMIC Orbit.

## Identidad canónica (no modificar)

| Campo | Valor permanente |
| :--- | :--- |
| **Nombre visible** | `Pulse` (nunca `COSMIC Pulse`) |
| **Resumen** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Paquete y binario** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Repositorio canónico** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licencias** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Permanencia del App ID:** Aunque el repositorio de GitHub se transfiriera en el futuro a otra cuenta u organización, `APP_ID` **DEBE seguir siendo** `io.github.fernandox7.CosmicExtAppletPulse`. Renombrar el App ID rompería el estado `cosmic-config` de los usuarios existentes (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), las rutas de actualización de Flatpak, el historial de AppStream y las entradas de applet del Panel de COSMIC.

---

## Verificación previa al lanzamiento

Antes de comenzar el Paso 1, confirma que `main` esté limpia y que todas las compuertas automatizadas se superen localmente:

```bash
just verify-agents
just lint
just test
just check-metainfo
just check-flatpak-sources
! grep -qi "X-HostWaylandDisplay" data/io.github.fernandox7.CosmicExtAppletPulse.desktop
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
just deb
dpkg-deb -c target/debian/cosmic-ext-applet-pulse_*.deb
```

Asegúrate de que `packaging/flatpak/cargo-sources.json` esté regenerado y sincronizado al 100% con el `Cargo.lock` final de la versión:

```bash
just flatpak-sources
just check-flatpak-sources
```

Opcionalmente, verifica la compilación vendorizada sin conexión para distribuciones y ejecuta `flatpak-builder-lint` sobre el manifiesto y los metadatos AppStream (consulta la nota del Paso 2 respecto a los mensajes específicos de Flathub esperados en `manifest` antes de fijar `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Confirma que `CHANGELOG.md` y `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` coincidan en versión (`0.1.0`) y fecha de lanzamiento (`2026-12-10`).

---

## Paso 1: Etiquetar `v0.1.0` y publicar GitHub Release + artefacto `.deb`

1. Asegúrate de que tu rama local `main` contenga todos los commits de lanzamiento fusionados y tenga el árbol de trabajo limpio:

   ```bash
   git checkout main
   git status
   ```

2. Crea una etiqueta anotada (o firmada con GPG/SSH) para `v0.1.0` y sube `main` junto con la etiqueta a `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Compila el paquete `.deb` de lanzamiento y genera `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Publica el lanzamiento `v0.1.0` en GitHub Release dentro de `FernandoX7/cosmic-ext-applet-pulse`:
   - Título: `Pulse v0.1.0`
   - Notas: Copia la sección `0.1.0` de [`CHANGELOG.md`](./CHANGELOG.md) e incluye los comandos rápidos de instalación para `.deb` y Flatpak.
   - Adjunta ambos archivos desde `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   O bien mediante la CLI de GitHub:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Registra el hash exacto del commit git de `v0.1.0` para el Paso 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Paso 2: Enviar el PR del manifiesto Flatpak a `pop-os/cosmic-flatpak` (`master`)

COSMIC Store distribuye los applets comunitarios de COSMIC a través del repositorio `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Política de PR manual (`pop-os/cosmic-flatpak`):**
> Conforme a la estricta política de solicitudes de incorporación de `pop-os/cosmic-flatpak`, **Fernando DEBE redactar la descripción del PR, completar la lista de verificación de la plantilla del PR y crear manualmente los commits firmados con DCO (`git commit -s`)** — **no** utilices texto generado por LLM/IA en la descripción del PR, los comentarios ni los mensajes de commit. `pop-os/cosmic-flatpak` exige certificar:
> 1. Cumplimiento del **Developer Certificate of Origin (DCO)** (pie `Signed-off-by:` mediante `git commit -s`).
> 2. Cumplimiento de la **Política de marcas comerciales COSMIC™ de System76** (nombre visible `Pulse`, nombre comunitario de binario `cosmic-ext-`, atribución adecuada).
> 3. Marcado completo de cada casilla en `.github/PULL_REQUEST_TEMPLATE.md` (las listas incompletas se cierran automáticamente).
> 4. Cero contenido generado por LLM/IA en la descripción o comentarios del PR fuera del propio código fuente y manifiesto de la aplicación.

1. Haz un fork de `https://github.com/pop-os/cosmic-flatpak` y crea una rama desde `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Copia el manifiesto Flatpak de Pulse y las fuentes Cargo sin conexión en la estructura de directorios `app/<app-id>/` esperada por `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Fija el SHA exacto del commit de lanzamiento del Paso 1 en `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` junto a `"tag": "v0.1.0"` para que el origen del manifiesto sea inmutable y reproducible:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Revisa de nuevo las invariantes de endurecimiento del manifiesto verificadas por `just check-flatpak-sources`:
   - `$schema` oficial (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` y `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Archivos de licencia instalados en `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - `finish-args` de privilegios mínimos (solo `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + `:create` de Pulse, `--share=network` estrictamente para la visibilidad de NIC del anfitrión en `/proc/net/dev`, cero `--filesystem=/sys/*` ni `--filesystem=host`, cero `--socket=x11`, cero `org.freedesktop.Notifications` y cero `org.freedesktop.UPower` sin uso).

4. Ejecuta `flatpak-builder-lint` localmente contra el manifiesto, el archivo AppStream metainfo y (tras una compilación local de prueba con `flatpak-builder`) el directorio de compilación o el repositorio OSTree exportado:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Mensajes específicos de Flathub esperados en `flatpak-builder-lint`:** `appstream` finaliza con `0` (`pedantic: 1` por el App ID en camelCase). Dado que `flatpak-builder-lint` es principalmente un validador de Flathub, `manifest` espera fijar `"commit"` junto a `"tag"` (lo que resuelve `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`), y seguirá informando elementos específicos de Flathub que son intencionales para COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (comprueba `github.com/fernandox7/cosmicextappletpulse` sin guiones frente a `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC exclusivo de Wayland) y `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` estrictamente para el lanzamiento del Monitor del sistema a clic del usuario).

5. Crea el commit con firma DCO (`-s`) y sube la rama de tu fork:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Abre un PR (solicitud de incorporación) contra la rama **`master`** de `pop-os/cosmic-flatpak`, marca todas las casillas de `.github/PULL_REQUEST_TEMPLATE.md` con tus propias palabras y supervisa las comprobaciones de compilación en CI (`flatpak-builder` en `x86_64` y `aarch64`).

---

## Paso 3: Enviar entrada de catálogo a COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Confirma primero que `main` se haya subido a GitHub (Paso 1) y que la URL directa del icono a color responda con HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Revisa las instrucciones de contribución actualizadas en [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Haz un fork de `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` y añade la entrada de catálogo de Pulse desde `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` bajo `data/submissions/`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-ext-orbit.github.io.git
   cd cosmic-ext-orbit.github.io
   git checkout -b add-pulse-applet
   cp /path/to/cosmic-ext-applet-pulse/packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json \
      data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git add data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git commit -s -m "Add Pulse hardware telemetry applet"
   git push -u origin add-pulse-applet
   ```

4. Abre un PR (solicitud de incorporación) en `cosmic-ext-orbit/cosmic-ext-orbit.github.io` enlazando el lanzamiento `v0.1.0` de GitHub y el PR de `pop-os/cosmic-flatpak` del Paso 2.

---

## Paso 4: Unirse a la organización comunitaria `cosmic-ext-orbit`

1. Presenta **Pulse** en el canal `#cosmic-utils` del Mattermost de Pop!_OS:
   - Canal: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Comparte una breve presentación de Pulse (monitor nativo de telemetría de hardware y sensores con `libcosmic` 26.04+, estrictamente de solo lectura, NVML seguro para RTD3, presupuesto medido en reposo cerrado), capturas de pantalla, la URL del repositorio de GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) y los enlaces a los PR de `pop-os/cosmic-flatpak` y COSMIC Orbit.

2. Ponte en contacto con **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)) para expresar interés en unirte a la organización comunitaria de GitHub `cosmic-ext-orbit` como colaborador/mantenedor.

3. **Mantener el alojamiento canónico bajo `FernandoX7`:**
   - Continúa alojando Pulse de forma canónica en `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Si en el futuro el repositorio se transfiriera a `cosmic-ext-orbit` o a otra organización de GitHub, **`APP_ID` DEBE seguir siendo `io.github.fernandox7.CosmicExtAppletPulse`** en `pulse-config`, `.desktop`, `metainfo.xml`, iconos y manifiestos Flatpak para que nunca se rompan los ajustes `cosmic-config`, los applets del Panel de COSMIC ni las actualizaciones Flatpak de los usuarios existentes.

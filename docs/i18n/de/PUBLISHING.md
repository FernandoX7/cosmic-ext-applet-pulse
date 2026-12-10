# Pulse (`cosmic-ext-applet-pulse`) veröffentlichen

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <strong>Deutsch</strong> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Dieser Leitfaden ist die kanonische Release-Checkliste für die Veröffentlichung von **Pulse** (`v0.1.0` und künftige Versionen) unter Wahrung der dauerhaften Identität über GitHub, COSMIC Store / `pop-os/cosmic-flatpak` und COSMIC Orbit.

## Kanonische Identität (nicht ändern)

| Feld | Dauerhafter Wert |
| :--- | :--- |
| **Anzeigename** | `Pulse` (niemals `COSMIC Pulse`) |
| **Zusammenfassung** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Paket & Binärdatei** | `cosmic-ext-applet-pulse` |
| **App-ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Kanonisches Repository** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Lizenzen** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Dauerhaftigkeit der App-ID:** Selbst wenn das GitHub-Repository in Zukunft an eine andere Person oder Organisation übertragen wird, **MUSS** `APP_ID` `io.github.fernandox7.CosmicExtAppletPulse` bleiben. Eine Umbenennung der App-ID würde den vorhandenen `cosmic-config`-Zustand der Benutzer (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), Flatpak-Upgrade-Pfade, die AppStream-Historie sowie COSMIC-Panel-Applet-Einträge zerstören.

---

## Prüfungen vor der Veröffentlichung

Vergewissern Sie sich vor Schritt 1, dass `main` sauber ist und jede automatisierte Prüfung lokal besteht:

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

Stellen Sie sicher, dass `packaging/flatpak/cargo-sources.json` neu generiert und zu 100 % mit der finalen Release-`Cargo.lock` synchronisiert ist:

```bash
just flatpak-sources
just check-flatpak-sources
```

Optional können Sie den Offline-Distro-Vendor-Build prüfen und `flatpak-builder-lint` gegen das Manifest und die AppStream-Metadaten laufen lassen (siehe Hinweis in Schritt 2 zu erwarteten Flathub-spezifischen `manifest`-Meldungen vor dem Pinnen von `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Prüfen Sie, dass `CHANGELOG.md` und `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` eine übereinstimmende Version (`0.1.0`) und ein übereinstimmendes Veröffentlichungsdatum (`2026-12-10`) enthalten.

---

## Schritt 1: `v0.1.0` taggen und GitHub Release + `.deb`-Artefakt veröffentlichen

1. Stellen Sie sicher, dass Ihr lokaler `main`-Branch alle gemergten Release-Commits enthält und ein sauberer Arbeitsbaum vorliegt:

   ```bash
   git checkout main
   git status
   ```

2. Erstellen Sie ein annotiertes (oder GPG-/SSH-signiertes) Release-Tag für `v0.1.0` und pushen Sie `main` sowie das Tag nach `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Bauen Sie das Release-`.deb`-Paket und erzeugen Sie `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Veröffentlichen Sie das GitHub Release `v0.1.0` unter `FernandoX7/cosmic-ext-applet-pulse`:
   - Titel: `Pulse v0.1.0`
   - Hinweise: Kopieren Sie den Abschnitt `0.1.0` aus [`CHANGELOG.md`](./CHANGELOG.md) und fügen Sie die Schnellinstallationsbefehle für `.deb` und Flatpak hinzu.
   - Hängen Sie beide Dateien aus `dist/` an:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Oder über die GitHub-CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Notieren Sie den exakten Git-Commit-Hash von `v0.1.0` für Schritt 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Schritt 2: Flatpak-Manifest-PR bei `pop-os/cosmic-flatpak` (`master`) einreichen

Der COSMIC Store verteilt Community-COSMIC-Applets über das Repository `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Richtlinie für manuelle PRs (`pop-os/cosmic-flatpak`):**
> Gemäß der strengen Pull-Request-Richtlinie von `pop-os/cosmic-flatpak` **MUSS Fernando die PR-Beschreibung verfassen, die PR-Vorlagen-Checkliste ausfüllen und die DCO-signierten (`git commit -s`) Commits manuell erstellen** — verwenden Sie **keinen** LLM-/KI-generierten Text für PR-Beschreibung, Kommentare oder Commit-Nachrichten. `pop-os/cosmic-flatpak` verlangt die Bestätigung von:
> 1. Einhaltung des **Developer Certificate of Origin (DCO)** (`Signed-off-by:`-Zusatz über `git commit -s`).
> 2. Einhaltung der **System76 COSMIC™-Markenrichtlinie** (Anzeigename `Pulse`, Community-Binärname mit `cosmic-ext-`, ordnungsgemäße Namensnennung).
> 3. Vollständigem Ausfüllen jedes Kontrollkästchens in `.github/PULL_REQUEST_TEMPLATE.md` (unvollständige Checklisten werden automatisch geschlossen).
> 4. Verzicht auf LLM-/KI-generierte Inhalte in der PR-Beschreibung bzw. in Kommentaren außerhalb des eigenen Quellcodes und Manifests der Anwendung.

1. Forken Sie `https://github.com/pop-os/cosmic-flatpak` und zweigen Sie von `master` ab:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Kopieren Sie das Flatpak-Manifest von Pulse und die Offline-Cargo-Quellen in die von `pop-os/cosmic-flatpak` erwartete Verzeichnisstruktur `app/<app-id>/`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Pinnen Sie die exakte Release-Commit-SHA aus Schritt 1 in `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` neben `"tag": "v0.1.0"`, damit die Manifestquelle unveränderlich und reproduzierbar ist:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Prüfen Sie nochmals die durch `just check-flatpak-sources` verifizierten Härtungsinvarianten des Manifests:
   - Offizielles `$schema` (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` und `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Installation der Lizenzdateien nach `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - Minimal privilegierte `finish-args` (nur `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + Pulse `:create`, `--share=network` strikt für die `/proc/net/dev`-Host-NIC-Sichtbarkeit, kein `--filesystem=/sys/*` oder `--filesystem=host`, kein `--socket=x11`, kein `org.freedesktop.Notifications`, kein ungenutztes `org.freedesktop.UPower`).

4. Führen Sie `flatpak-builder-lint` lokal gegen das Manifest, die AppStream-Metainfo sowie (nach einem lokalen `flatpak-builder`-Testbuild) das Build-Verzeichnis oder das exportierte OSTree-Repo aus:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Erwartete Flathub-spezifische Meldungen von `flatpak-builder-lint`:** `appstream` endet mit `0` (`pedantic: 1` wegen der CamelCase-App-ID). Da `flatpak-builder-lint` primär ein Flathub-Linter ist, erwartet `manifest` das Pinnen von `"commit"` neben `"tag"` (was `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag` beseitigt), meldet jedoch weiterhin Flathub-spezifische Punkte, die für den COSMIC Store (`pop-os/cosmic-flatpak`) beabsichtigt sind: `appid-url-not-reachable` (prüft ungetrenntes `github.com/fernandox7/cosmicextappletpulse` statt `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC ist Wayland-exklusiv) und `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` ausschließlich für den vom Benutzer angeklickten Systemmonitor-Start).

5. Committen Sie mit DCO-Sign-Off (`-s`) und pushen Sie Ihren Fork-Branch:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Öffnen Sie einen Pull Request gegen den **`master`**-Branch von `pop-os/cosmic-flatpak`, füllen Sie jedes Kontrollkästchen in `.github/PULL_REQUEST_TEMPLATE.md` in eigenen Worten aus und verfolgen Sie die CI-Build-Prüfungen (`flatpak-builder` auf `x86_64` und `aarch64`).

---

## Schritt 3: Katalogeintrag bei COSMIC Orbit (`orbit.system76.com/contribute/`) einreichen

1. Bestätigen Sie zunächst, dass `main` zu GitHub gepusht wurde (Schritt 1) und dass die Raw-URL des Vollfarb-Symbols mit HTTP `200` erreichbar ist:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Lesen Sie die aktuellen Beitragsrichtlinien unter [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Forken Sie `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` und fügen Sie den Katalogeintrag von Pulse aus `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` unter `data/submissions/` hinzu:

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

4. Öffnen Sie einen Pull Request auf `cosmic-ext-orbit/cosmic-ext-orbit.github.io` mit Links zum `v0.1.0`-GitHub-Release sowie zum `pop-os/cosmic-flatpak`-PR aus Schritt 2.

---

## Schritt 4: Der Community-Organisation `cosmic-ext-orbit` beitreten

1. Stellen Sie **Pulse** im Pop!_OS-Mattermost-Kanal `#cosmic-utils` vor:
   - Kanal: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Teilen Sie eine kurze Übersicht über Pulse (nativer `libcosmic`-26.04+-Hardware-Telemetrie- & Sensormonitor, ausschließlich lesend, RTD3-sicheres NVML, gemessenes Leerlaufbudget im geschlossenen Zustand), Screenshots, die GitHub-Repository-URL (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) sowie Links zu den PRs bei `pop-os/cosmic-flatpak` und COSMIC Orbit.

2. Kontaktieren Sie **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)), um Ihr Interesse an einer Mitgliedschaft als Mitwirkender/Maintainer in der GitHub-Community-Organisation `cosmic-ext-orbit` zu bekunden.

3. **Kanonisches Hosting unter `FernandoX7` beibehalten:**
   - Hosten Sie Pulse weiterhin kanonisch unter `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Sollte das Repository künftig jemals an `cosmic-ext-orbit` oder eine andere GitHub-Organisation übertragen werden, **MUSS `APP_ID` durchgängig `io.github.fernandox7.CosmicExtAppletPulse` bleiben** — in `pulse-config`, `.desktop`, `metainfo.xml`, Symbolen und Flatpak-Manifesten —, damit die `cosmic-config`-Einstellungen, COSMIC-Panel-Applets und Flatpak-Updates bestehender Benutzer niemals unterbrochen werden.

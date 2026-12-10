# Pubblicare Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <strong>Italiano</strong> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Questa guida è la checklist canonica di lancio per pubblicare **Pulse** (`v0.1.0` e i rilasci futuri) preservandone l'identità permanente su GitHub, COSMIC Store / `pop-os/cosmic-flatpak` e COSMIC Orbit.

## Identità canonica (da non modificare)

| Campo | Valore permanente |
| :--- | :--- |
| **Nome visualizzato** | `Pulse` (mai `COSMIC Pulse`) |
| **Sommario** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Pacchetto e binario** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Repository canonico** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licenze** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Permanenza dell'App ID:** anche se in futuro il repository GitHub dovesse essere trasferito a un altro utente o a un'altra organizzazione, l'`APP_ID` **DEVE restare** `io.github.fernandox7.CosmicExtAppletPulse`. Rinominare l'App ID romperebbe lo stato `cosmic-config` degli utenti esistenti (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), i percorsi di aggiornamento Flatpak, la cronologia AppStream e le voci delle applet del pannello COSMIC.

---

## Verifica pre-rilascio

Prima di iniziare il Passo 1, verifica che `main` sia pulito e che ogni controllo automatico venga superato in locale:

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

Assicurati che `packaging/flatpak/cargo-sources.json` sia rigenerato e sincronizzato al 100% con il `Cargo.lock` finale del rilascio:

```bash
just flatpak-sources
just check-flatpak-sources
```

Facoltativamente, verifica la build offline con vendoring per le distribuzioni ed esegui `flatpak-builder-lint` sul manifest e sui metadati AppStream (vedi la nota del Passo 2 per i messaggi `manifest` specifici di Flathub attesi prima di fissare `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Verifica che `CHANGELOG.md` e `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` riportino la stessa versione (`0.1.0`) e la stessa data di rilascio (`2026-12-10`).

---

## Passo 1: creare il tag `v0.1.0` e pubblicare la release GitHub + l'artefatto `.deb`

1. Assicurati che il tuo branch `main` locale contenga tutti i commit di rilascio uniti e abbia un albero di lavoro pulito:

   ```bash
   git checkout main
   git status
   ```

2. Crea un tag di rilascio annotato (o firmato con GPG/SSH) per `v0.1.0` ed esegui il push di `main` e del tag su `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Compila il pacchetto `.deb` di rilascio e genera `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Pubblica la release GitHub `v0.1.0` su `FernandoX7/cosmic-ext-applet-pulse`:
   - Titolo: `Pulse v0.1.0`
   - Note: copia la sezione `0.1.0` da [`CHANGELOG.md`](./CHANGELOG.md) e includi i comandi di installazione rapida per `.deb` e Flatpak.
   - Allega entrambi i file da `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Oppure tramite GitHub CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Annota l'hash esatto del commit git di `v0.1.0` per il Passo 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Passo 2: inviare la PR del manifest Flatpak a `pop-os/cosmic-flatpak` (`master`)

COSMIC Store distribuisce le applet COSMIC della community tramite il repository `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Politica sulle PR manuali (`pop-os/cosmic-flatpak`):**
> In base alla rigorosa politica sulle pull request di `pop-os/cosmic-flatpak`, **Fernando DEVE scrivere manualmente la descrizione della PR, completare la checklist del template della PR e redigere i commit firmati con DCO (`git commit -s`)**: **non** usare testo generato da LLM/IA per la descrizione della PR, i commenti o i messaggi di commit. `pop-os/cosmic-flatpak` richiede di certificare:
> 1. La conformità al **Developer Certificate of Origin (DCO)** (trailer `Signed-off-by:` tramite `git commit -s`).
> 2. La conformità alla **System76 COSMIC™ Trademark Policy** (nome visualizzato `Pulse`, nome del binario community `cosmic-ext-`, attribuzione corretta).
> 3. Il completamento di ogni casella di controllo in `.github/PULL_REQUEST_TEMPLATE.md` (le checklist incomplete vengono chiuse automaticamente).
> 4. L'assenza di contenuti generati da LLM/IA nella descrizione/nei commenti della PR, al di fuori del codice sorgente e del manifest dell'applicazione stessa.

1. Esegui il fork di `https://github.com/pop-os/cosmic-flatpak` e crea un branch a partire da `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Copia il manifest Flatpak di Pulse e i sorgenti Cargo offline nella struttura di directory `app/<app-id>/` prevista da `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Fissa lo SHA esatto del commit di rilascio del Passo 1 in `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` insieme a `"tag": "v0.1.0"`, così che il sorgente del manifest sia immutabile e riproducibile:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Ricontrolla gli invarianti di consolidamento del manifest verificati da `just check-flatpak-sources`:
   - `$schema` ufficiale (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` e `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - File di licenza installati in `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - `finish-args` ai privilegi minimi (solo `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + `:create` di Pulse, `--share=network` esclusivamente per la visibilità delle NIC dell'host in `/proc/net/dev`, zero `--filesystem=/sys/*` o `--filesystem=host`, zero `--socket=x11`, zero `org.freedesktop.Notifications`, zero `org.freedesktop.UPower` inutilizzato).

4. Esegui `flatpak-builder-lint` in locale sul manifest, sul metainfo AppStream e (dopo una build di prova locale con `flatpak-builder`) sulla directory di build o sul repository OSTree esportato:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Messaggi specifici di Flathub attesi da `flatpak-builder-lint`:** `appstream` termina con `0` (`pedantic: 1` per l'App ID in camelCase). Poiché `flatpak-builder-lint` è principalmente un linter per Flathub, `manifest` si aspetta che `"commit"` sia fissato insieme a `"tag"` (il che elimina `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`) e continuerà a segnalare elementi specifici di Flathub che sono intenzionali per COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (controlla `github.com/fernandox7/cosmicextappletpulse` senza trattini invece di `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC è solo Wayland) e `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` esclusivamente per l'avvio del Monitor di sistema su clic dell'utente).

5. Esegui il commit con firma DCO (`-s`) e il push del branch del tuo fork:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Apri una pull request verso il branch **`master`** di `pop-os/cosmic-flatpak`, compila con parole tue ogni casella di controllo in `.github/PULL_REQUEST_TEMPLATE.md` e monitora i controlli di build della CI (`flatpak-builder` su `x86_64` e `aarch64`).

---

## Passo 3: inviare la voce di catalogo a COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Verifica innanzitutto che `main` sia stato inviato su GitHub (Passo 1) e che l'URL raw dell'icona a colori risponda con HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Consulta le istruzioni di contribuzione più recenti su [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Esegui il fork di `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` e aggiungi la voce di catalogo di Pulse da `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` in `data/submissions/`:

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

4. Apri una pull request su `cosmic-ext-orbit/cosmic-ext-orbit.github.io` con i link alla release GitHub `v0.1.0` e alla PR su `pop-os/cosmic-flatpak` del Passo 2.

---

## Passo 4: unirsi all'organizzazione della community `cosmic-ext-orbit`

1. Presenta **Pulse** nel canale `#cosmic-utils` del Mattermost di Pop!_OS:
   - Canale: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Condividi una breve panoramica di Pulse (monitor nativo `libcosmic` 26.04+ di telemetria hardware e sensori, rigorosamente in sola lettura, NVML sicuro per RTD3, budget a riposo e riquadro chiuso misurato), screenshot, l'URL del repository GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) e i link alle PR su `pop-os/cosmic-flatpak` e COSMIC Orbit.

2. Contatta **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)) per manifestare l'interesse a entrare nell'organizzazione GitHub della community `cosmic-ext-orbit` come contributore/manutentore.

3. **Mantieni l'hosting canonico sotto `FernandoX7`:**
   - Continua a ospitare Pulse in modo canonico su `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Se in futuro il repository dovesse essere trasferito a `cosmic-ext-orbit` o a un'altra organizzazione GitHub, l'**`APP_ID` DEVE restare `io.github.fernandox7.CosmicExtAppletPulse`** in `pulse-config`, `.desktop`, `metainfo.xml`, nelle icone e nei manifest Flatpak, così che le impostazioni `cosmic-config` degli utenti esistenti, le applet del pannello COSMIC e gli aggiornamenti Flatpak non si rompano mai.

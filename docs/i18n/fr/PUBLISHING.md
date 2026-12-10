# Publier Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <strong>Français</strong> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Ce guide constitue la liste de contrôle de lancement canonique pour publier **Pulse** (`v0.1.0` et les versions futures) tout en préservant son identité permanente sur GitHub, le COSMIC Store / `pop-os/cosmic-flatpak` et COSMIC Orbit.

## Identité canonique (ne pas modifier)

| Champ | Valeur permanente |
| :--- | :--- |
| **Nom d’affichage** | `Pulse` (jamais `COSMIC Pulse`) |
| **Résumé** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Paquet & binaire** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Dépôt canonique** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licences** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Permanence de l’App ID :** même si le dépôt GitHub est un jour transféré à un autre utilisateur ou à une autre organisation, l’`APP_ID` **DOIT rester** `io.github.fernandox7.CosmicExtAppletPulse`. Renommer l’App ID casserait l’état `cosmic-config` des utilisateurs existants (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), les chemins de mise à niveau Flatpak, l’historique AppStream et les entrées d’applet du panneau COSMIC.

---

## Vérification avant publication

Avant de commencer l’étape 1, confirmez que `main` est propre et que chaque contrôle automatisé passe en local :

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

Assurez-vous que `packaging/flatpak/cargo-sources.json` est régénéré et synchronisé à 100 % avec le `Cargo.lock` final de la version :

```bash
just flatpak-sources
just check-flatpak-sources
```

Vérifiez éventuellement la compilation hors ligne avec vendoring pour distributions et exécutez `flatpak-builder-lint` sur le manifeste et les métadonnées AppStream (voir la remarque de l’étape 2 sur les messages `manifest` attendus, propres à Flathub, avant l’épinglage de `"commit"`) :

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Confirmez que `CHANGELOG.md` et `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` indiquent la même version (`0.1.0`) et la même date de publication (`2026-12-10`).

---

## Étape 1 : Taguer `v0.1.0` et publier la version GitHub + l’artefact `.deb`

1. Assurez-vous que votre branche locale `main` contient tous les commits de la version fusionnés et que l’arbre de travail est propre :

   ```bash
   git checkout main
   git status
   ```

2. Créez un tag de version annoté (ou signé GPG/SSH) pour `v0.1.0` et poussez `main` ainsi que le tag vers `https://github.com/FernandoX7/cosmic-ext-applet-pulse` :

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Compilez le paquet `.deb` de la version et générez `SHA256SUMS` :

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Publiez la GitHub Release `v0.1.0` sur `FernandoX7/cosmic-ext-applet-pulse` :
   - Titre : `Pulse v0.1.0`
   - Notes : copiez la section `0.1.0` de [`CHANGELOG.md`](./CHANGELOG.md) et ajoutez les commandes d’installation rapide pour le `.deb` et Flatpak.
   - Joignez les deux fichiers de `dist/` :
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Ou via la GitHub CLI :

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Notez le hash exact du commit git de `v0.1.0` pour l’étape 2 :

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Étape 2 : Soumettre la PR du manifeste Flatpak à `pop-os/cosmic-flatpak` (`master`)

Le COSMIC Store distribue les applets COSMIC communautaires via le dépôt `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Politique de PR manuelle (`pop-os/cosmic-flatpak`) :**
> Conformément à la politique stricte de pull requests de `pop-os/cosmic-flatpak`, **Fernando DOIT rédiger lui-même la description de la PR, remplir la liste de contrôle du modèle de PR et créer manuellement les commits signés DCO (`git commit -s`)** — n’utilisez **pas** de texte généré par un LLM/une IA pour la description de la PR, les commentaires ou les messages de commit. `pop-os/cosmic-flatpak` exige de certifier :
> 1. Le respect du **Developer Certificate of Origin (DCO)** (ligne `Signed-off-by:` via `git commit -s`).
> 2. Le respect de la **politique de marque COSMIC™ de System76** (nom d’affichage `Pulse`, nom de binaire communautaire `cosmic-ext-`, attribution correcte).
> 3. La coche de chaque case de `.github/PULL_REQUEST_TEMPLATE.md` (les listes de contrôle incomplètes sont fermées automatiquement).
> 4. L’absence totale de contenu généré par un LLM/une IA dans la description/les commentaires de la PR, en dehors du code source et du manifeste de l’application elle-même.

1. Forkez `https://github.com/pop-os/cosmic-flatpak` et créez une branche à partir de `master` :

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Copiez le manifeste Flatpak de Pulse et les sources Cargo hors ligne dans l’arborescence `app/<app-id>/` attendue par `pop-os/cosmic-flatpak` :

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Épinglez le SHA exact du commit de la version issu de l’étape 1 dans `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json`, aux côtés de `"tag": "v0.1.0"`, afin que la source du manifeste soit immuable et reproductible :

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Revérifiez les invariants de durcissement du manifeste contrôlés par `just check-flatpak-sources` :
   - `$schema` officiel (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` et `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Fichiers de licence installés dans `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - `finish-args` à moindre privilège (`--device=dri` uniquement, `--filesystem=xdg-config/cosmic:ro` + `:create` pour Pulse, `--share=network` strictement pour la visibilité des NIC de l’hôte via `/proc/net/dev`, zéro `--filesystem=/sys/*` ou `--filesystem=host`, zéro `--socket=x11`, zéro `org.freedesktop.Notifications`, zéro `org.freedesktop.UPower` inutilisé).

4. Exécutez `flatpak-builder-lint` en local sur le manifeste, les métadonnées AppStream et (après une compilation de test locale avec `flatpak-builder`) le répertoire de compilation ou le dépôt OSTree exporté :

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Messages attendus de `flatpak-builder-lint`, propres à Flathub :** `appstream` se termine avec le code `0` (`pedantic: 1` pour l’App ID en camelCase). Comme `flatpak-builder-lint` est avant tout un linter pour Flathub, `manifest` attend l’épinglage de `"commit"` aux côtés de `"tag"` (ce qui lève `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`), et signalera toujours des éléments propres à Flathub qui sont intentionnels pour le COSMIC Store (`pop-os/cosmic-flatpak`) : `appid-url-not-reachable` (vérifie `github.com/fernandox7/cosmicextappletpulse` sans tirets au lieu de `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC fonctionne uniquement sous Wayland) et `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` strictement pour le lancement du Moniteur système sur clic de l’utilisateur).

5. Commitez avec la signature DCO (`-s`) et poussez la branche de votre fork :

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Ouvrez une pull request vers la branche **`master`** de `pop-os/cosmic-flatpak`, cochez chaque case de `.github/PULL_REQUEST_TEMPLATE.md` en rédigeant avec vos propres mots, et surveillez les contrôles de compilation de la CI (`flatpak-builder` sur `x86_64` et `aarch64`).

---

## Étape 3 : Soumettre l’entrée de catalogue à COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Confirmez d’abord que `main` a été poussée sur GitHub (étape 1) et que l’URL brute de l’icône en couleur répond avec le code HTTP `200` :

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Consultez les dernières instructions de contribution sur [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Forkez `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` et ajoutez l’entrée de catalogue de Pulse, issue de `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json`, sous `data/submissions/` :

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

4. Ouvrez une pull request sur `cosmic-ext-orbit/cosmic-ext-orbit.github.io` avec un lien vers la GitHub Release `v0.1.0` et vers la PR `pop-os/cosmic-flatpak` de l’étape 2.

---

## Étape 4 : Rejoindre l’organisation communautaire `cosmic-ext-orbit`

1. Présentez **Pulse** dans le canal Mattermost `#cosmic-utils` de Pop!_OS :
   - Canal : [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Partagez une courte présentation de Pulse (moniteur de télémétrie matérielle & de capteurs natif `libcosmic` pour 26.04+, strictement en lecture seule, NVML compatible RTD3, budget mesuré au repos fenêtre fermée), des captures d’écran, l’URL du dépôt GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) et les liens vers les PR `pop-os/cosmic-flatpak` et COSMIC Orbit.

2. Contactez **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)) pour lui faire part de votre souhait de rejoindre l’organisation GitHub communautaire `cosmic-ext-orbit` en tant que contributeur/mainteneur.

3. **Conserver l’hébergement canonique sous `FernandoX7` :**
   - Continuez à héberger Pulse de manière canonique sur `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Si le dépôt est un jour transféré à `cosmic-ext-orbit` ou à une autre organisation GitHub, **l’`APP_ID` DOIT rester `io.github.fernandox7.CosmicExtAppletPulse`** dans `pulse-config`, le `.desktop`, le `metainfo.xml`, les icônes et les manifestes Flatpak, afin que les paramètres `cosmic-config`, les applets du panneau COSMIC et les mises à jour Flatpak des utilisateurs existants ne soient jamais cassés.

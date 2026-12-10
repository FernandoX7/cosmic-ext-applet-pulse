# Contribuer à Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <strong>Français</strong> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Merci de l’intérêt que vous portez à **Pulse**, une applet de télémétrie matérielle et de surveillance des capteurs strictement en lecture seule pour le bureau COSMIC™ (exclusivement Pop!_OS 26.04+).

---

## Prérequis

- **OS / bureau cible :** Pop!_OS COSMIC 26.04+ (`cosmic-panel` natif Wayland ; aucun repli GNOME, GTK ou X11).
- **Chaîne d’outils Rust :** Rust stable `>= 1.93` (`edition = "2024"`, `resolver = "3"`) avec `rustfmt` et `clippy`.
- **Bibliothèques de compilation système (Debian / Pop!_OS) :**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Outils de développement recommandés :**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, facultatif pour les compilations `.deb`)
  - Édition de liens plus rapide (facultative) sur `x86_64` : si `clang` et `mold` sont installés, le `justfile` les détecte automatiquement en local, sans les coder en dur dans `.cargo/config.toml`.

---

## Architecture de l’espace de travail & frontières des crates

Pulse impose une isolation stricte des crates afin que la logique de télémétrie et de configuration reste entièrement découplée des boîtes à outils GUI :

| Crate | Licence | Responsabilité & frontière de dépendances |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Télémétrie matérielle Linux sans interface graphique et strictement en lecture seule sur 8 domaines (CPU, Mémoire/ZRAM, `hwmon`, NVML NVIDIA conditionné par RTD3, DRM Intel/AMD, Stockage/SMART, Réseau/Wi-Fi, Énergie/Batterie). **Zéro** dépendance `libcosmic`, `iced`, `wgpu`, `sysinfo` ou `regex`. La fonctionnalité optionnelle `dbus` utilise `zbus 6` exclusivement Tokio. |
| `crates/pulse-config` | `MPL-2.0` | Schéma versionné `cosmic-config` v1 (RON), moteur de thèmes RGBA/WCAG 2.1 à 3 niveaux (13 palettes sélectionnées + packs de thème RON/JSON), modèle `DeviceCapabilities` sans appel système et planificateur d’espace / de relevés `TopBarFitPlan` tenant compte de la visibilité. Dépend **uniquement** de `cosmic-config` (`macro`), `serde`, `ron` et `pulse-telemetry`. **Zéro** dépendance GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Binaire léger de l’applet de panneau COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`) : thread OS `pulse-poller`, pastilles de barre supérieure sans oscillation, Aperçu Bento en verre dépoli de 440 px, 7 onglets de diagnostic approfondi, Paramètres & Studio couleur intégrés, notifications D-Bus via le portail et localisation Fluent (`i18n/`). |

---

## Invariants architecturaux & de politique verrouillés

Les pull requests qui enfreignent l’un de ces invariants seront refusées :

1. **Épinglage exact de `libcosmic` & zéro fonctionnalité `wgpu` :**
   - `libcosmic` et `cosmic-config` sont épinglés dans `[workspace.dependencies]` sur la révision Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` utilise `default-features = false` avec `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. N’activez **jamais** `"wgpu"` ni `"no-wgpu"`.
2. **Tokio mono-thread & arènes glibc bornées :**
   - `main()` définit `TOKIO_WORKER_THREADS="1"` (sauf si l’utilisateur le remplace explicitement) et `M_ARENA_MAX=2` avant d’appeler `cosmic::applet::run`, puis appelle `malloc_trim(0)` à la fermeture de la fenêtre contextuelle. Ne lancez pas de pools de threads d’arrière-plan non bornés.
3. **`zbus 6` exclusivement Tokio :**
   - `zbus` doit rester en `default-features = false, features = ["tokio"]`. N’intégrez jamais `async-io` ni `blocking`.
4. **Télémétrie strictement en lecture seule & zéro élévation de privilèges :**
   - Ne lancez **jamais** de sous-processus (`Command`, shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) pour la télémétrie.
   - Ne demandez **jamais** `sudo` ni Polkit, et n’écrivez jamais dans `/sys` / les nœuds de contrôle du matériel (pas d’écriture de courbes de ventilateur, pas d’overclocking, pas de modification du profil d’énergie).
   - Ne réveillez **jamais** un GPU NVIDIA suspendu par RTD3 (`power/runtime_status != "active"` doit ignorer NVML ; conservez le délai d’inactivité de l’ADR 0003 et la sémantique de libération sûre en D3cold).
   - N’ouvrez jamais de FD persistants sur les bus `hwmon` lents I2C/NVMe/ACPI ; gardez une séparation nette entre les niveaux `Hot` (`OwnedFd` + `pread`), `Warm` (ouverture à la demande) et `ColdPush` (D-Bus / cache TTL).
5. **Entrée de bureau & permissions Flatpak à moindre privilège :**
   - N’ajoutez **jamais** `X-HostWaylandDisplay` à `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Gardez des permissions Flatpak minimales (`--device=dri`, jamais `--device=all` ni `--filesystem=/sys/*`).
6. **Respect des marques (`NOTICE`) :**
   - Conservez le nom d’affichage `Pulse` (jamais `COSMIC Pulse`), le préfixe de paquet/binaire `cosmic-ext-`, le résumé `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` et l’`APP_ID = io.github.fernandox7.CosmicExtAppletPulse` permanent.

---

## Originalité en salle blanche & en-têtes SPDX

- L’ensemble du code, des shaders/canvas, des icônes et de la documentation doit être une **œuvre originale réalisée en salle blanche**. Ne copiez **pas** de code ni de ressources provenant des dépôts de System76, d’extensions GNOME (comme Astra Monitor) ou d’applets tierces.
- Chaque fichier source `.rs` **doit** commencer par l’identifiant SPDX et l’en-tête de copyright correspondants :
  - Dans `crates/cosmic-ext-applet-pulse/` :
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - Dans `crates/pulse-telemetry/` et `crates/pulse-config/` :
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Toute nouvelle crate tierce doit passer `cargo deny check` selon la liste blanche de licences compatibles GPL-3.0-only / MPL-2.0 de `deny.toml`.

---

## Contributions de localisation (`i18n/` & `docs/i18n/`)

### Localisation de l’interface (`i18n/`)

Pulse utilise [Project Fluent](https://projectfluent.org/) via `i18n-embed` et `rust-embed`, avec 11 catalogues de traduction LTR de la Wave 1 stockés dans `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko` ; `14,289` clés au total ; `1,299` clés par langue).

Pour ajouter ou améliorer une traduction de l’interface :

1. Copiez `i18n/en/cosmic_ext_applet_pulse.ftl` vers `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (ou modifiez un catalogue existant sous `i18n/`).
2. Traduisez les valeurs des messages en conservant tels quels les clés de message Fluent, les variables `{ $variable }` et les noms de marque (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`).
3. Gardez concis les libellés courts du panneau, les titres d’onglets et les libellés de badges afin de respecter les budgets `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) et la largeur de `440 px` de la fenêtre contextuelle.
4. Exécutez `just check-i18n` et `just test` pour vérifier que tous les catalogues FTL s’analysent proprement, avec une parité de 100 % des clés et variables et zéro erreur de formatage.

Lorsque vous ajoutez de nouvelles chaînes visibles par l’utilisateur dans `crates/cosmic-ext-applet-pulse/src/`, ajoutez toujours la clé à `i18n/en/cosmic_ext_applet_pulse.ftl` (et gardez les 11 langues synchronisées), puis référencez-la via la macro `fl!()` plutôt que de coder en dur des littéraux anglais.

### Traductions de la documentation (`docs/i18n/`)

La documentation canonique en anglais se trouve à la racine du dépôt (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) et dans `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Les miroirs de documentation traduite se trouvent sous `docs/i18n/<locale>/` pour les 10 langues non anglaises de la Wave 1 (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Pour contribuer à une traduction de la documentation ou la mettre à jour :

1. Utilisez le fichier canonique anglais correspondant comme unique source de référence.
2. Conservez tels quels l’ensemble des blocs de code, commandes shell, options CLI, chiffres de mesures empiriques, diagrammes Mermaid et noms de marque (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Gardez les liens relatifs valides depuis `docs/i18n/<locale>/` (par exemple `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` et les liens frères du sélecteur de langue `../<other-locale>/...`).
4. Soumettez des commits ciblés `docs(i18n): ...` signés DCO.

---

## Processus de vérification

Exécutez la suite de vérification complète avant d’ouvrir une pull request :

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

### Empaquetage hors ligne & vérification de l’installation préparée

Pour les empaqueteurs de distributions et les tests de publication, le `justfile` prend en charge le vendoring Cargo hors ligne (`vendor.tar` avec `vendor/config.toml`, sans toucher à `.cargo/config.toml`) et les installations préparées via `rootdir`, `DESTDIR` et `prefix` :

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Si vous modifiez l’architecture, les invariants, les recettes ou les définitions `.agents/`, mettez à jour `AGENTS.md` (en le gardant sous 10 KB) et `.agents/` uniquement — ne modifiez jamais à la main `.claude/`, `.codex/`, `.opencode/` ni `opencode.jsonc` — puis exécutez `just sync-agents && just verify-agents`.

---

## Conventions de commit & Developer Certificate of Origin (DCO)

1. **Conventional Commits :** préfixez les titres de commit par un type clair et une portée facultative :
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Signature DCO (obligatoire) :** chaque commit doit inclure une ligne `Signed-off-by:` certifiant que vous avez le droit légal de soumettre cette contribution sous les licences de Pulse (`GPL-3.0-only` / `MPL-2.0`) :

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Gardez les pull requests centrées sur un seul sujet, incluez des tests unitaires pour les modifications des analyseurs, de la configuration ou de l’état de l’interface, et documentez tout impact sur les performances (threads au repos, RSS ou réveils CPU).

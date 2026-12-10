# Publishing Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <strong>English</strong> |
  <a href="i18n/de/PUBLISHING.md">Deutsch</a> |
  <a href="i18n/es/PUBLISHING.md">Español</a> |
  <a href="i18n/fr/PUBLISHING.md">Français</a> |
  <a href="i18n/it/PUBLISHING.md">Italiano</a> |
  <a href="i18n/ja/PUBLISHING.md">日本語</a> |
  <a href="i18n/ko/PUBLISHING.md">한국어</a> |
  <a href="i18n/pl/PUBLISHING.md">Polski</a> |
  <a href="i18n/pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="i18n/ru/PUBLISHING.md">Русский</a> |
  <a href="i18n/zh-Hans/PUBLISHING.md">简体中文</a>
</p>

This guide is the canonical launch checklist for publishing **Pulse** (`v0.1.0` and future releases) while preserving its permanent identity across GitHub, COSMIC Store / `pop-os/cosmic-flatpak`, and COSMIC Orbit.

## Canonical Identity (Do Not Change)

| Field | Permanent Value |
| :--- | :--- |
| **Display Name** | `Pulse` (never `COSMIC Pulse`) |
| **Summary** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Package & Binary** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Canonical Repository** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licenses** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **App ID Permanence:** Even if the GitHub repository is ever transferred to another user or organization in the future, `APP_ID` **MUST remain** `io.github.fernandox7.CosmicExtAppletPulse`. Renaming the App ID would break existing users' `cosmic-config` state (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), Flatpak upgrade paths, AppStream history, and COSMIC Panel applet entries.

---

## Pre-Release Verification

Before starting Step 1, confirm `main` is clean and every automated gate passes locally:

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

Ensure `packaging/flatpak/cargo-sources.json` is regenerated and 100% synchronized with the final release `Cargo.lock`:

```bash
just flatpak-sources
just check-flatpak-sources
```

Optionally verify the offline distro vendored build and run `flatpak-builder-lint` on the manifest and AppStream metadata (see the Step 2 note for expected Flathub-specific `manifest` messages prior to pinning `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Confirm `CHANGELOG.md` and `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` have matching version (`0.1.0`) and release date (`2026-12-10`).

---

## Step 1: Tag `v0.1.0` and Publish GitHub Release + `.deb` Artifact

1. Ensure your local `main` branch contains all merged release commits and has a clean working tree:

   ```bash
   git checkout main
   git status
   ```

2. Create an annotated (or GPG/SSH-signed) release tag for `v0.1.0` and push `main` plus the tag to `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Build the release `.deb` package and generate `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Publish the `v0.1.0` GitHub Release on `FernandoX7/cosmic-ext-applet-pulse`:
   - Title: `Pulse v0.1.0`
   - Notes: Copy the `0.1.0` section from [`CHANGELOG.md`](../CHANGELOG.md) and include the quick install commands for `.deb` and Flatpak.
   - Attach both files from `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Or via GitHub CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Record the exact `v0.1.0` git commit hash for Step 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Step 2: Submit Flatpak Manifest PR to `pop-os/cosmic-flatpak` (`master`)

COSMIC Store distributes community COSMIC applets via the `pop-os/cosmic-flatpak` repository.

> [!CAUTION]
> **Manual PR Policy (`pop-os/cosmic-flatpak`):**
> Per `pop-os/cosmic-flatpak`'s strict pull request policy, **Fernando MUST write the PR description, complete the PR template checklist, and author the DCO-signed (`git commit -s`) commits manually** — do **not** use LLM/AI-generated text for the PR description, comments, or commit messages. `pop-os/cosmic-flatpak` requires certifying:
> 1. Compliance with the **Developer Certificate of Origin (DCO)** (`Signed-off-by:` trailer via `git commit -s`).
> 2. Compliance with the **System76 COSMIC™ Trademark Policy** (display name `Pulse`, community `cosmic-ext-` binary name, proper attribution).
> 3. Completion of every checkbox in `.github/PULL_REQUEST_TEMPLATE.md` (incomplete checklists are closed automatically).
> 4. Zero LLM/AI-generated content in the PR description/comments outside the app's own source and manifest.

1. Fork `https://github.com/pop-os/cosmic-flatpak` and branch off `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Copy Pulse's Flatpak manifest and offline Cargo sources into the `app/<app-id>/` directory layout expected by `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Pin the exact release commit SHA from Step 1 in `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` alongside `"tag": "v0.1.0"` so the manifest source is immutable and reproducible:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Double-check the manifest hardening invariants verified by `just check-flatpak-sources`:
   - Official `$schema` (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose`, and `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - License files installed into `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - Least-privilege `finish-args` (`--device=dri` only, `--filesystem=xdg-config/cosmic:ro` + Pulse `:create`, `--share=network` strictly for `/proc/net/dev` host NIC visibility, zero `--filesystem=/sys/*` or `--filesystem=host`, zero `--socket=x11`, zero `org.freedesktop.Notifications`, zero unused `org.freedesktop.UPower`).

4. Run `flatpak-builder-lint` locally against the manifest, AppStream metainfo, and (after a local `flatpak-builder` test build) the build directory or exported OSTree repo:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **`flatpak-builder-lint` expected Flathub-specific messages:** `appstream` exits `0` (`pedantic: 1` for camelCase App ID). Because `flatpak-builder-lint` is primarily a Flathub linter, `manifest` expects pinning `"commit"` alongside `"tag"` (which clears `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`), and will still report Flathub-specific items that are intentional for COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (checks unhyphenated `github.com/fernandox7/cosmicextappletpulse` vs. `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC Wayland-only), and `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` strictly for user-clicked System Monitor launch).

5. Commit with DCO sign-off (`-s`) and push your fork branch:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Open a Pull Request against `pop-os/cosmic-flatpak`'s **`master`** branch, fill in every checkbox in `.github/PULL_REQUEST_TEMPLATE.md` in your own words, and monitor CI build checks (`flatpak-builder` on `x86_64` and `aarch64`).

---

## Step 3: Submit Catalog Entry to COSMIC Orbit (`orbit.system76.com/contribute/`)

1. First confirm that `main` has been pushed to GitHub (Step 1) and that the raw full-color icon URL resolves with HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Review the latest contribution instructions at [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Fork `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io`, add Pulse's catalog entry from `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` under `data/submissions/`:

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

4. Open a Pull Request on `cosmic-ext-orbit/cosmic-ext-orbit.github.io` linking to the `v0.1.0` GitHub release and the `pop-os/cosmic-flatpak` PR from Step 2.

---

## Step 4: Join the `cosmic-ext-orbit` Community Organization

1. Introduce **Pulse** in the Pop!_OS Mattermost `#cosmic-utils` channel:
   - Channel: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Share a short overview of Pulse (native `libcosmic` 26.04+ hardware telemetry & sensor monitor, strictly read-only, RTD3-safe NVML, measured closed-idle budget), screenshots, the GitHub repository URL (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`), and links to the `pop-os/cosmic-flatpak` and COSMIC Orbit PRs.

2. Reach out to **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)) to express interest in joining the `cosmic-ext-orbit` community GitHub organization as a contributor/maintainer.

3. **Keep canonical hosting under `FernandoX7`:**
   - Continue hosting Pulse canonically at `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - If the repository is ever transferred to `cosmic-ext-orbit` or another GitHub organization in the future, **`APP_ID` MUST remain `io.github.fernandox7.CosmicExtAppletPulse`** across `pulse-config`, `.desktop`, `metainfo.xml`, icons, and Flatpak manifests so existing users' `cosmic-config` settings, COSMIC Panel applets, and Flatpak updates never break.

# Publikowanie Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <strong>Polski</strong> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Ten przewodnik stanowi kanoniczną listę kontrolną publikacji **Pulse** (`v0.1.0` oraz przyszłych wydań) przy zachowaniu stałej tożsamości aplikacji w GitHub, COSMIC Store / `pop-os/cosmic-flatpak` oraz COSMIC Orbit.

## Kanoniczna tożsamość (nie zmieniać)

| Pole | Stała wartość |
| :--- | :--- |
| **Wyświetlana nazwa** | `Pulse` (nigdy `COSMIC Pulse`) |
| **Podsumowanie** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Pakiet i binarka** | `cosmic-ext-applet-pulse` |
| **Identyfikator aplikacji (App ID)** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Kanoniczne repozytorium** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licencje** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Niezmienność App ID:** Nawet jeśli repozytorium GitHub zostanie kiedykolwiek w przyszłości przeniesione do innego użytkownika lub organizacji, `APP_ID` **MUSI pozostać** `io.github.fernandox7.CosmicExtAppletPulse`. Zmiana identyfikatora App ID zepsułaby istniejący stan `cosmic-config` użytkowników (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), ścieżki aktualizacji Flatpak, historię AppStream oraz wpisy apletów w panelu COSMIC.

---

## Weryfikacja przed wydaniem

Przed rozpoczęciem Kroku 1 upewnij się, że gałąź `main` jest czysta, a wszystkie zautomatyzowane bramki przechodzą lokalnie:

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

Upewnij się, że `packaging/flatpak/cargo-sources.json` został wygenerowany ponownie i jest w 100% zsynchronizowany z finalnym plikiem `Cargo.lock` wydania:

```bash
just flatpak-sources
just check-flatpak-sources
```

Opcjonalnie zweryfikuj dystrybucyjną kompilację offline z vendoringiem i uruchom `flatpak-builder-lint` dla manifestu oraz metadanych AppStream (zobacz uwagę w Kroku 2 na temat oczekiwanych komunikatów specyficznych dla Flathub przed przypięciem `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Potwierdź, że `CHANGELOG.md` oraz `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` mają zgodny numer wersji (`0.1.0`) i datę wydania (`2026-12-10`).

---

## Krok 1: Utworzenie tagu `v0.1.0` i publikacja wydania GitHub Release z pakietem `.deb`

1. Upewnij się, że lokalna gałąź `main` zawiera wszystkie scalone commity wydania i ma czyste drzewo robocze:

   ```bash
   git checkout main
   git status
   ```

2. Utwórz tag opisowy (lub podpisany kluczem GPG/SSH) dla `v0.1.0` i wypchnij `main` wraz z tagiem do `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Zbuduj wydaniowy pakiet `.deb` i wygeneruj plik `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Opublikuj wydanie `v0.1.0` GitHub Release w `FernandoX7/cosmic-ext-applet-pulse`:
   - Tytuł: `Pulse v0.1.0`
   - Opis wydania: Skopiuj sekcję `0.1.0` z [`CHANGELOG.md`](./CHANGELOG.md) i dodaj krótkie polecenia szybkiej instalacji dla `.deb` i Flatpak.
   - Dołącz oba pliki z `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Lub przez GitHub CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Zapisz dokładny skrót commitu git dla `v0.1.0` na potrzeby Kroku 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Krok 2: Złożenie PR z manifestem Flatpak do `pop-os/cosmic-flatpak` (`master`)

COSMIC Store dystrybuuje społecznościowe aplety COSMIC za pośrednictwem repozytorium `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Polityka ręcznego przygotowania PR (`pop-os/cosmic-flatpak`):**
> Zgodnie ze ścisłą polityką pull requestów w `pop-os/cosmic-flatpak`, **Fernando MUSI ręcznie napisać opis PR, wypełnić listę kontrolną z szablonu PR oraz samodzielnie przygotować commity podpisane DCO (`git commit -s`)** — **nie** używaj tekstu wygenerowanego przez LLM/AI w opisie PR, komentarzach ani komunikatach commitów. Repozytorium `pop-os/cosmic-flatpak` wymaga poświadczenia:
> 1. Zgodności z **Developer Certificate of Origin (DCO)** (stopka `Signed-off-by:` poprzez `git commit -s`).
> 2. Zgodności z **Polityką znaków towarowych System76 COSMIC™** (wyświetlana nazwa `Pulse`, społecznościowa nazwa binarki `cosmic-ext-`, prawidłowe przypisanie znaków towarowych).
> 3. Zaznaczenia każdego pola wyboru w `.github/PULL_REQUEST_TEMPLATE.md` (niekompletne listy kontrolne są zamykane automatycznie).
> 4. Braku treści wygenerowanych przez LLM/AI w opisie PR i komentarzach poza własnym kodem źródłowym i manifestem aplikacji.

1. Utwórz fork `https://github.com/pop-os/cosmic-flatpak` i załóż gałąź od `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Skopiuj manifest Flatpak Pulse oraz źródła Cargo offline do struktury katalogów `app/<app-id>/` wymaganej przez `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Przypnij dokładny SHA commitu wydania z Kroku 1 w `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` obok `"tag": "v0.1.0"`, aby źródło manifestu było niezmienne i powtarzalne:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Sprawdź ponownie niezmienniki utwardzania manifestu weryfikowane przez `just check-flatpak-sources`:
   - Oficjalny `$schema` (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` oraz `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Pliki licencji instalowane w `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - Flagi `finish-args` według zasady najmniejszych uprawnień (wyłącznie `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + `:create` dla Pulse, `--share=network` wyłącznie do widoczności kart sieciowych hosta w `/proc/net/dev`, zero `--filesystem=/sys/*` lub `--filesystem=host`, zero `--socket=x11`, zero `org.freedesktop.Notifications`, zero nieużywanego `org.freedesktop.UPower`).

4. Uruchom lokalnie `flatpak-builder-lint` dla manifestu, metadanych AppStream oraz (po lokalnej testowej kompilacji `flatpak-builder`) katalogu kompilacji lub wyeksportowanego repozytorium OSTree:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Oczekiwane komunikaty specyficzne dla Flathub z `flatpak-builder-lint`:** `appstream` kończy się kodem `0` (`pedantic: 1` z powodu camelCase w App ID). Ponieważ `flatpak-builder-lint` jest głównie linterem Flathub, sprawdzanie `manifest` oczekuje przypięcia `"commit"` obok `"tag"` (co usuwa `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`), a mimo to zgłosi punkty specyficzne dla Flathub, które są zamierzone w COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (sprawdza bezmyślnikowe `github.com/fernandox7/cosmicextappletpulse` wobec `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC działa wyłącznie na Wayland) oraz `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` wyłącznie do uruchamiania Monitora systemu po kliknięciu przez użytkownika).

5. Utwórz commit z podpisem DCO (`-s`) i wypchnij gałąź na swój fork:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Otwórz Pull Request do gałęzi **`master`** repozytorium `pop-os/cosmic-flatpak`, wypełnij własnymi słowami wszystkie pola wyboru w `.github/PULL_REQUEST_TEMPLATE.md` i monitoruj kontrole budowania CI (`flatpak-builder` na `x86_64` i `aarch64`).

---

## Krok 3: Zgłoszenie wpisu katalogowego do COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Najpierw potwierdź, że gałąź `main` została wypchnięta na GitHub (Krok 1) i że bezpośredni adres URL pełnokolorowej ikony zwraca HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Zapoznaj się z aktualnymi instrukcjami zgłaszania na stronie [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Utwórz fork `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` i dodaj wpis katalogowy Pulse z `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` do katalogu `data/submissions/`:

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

4. Otwórz Pull Request w `cosmic-ext-orbit/cosmic-ext-orbit.github.io`, dodając linki do wydania GitHub `v0.1.0` oraz PR w `pop-os/cosmic-flatpak` z Kroku 2.

---

## Krok 4: Dołączenie do organizacji społecznościowej `cosmic-ext-orbit`

1. Przedstaw **Pulse** na kanale `#cosmic-utils` w Pop!_OS Mattermost:
   - Kanał: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Udostępnij krótki opis Pulse (natywny monitor telemetrii sprzętu i czujników na `libcosmic` 26.04+, wyłącznie odczyt, bezpieczne dla RTD3 NVML, zmierzony budżet bezczynności po zamknięciu), zrzuty ekranu, adres repozytorium GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) oraz linki do PR w `pop-os/cosmic-flatpak` i COSMIC Orbit.

2. Skontaktuj się z **Eduardo Floresem** ([https://edfloreshz.dev/](https://edfloreshz.dev/)), aby zgłosić chęć dołączenia do społecznościowej organizacji GitHub `cosmic-ext-orbit` jako współtwórca/opiekun.

3. **Zachowaj kanoniczny hosting pod `FernandoX7`:**
   - Kontynuuj kanoniczne hostowanie Pulse pod adresem `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Jeśli repozytorium zostanie w przyszłości przeniesione do `cosmic-ext-orbit` lub innej organizacji GitHub, **`APP_ID` MUSI pozostać `io.github.fernandox7.CosmicExtAppletPulse`** w `pulse-config`, `.desktop`, `metainfo.xml`, ikonach i manifestach Flatpak, aby istniejące ustawienia `cosmic-config` użytkowników, aplety panelu COSMIC oraz aktualizacje Flatpak nigdy nie przestały działać.

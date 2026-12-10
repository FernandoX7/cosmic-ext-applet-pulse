# Публикация Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <a href="../pt-BR/PUBLISHING.md">Português (Brasil)</a> |
  <strong>Русский</strong> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Это руководство является каноническим чек-листом запуска для публикации **Pulse** (`v0.1.0` и будущих релизов) с сохранением его постоянной идентичности в GitHub, COSMIC Store / `pop-os/cosmic-flatpak` и COSMIC Orbit.

## Каноническая идентичность (не изменять)

| Поле | Постоянное значение |
| :--- | :--- |
| **Отображаемое имя** | `Pulse` (никогда не `COSMIC Pulse`) |
| **Краткое описание** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Пакет и исполняемый файл** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Канонический репозиторий** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Лицензии** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Постоянство App ID:** даже если репозиторий GitHub когда-либо будет передан другому пользователю или организации в будущем, `APP_ID` **ОБЯЗАН оставаться** `io.github.fernandox7.CosmicExtAppletPulse`. Переименование App ID сломает сохранённое состояние `cosmic-config` существующих пользователей (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), пути обновления Flatpak, историю AppStream и записи апплета в COSMIC Panel.

---

## Предрелизная проверка

Перед началом шага 1 убедитесь, что ветка `main` чиста и все автоматические проверки проходят локально:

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

Убедитесь, что `packaging/flatpak/cargo-sources.json` перегенерирован и на 100% синхронизирован с финальным релизным `Cargo.lock`:

```bash
just flatpak-sources
just check-flatpak-sources
```

При желании проверьте офлайн-сборку для дистрибутивов с вендорингом и запустите `flatpak-builder-lint` для манифеста и метаданных AppStream (см. примечание в шаге 2 об ожидаемых специфичных для Flathub сообщениях `manifest` до закрепления `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Убедитесь, что в `CHANGELOG.md` и `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` совпадают версия (`0.1.0`) и дата релиза (`2026-12-10`).

---

## Шаг 1: Создать тег `v0.1.0` и опубликовать релиз GitHub + артефакт `.deb`

1. Убедитесь, что ваша локальная ветка `main` содержит все слитые релизные коммиты и рабочее дерево чистое:

   ```bash
   git checkout main
   git status
   ```

2. Создайте аннотированный (или подписанный GPG/SSH) релизный тег `v0.1.0` и отправьте `main` вместе с тегом в `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Соберите релизный пакет `.deb` и сгенерируйте `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Опубликуйте релиз `v0.1.0` в GitHub в репозитории `FernandoX7/cosmic-ext-applet-pulse`:
   - Заголовок: `Pulse v0.1.0`
   - Примечания: скопируйте раздел `0.1.0` из [`CHANGELOG.md`](./CHANGELOG.md) и добавьте команды быстрой установки для `.deb` и Flatpak.
   - Прикрепите оба файла из `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Или через GitHub CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Запишите точный хеш git-коммита `v0.1.0` для шага 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Шаг 2: Отправить PR с манифестом Flatpak в `pop-os/cosmic-flatpak` (`master`)

COSMIC Store распространяет апплеты COSMIC от сообщества через репозиторий `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Политика ручного оформления PR (`pop-os/cosmic-flatpak`):**
> Согласно строгой политике pull request в `pop-os/cosmic-flatpak`, **Fernando ОБЯЗАН написать описание PR, заполнить чек-лист шаблона PR и создать подписанные DCO (`git commit -s`) коммиты вручную** — **не** используйте текст, сгенерированный LLM/ИИ, для описания PR, комментариев или сообщений коммитов. `pop-os/cosmic-flatpak` требует подтвердить:
> 1. Соблюдение **Developer Certificate of Origin (DCO)** (строка `Signed-off-by:` через `git commit -s`).
> 2. Соблюдение **Политики товарных знаков System76 COSMIC™** (отображаемое имя `Pulse`, имя исполняемого файла сообщества с префиксом `cosmic-ext-`, корректное указание атрибуции).
> 3. Заполнение каждого пункта в `.github/PULL_REQUEST_TEMPLATE.md` (неполные чек-листы закрываются автоматически).
> 4. Полное отсутствие контента, сгенерированного LLM/ИИ, в описании PR и комментариях за пределами исходного кода и манифеста самого приложения.

1. Сделайте форк `https://github.com/pop-os/cosmic-flatpak` и создайте ветку от `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Скопируйте манифест Flatpak и офлайн-источники Cargo проекта Pulse в структуру каталогов `app/<app-id>/`, ожидаемую `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Закрепите точный SHA релизного коммита из шага 1 в `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` рядом с `"tag": "v0.1.0"`, чтобы источник манифеста был неизменяемым и воспроизводимым:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Перепроверьте инварианты усиления манифеста, проверяемые командой `just check-flatpak-sources`:
   - Официальная `$schema` (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` и `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Файлы лицензий устанавливаются в `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - Минимальные привилегии `finish-args` (только `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + `:create` для Pulse, `--share=network` строго ради видимости сетевых интерфейсов хоста в `/proc/net/dev`, ноль `--filesystem=/sys/*` или `--filesystem=host`, ноль `--socket=x11`, ноль `org.freedesktop.Notifications`, ноль неиспользуемого `org.freedesktop.UPower`).

4. Запустите `flatpak-builder-lint` локально для манифеста, метаданных AppStream и (после локальной тестовой сборки `flatpak-builder`) каталога сборки или экспортированного репозитория OSTree:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Ожидаемые специфичные для Flathub сообщения `flatpak-builder-lint`:** `appstream` завершается с кодом `0` (`pedantic: 1` для App ID в camelCase). Поскольку `flatpak-builder-lint` — это прежде всего линтер Flathub, `manifest` ожидает закрепления `"commit"` рядом с `"tag"` (что снимает `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`), и всё равно будет сообщать о специфичных для Flathub пунктах, которые являются намеренными для COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (проверяет адрес без дефисов `github.com/fernandox7/cosmicextappletpulse` вместо `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC работает только на Wayland) и `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` строго для запуска Системного монитора по нажатию пользователя).

5. Создайте коммит с подписью DCO (`-s`) и отправьте ветку в свой форк:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Откройте Pull Request в ветку **`master`** репозитория `pop-os/cosmic-flatpak`, заполните каждый пункт в `.github/PULL_REQUEST_TEMPLATE.md` своими словами и проследите за проверками сборки CI (`flatpak-builder` на `x86_64` и `aarch64`).

---

## Шаг 3: Отправить запись каталога в COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Сначала убедитесь, что `main` отправлена в GitHub (шаг 1) и что прямой URL полноцветного значка отвечает HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Ознакомьтесь с актуальными инструкциями по добавлению приложений на [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Сделайте форк `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` и добавьте запись каталога Pulse из `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` в `data/submissions/`:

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

4. Откройте Pull Request в `cosmic-ext-orbit/cosmic-ext-orbit.github.io` со ссылками на релиз GitHub `v0.1.0` и PR в `pop-os/cosmic-flatpak` из шага 2.

---

## Шаг 4: Присоединиться к организации сообщества `cosmic-ext-orbit`

1. Представьте **Pulse** в канале `#cosmic-utils` Pop!_OS Mattermost:
   - Канал: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Поделитесь кратким обзором Pulse (нативный монитор аппаратной телеметрии и датчиков на `libcosmic` 26.04+, строго только чтение, NVML с защитой RTD3, измеренный бюджет закрытого простоя), снимками экрана, ссылкой на репозиторий GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`), а также ссылками на PR в `pop-os/cosmic-flatpak` и COSMIC Orbit.

2. Свяжитесь с **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)), чтобы выразить заинтересованность в присоединении к организации сообщества `cosmic-ext-orbit` на GitHub в качестве участника/сопровождающего.

3. **Сохраняйте канонический хостинг в `FernandoX7`:**
   - Продолжайте канонически размещать Pulse по адресу `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Если репозиторий когда-либо будет перенесён в `cosmic-ext-orbit` или другую организацию GitHub в будущем, **`APP_ID` ОБЯЗАН оставаться `io.github.fernandox7.CosmicExtAppletPulse`** в `pulse-config`, `.desktop`, `metainfo.xml`, значках и манифестах Flatpak, чтобы настройки `cosmic-config` существующих пользователей, апплеты в COSMIC Panel и обновления Flatpak никогда не сломались.

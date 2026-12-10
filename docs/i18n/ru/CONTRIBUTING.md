# Участие в разработке Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <a href="../pt-BR/CONTRIBUTING.md">Português (Brasil)</a> |
  <strong>Русский</strong> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Спасибо за интерес к развитию **Pulse** — апплета мониторинга аппаратной телеметрии и датчиков для рабочего стола COSMIC™, работающего строго в режиме только чтения (исключительно Pop!_OS 26.04+).

---

## Предварительные требования

- **Целевая ОС / рабочий стол:** Pop!_OS COSMIC 26.04+ (нативная для Wayland `cosmic-panel`; без запасных вариантов для GNOME, GTK или X11).
- **Инструментарий Rust:** стабильный Rust `>= 1.93` (`edition = "2024"`, `resolver = "3"`) с `rustfmt` и `clippy`.
- **Системные библиотеки для сборки (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Рекомендуемые инструменты разработчика:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, необязательно — для сборки `.deb`)
  - Необязательная ускоренная компоновка на `x86_64`: установленные `clang` и `mold` автоматически обнаруживаются `justfile` локально, без жёсткой прописки в `.cargo/config.toml`.

---

## Архитектура рабочего пространства и границы крейтов

Pulse строго изолирует крейты, чтобы логика телеметрии и конфигурации была полностью отделена от GUI-инструментариев:

| Крейт | Лицензия | Ответственность и граница зависимостей |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Безынтерфейсная телеметрия оборудования Linux строго в режиме только чтения по 8 доменам (ЦП, память/ZRAM, `hwmon`, NVML для NVIDIA с защитой RTD3, DRM для Intel/AMD, накопители/SMART, сеть/Wi-Fi, питание/батарея). **Ноль** зависимостей от `libcosmic`, `iced`, `wgpu`, `sysinfo` или `regex`. Необязательная функция `dbus` использует `zbus 6` только с Tokio. |
| `crates/pulse-config` | `MPL-2.0` | Версионируемая схема `cosmic-config` v1 (RON), трёхуровневый движок тем RGBA/WCAG 2.1 (13 подобранных палитр + наборы тем RON/JSON), модель `DeviceCapabilities` без системных вызовов и учитывающий видимость планировщик места на панели и опроса `TopBarFitPlan`. Зависит **только** от `cosmic-config` (`macro`), `serde`, `ron` и `pulse-telemetry`. **Ноль** зависимостей от GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Тонкий исполняемый файл апплета панели COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): поток ОС `pulse-poller`, индикаторы верхней панели без дрожания, 440 px Bento-обзор с эффектом матового стекла (Frosted Glass), 7 подробных диагностических вкладок, встроенные Настройки и Студия цвета, уведомления через D-Bus Portal и локализация Fluent (`i18n/`). |

---

## Зафиксированные архитектурные и политические инварианты

Pull request, нарушающие любой из этих инвариантов, будут отклонены:

1. **Точное закрепление `libcosmic` и отсутствие функции `wgpu`:**
   - `libcosmic` и `cosmic-config` закреплены в `[workspace.dependencies]` на ревизии Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` использует `default-features = false` с `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Никогда** не включайте `"wgpu"` или `"no-wgpu"`.
2. **Однопоточный Tokio и ограниченные арены glibc:**
   - `main()` устанавливает `TOKIO_WORKER_THREADS="1"` (если пользователь явно не переопределил значение) и `M_ARENA_MAX=2` перед вызовом `cosmic::applet::run`, а также вызывает `malloc_trim(0)` при закрытии всплывающего окна. Не создавайте неограниченные пулы фоновых потоков.
3. **`zbus 6` только с Tokio:**
   - `zbus` должен оставаться с `default-features = false, features = ["tokio"]`. Никогда не подключайте `async-io` или `blocking`.
4. **Телеметрия строго только для чтения и отсутствие повышения привилегий:**
   - **Никогда** не запускайте подпроцессы (`Command`, оболочки, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) для телеметрии.
   - **Никогда** не запрашивайте `sudo`, Polkit и не пишите в `/sys` / узлы управления оборудованием (никакой записи кривых вентиляторов, никакого разгона, никакого изменения профиля питания).
   - **Никогда** не будите NVIDIA GPU, приостановленный через RTD3 (при `power/runtime_status != "active"` NVML нужно пропускать; сохраняйте отсрочку простоя по ADR 0003 и безопасную семантику освобождения в D3cold).
   - Никогда не держите постоянно открытые FD на медленных шинах `hwmon` I2C/NVMe/ACPI; соблюдайте чёткое разделение уровней `Hot` (`OwnedFd` + `pread`), `Warm` (открытие по запросу) и `ColdPush` (D-Bus / кэш с TTL).
5. **Ярлык приложения и разрешения Flatpak по принципу минимальных привилегий:**
   - **Никогда** не добавляйте `X-HostWaylandDisplay` в `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Сохраняйте минимальные разрешения Flatpak (`--device=dri`, никогда `--device=all` или `--filesystem=/sys/*`).
6. **Соблюдение товарных знаков (`NOTICE`):**
   - Сохраняйте отображаемое имя `Pulse` (никогда `COSMIC Pulse`), префикс пакета/исполняемого файла `cosmic-ext-`, краткое описание `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` и постоянный `APP_ID = io.github.fernandox7.CosmicExtAppletPulse`.

---

## Оригинальность «чистой комнаты» и заголовки SPDX

- Весь код, шейдеры/холсты, значки и документация должны быть **оригинальной работой, созданной методом «чистой комнаты»**. **Не** копируйте код или ресурсы из репозиториев System76, расширений GNOME (например, Astra Monitor) или сторонних апплетов.
- Каждый исходный файл `.rs` **обязан** начинаться с соответствующего идентификатора SPDX и заголовка об авторских правах:
  - В `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - В `crates/pulse-telemetry/` и `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Все новые сторонние крейты должны проходить `cargo deny check` по списку разрешённых лицензий в `deny.toml`, совместимых с GPL-3.0-only / MPL-2.0.

---

## Вклад в локализацию (`i18n/` и `docs/i18n/`)

### Локализация интерфейса (`i18n/`)

Pulse использует [Project Fluent](https://projectfluent.org/) через `i18n-embed` и `rust-embed` с 11 каталогами переводов Wave-1 с письмом слева направо (LTR), хранящимися в `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; всего `14,289` ключей; `1,299` ключей на локаль).

Чтобы добавить или улучшить перевод интерфейса:

1. Скопируйте `i18n/en/cosmic_ext_applet_pulse.ftl` в `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (или отредактируйте существующий каталог в `i18n/`).
2. Переведите значения сообщений, сохранив без изменений ключи сообщений Fluent, заполнители `{ $variable }` и товарные знаки/названия брендов (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`).
3. Делайте короткие подписи панели, заголовки вкладок и метки значков лаконичными, чтобы они укладывались в бюджеты `PanelStr` (`<= 32` Б), `A11yStr` (`<= 64` Б) и ширину всплывающего окна `440 px`.
4. Запустите `just check-i18n` и `just test`, чтобы убедиться, что все каталоги FTL разбираются без ошибок со 100% соответствием ключей/переменных и без ошибок форматирования.

При добавлении новых видимых пользователю строк интерфейса в `crates/cosmic-ext-applet-pulse/src/` всегда добавляйте ключ в `i18n/en/cosmic_ext_applet_pulse.ftl` (и синхронизируйте все 11 локалей) и обращайтесь к нему через макрос `fl!()`, а не жёстко прописывайте английские строки.

### Переводы документации (`docs/i18n/`)

Каноническая английская документация находится в корне репозитория (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) и в `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Переведённые копии документации находятся в `docs/i18n/<locale>/` для всех 10 неанглийских локалей Wave-1 (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Чтобы внести или обновить перевод документации:

1. Используйте соответствующий канонический английский файл как авторитетный источник истины.
2. Сохраняйте без изменений все блоки кода, команды оболочки, флаги CLI, эмпирические показатели бенчмарков, диаграммы Mermaid и товарные знаки/названия брендов (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Следите, чтобы относительные ссылки оставались рабочими из `docs/i18n/<locale>/` (например, `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` и соседние ссылки переключателя языков `../<other-locale>/...`).
4. Отправляйте целенаправленные коммиты `docs(i18n): ...` с подписью DCO.

---

## Процесс проверки

Перед открытием pull request запустите полный набор проверок:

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

### Офлайн-упаковка и проверка поэтапной установки

Для сопровождающих пакетов дистрибутивов и тестирования релизов `justfile` поддерживает офлайн-вендоринг Cargo (`vendor.tar` с `vendor/config.toml`, не затрагивая `.cargo/config.toml`) и поэтапную установку через `rootdir`, `DESTDIR` и `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Если вы изменяете архитектуру, инварианты, рецепты или определения в `.agents/`, обновляйте только `AGENTS.md` (сохраняя его размер меньше 10 КБ) и `.agents/` — никогда не редактируйте вручную `.claude/`, `.codex/`, `.opencode/` или `opencode.jsonc`, — а затем выполните `just sync-agents && just verify-agents`.

---

## Соглашения о коммитах и Developer Certificate of Origin (DCO)

1. **Conventional Commits:** начинайте заголовки коммитов с понятного типа и необязательной области:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Подпись DCO (обязательно):** каждый коммит должен содержать строку `Signed-off-by:`, подтверждающую, что у вас есть законное право передать работу под лицензиями Pulse (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Сосредотачивайте каждый pull request на одной задаче, добавляйте модульные тесты для изменений парсеров/конфигурации/состояния интерфейса и документируйте любое влияние на производительность в простое: число потоков, RSS или пробуждения ЦП.

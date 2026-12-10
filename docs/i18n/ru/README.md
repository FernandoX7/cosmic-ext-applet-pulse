<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Значок Pulse" />

# Pulse

**Монитор аппаратной телеметрии и датчиков для рабочего стола COSMIC™**

*Индикаторы верхней панели без дрожания · Bento-панель Frosted Glass шириной 440 px · 7 диагностических вкладок · NVML, безопасный для RTD3 · Строго только чтение*

[![Версия](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Лицензия: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Платформа: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 языков · 14,289 ключей](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#поддерживаемые-языки)
[![Без wgpu · Строго только чтение](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#строго-только-чтение-и-принцип-наименьших-привилегий)
[![Простой 0.083% ЦП · 29.2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | [Português (Brasil)](../pt-BR/README.md) | **Русский** | [简体中文](../zh-Hans/README.md)

[Галерея](#галерея-интерфейса) · [Почему Pulse?](#почему-pulse) · [Архитектура](#архитектура) · [Производительность](#проверенный-бюджет-производительности-в-реальных-условиях) · [Установка](#установка-и-быстрый-старт) · [Участие](#участие-и-разработка)

</div>

---

**Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) — разработанный с нуля по принципу «чистой комнаты» (clean-room) апплет панели для мониторинга аппаратной телеметрии и датчиков, работающий строго в режиме только чтения и написанный нативно на Rust для **Pop!_OS COSMIC™ 26.04+** с использованием `libcosmic` и `cosmic-config`.

Он объединяет **компонуемую верхнюю панель без дрожания**, **Bento-панель «Обзор» в стиле Frosted Glass шириной 440 px**, **7 подробных диагностических вкладок**, **встроенные «Настройки» и цветовую студию** и **трёхуровневый движок телеметрии Linux с учётом шин** — всё это спроектировано с нуля так, чтобы в закрытом состоянии оставаться практически бесшумным (`0.083%` ЦП в простое, `29.16 MiB` RSS, `8` потоков), никогда не инициализируя `wgpu`, не запуская подпроцессы телеметрии и не пробуждая дискретный ГП, находящийся в спящем режиме D3cold.

---

## Галерея интерфейса

<table>
  <tr>
    <th width="50%">Тёмная тема — Bento-панель «Обзор» Frosted Glass</th>
    <th width="50%">Светлая тема — нативная адаптация к COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Bento-панель «Обзор» Pulse в стиле Frosted Glass в тёмной теме COSMIC" />
      <br />
      <sub>Живые индикаторы верхней панели без дрожания, сетка загрузки 24 ядер ЦП, карточка нескольких ГП, два датчика оборотов вентиляторов, температуры DDR5/NVMe, сегментированная кольцевая диаграмма ОЗУ с коэффициентом ZRAM и сводка SMART по накопителям.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Bento-панель «Обзор» Pulse в стиле Frosted Glass в светлой теме COSMIC" />
      <br />
      <sub>Отслеживает в реальном времени светлую, тёмную и высококонтрастную темы COSMIC, акцентный цвет и настройки размытия композитора Frosted Glass через нативные поверхности <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Диагностика нескольких ГП и защита RTD3 D3cold</th>
    <th>Подробно о датчиках и вентиляторах</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Диагностическая вкладка ГП Pulse с поддержкой нескольких ГП" />
      <br />
      <sub>Мгновенный переключатель NVIDIA NVML + Intel/AMD DRM с разбивкой VRAM, потребляемой мощностью и её лимитом, частотами, отдельным учётом PCIe TX/RX и защитой сна PCI D3cold без пробуждений.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Диагностическая вкладка датчиков и вентиляторов Pulse" />
      <br />
      <sub>Полукруглые шкалы оборотов вентиляторов с кнопками «Закрепить на верхней панели» в один щелчок и полное сгруппированное дерево Linux <code>hwmon</code>, охватывающее вентиляторы, ядра ЦП, модули DDR5, накопители NVMe и Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Студия бюджета пространства верхней панели</th>
    <th>Трёхуровневая цветовая студия RGBA / HSVA и WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Студия бюджета пространства верхней панели Pulse" />
      <br />
      <sub>Неинтерактивный живой предпросмотр верхней панели, измеритель пиксельного бюджета в реальном времени (<code>483 / 540 px · Помещается</code>), 5 пресетов в один щелчок с учётом ориентации панели и компоновщик модулей по приоритету с автоматическим скрытием при переполнении.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Трёхуровневая цветовая студия RGBA и WCAG 2.1 в Pulse" />
      <br />
      <sub>Встроенные во всплывающее окно ползунки HSVA/RGBA, HEX-редактор <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, живой значок контраста WCAG 2.1 (<code>AAA 7.1:1</code>), подобранные образцы цветов и переносимые наборы тем RON/JSON.</sub>
    </td>
  </tr>
</table>

---

## Почему Pulse?

### Компонуемая верхняя панель без дрожания и бюджет пространства
- **Нативные горизонтальные и вертикальные панели:** динамически подбирает размеры значков и отступы через `suggested_size(bool)` и `suggested_padding(bool)` для верхних, нижних, левых и правых панелей и доков COSMIC.
- **Детерминированные слоты фиксированной ширины:** `estimate_slot_width_px` резервирует стабильные горизонтальные слоты, чтобы живые показатели никогда не сдвигали соседние апплеты, а проверка изменений (`PanelRenderKey`) пропускает перерисовку Wayland, если отображаемый текст и мини-графики не изменились.
- **Защита от переполнения сжимаемой панели:** объявляет `X-OverflowMinSize=1` и вычисляет упорядоченный по приоритету `TopBarFitPlan` (`fit_top_bar_to_budget_with_visibility`), плавно скрывая последние индикаторы при нехватке места на панели — и отключая их сборщики данных, так что скрытый из-за нехватки места индикатор ГП отображает в память **`0 kB`** NVML.

### Bento-панель «Обзор» Frosted Glass шириной 440 px и адаптация к устройствам
- **Подлинный Frosted Glass от COSMIC:** открывается исключительно через `Action::Surface(app_popup / destroy_popup)` для настоящего размытия композитора Wayland и обрезки углов `radius_m`; ширина последовательно увеличена до `440 px`, чтобы двухколоночная Bento-сетка и цветовая студия никогда не обрезались.
- **Адаптация к реальному оборудованию (`DeviceCapabilities`):** автоматически определяет возможности оборудования по живым снимкам без дополнительных системных вызовов — корректно адаптируясь к рабочим станциям с несколькими ГП, гибридным ноутбукам, безвентиляторным настольным ПК, платам ARM64 и виртуальным машинам (аккуратно обрабатывая `Zswap`, профили `Энергосбережение`, `Программный дисплей`, группировку столбцов для ЦП с `>64` ядрами, компактные шкалы оборотов вентиляторов с 5-значными значениями и индикаторы отсутствующего оборудования, занимающие `0 px`).

### Безопасная для RTD3 поддержка нескольких ГП и телеметрия без подпроцессов
- **Никогда не пробуждает спящие дискретные ГП:** проверяет `/sys/bus/pci/devices/<bdf>/power/runtime_status` *до* `Nvml::init()` и перед каждым запросом, переводит простаивающие ГП с загрузкой `0%` на 15-секундную задержку ADR 0003 после 3 отсчётов простоя, отфильтровывает всплески мощности после пробуждения и использует безопасное освобождение в D3cold (`mem::forget`), поэтому Pulse никогда не будит приостановленный ГП NVIDIA ни при опросе, ни при выходе.
- **Никаких подпроцессов телеметрии:** напрямую читает `/proc`, `/sys`, защищённую проверкой RTD3 `libnvidia-ml.so.1` и D-Bus через `zbus 6` (только Tokio) на безопасном по памяти Rust — никаких `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` или порождения оболочек.

### Оповещения без разрешений, учёт песочницы и 11 языков
- **Пороговые уведомления через портал в первую очередь:** проверяет встроенные правила для ЦП (загрузка и температура), ГП (загрузка и температура), ОЗУ, подкачки, заполненности дисков и низкого заряда батареи — а также пользовательские переопределения датчиков `hwmon` (температуры/вентиляторы) — с зонами гистерезиса и интервалами затишья, отправляя уведомления через не требующий разрешений `org.freedesktop.portal.Notification` (с нативным откатом на `org.freedesktop.Notifications`).
- **Продуманная интеграция с Flatpak:** однократно кэширует состояние песочницы через `OnceLock`, показывает аккуратные уведомления в стиле Frosted Glass в представлениях, ограниченных песочницей (PID и точки монтирования хоста), и запускает `cosmic-monitor` (или пользовательскую `system_monitor_command`, через `flatpak-spawn --host` во Flatpak) с токенами активации Wayland XDG и уборкой завершённых процессов без зомби-процессов через `pidfd_open` + `AsyncFd`.

> [!TIP]
> Щёлкните любую карточку сводки в Bento-сетке **«Обзор»**, чтобы сразу перейти к соответствующей подробной диагностической вкладке, — или настройте собственное поведение при нажатии и видимость каждого индикатора прямо в **«Настройки» → «Панель»**.

<details>
<summary><strong>Все 7 подробных диагностических вкладок</strong></summary>

1. **ЦП:** переключаемый мини-график с заливкой `60s` / `5m`, разбивка загрузки user/system/iowait, матрица столбцов по ядрам (рабочие станции с `>64` ядрами аккуратно группируются в 64 столбца) с поддержкой разреженных/гибридных `coretemp` и резервных температурных датчиков ARM64/платформы, регулятор/EPP/частоты `cpufreq`, средняя нагрузка и топ-5 процессов по ЦП.
2. **ГП:** переключатель нескольких ГП (NVIDIA NVML + Intel/AMD DRM), значок RTD3 `Сон (D3)`, обнаружение `Программный дисплей` (`simpledrm`, `virtio_gpu`, `vmwgfx`), частоты, потребляемая мощность и её лимит, VRAM/GTT, температуры горячей точки и памяти, отдельная пропускная способность `PCIe` TX/RX и включаемая по желанию загрузка движков DRM через `/proc/<pid>/fdinfo` для процессов того же UID.
3. **Датчики:** панель быстрого обзора основных вентиляторов с полукруглыми шкалами оборотов (включая целевые обороты и телеметрию неисправностей), показания скважности ШИМ, переключатели **«Закрепить на верхней панели»** в один щелчок и полное сгруппированное дерево чипов Linux `hwmon` (`coretemp`, `acpi_fan`, модули DDR5 `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` ГП).
4. **Диски:** мини-графики чтения/записи с двумя рядами для каждого устройства, сопоставление `dm_name` LUKS/LVM/RAID с базовыми дисками, диагностика состояния SMART для NVMe/ATA через `UDisks2` (`TtlCache` на `60 s` с ручным обновлением в один щелчок) и шкалы заполненности локальных файловых систем (без шума от удалённых ФС и bind-монтирований Flatpak).
5. **ОЗУ:** сегментированная кольцевая диаграмма ОЗУ «Занято/Кэш/Свободно», история `60s` / `5m`, коэффициент сжатия и экономия `ZRAM`, телеметрия Linux `Zswap`/`Zswapped`, дисковые устройства подкачки и топ-5 процессов по ОЗУ.
6. **Сеть:** сводка RX/TX по физическим интерфейсам, фильтры для виртуальных/контейнерных интерфейсов и VPN/Tailscale, мини-графики с двумя рядами для каждого сетевого адаптера, суммарные объёмы трафика за сеанс и с момента загрузки, счётчики ошибок и отброшенных пакетов, а также условно отображаемые метаданные Wi-Fi из `NetworkManager`: SSID, уровень сигнала и согласованная скорость.
7. **Питание:** состояние питания от сети, мощность заряда/разряда для одной и двух батарей, оставшееся время, здоровье батареи и число циклов (с точностью в Вт·ч по номинальному `voltage_min_design`), пороги заряда в режиме только чтения, показания потребляемой мощности ГП и живой профиль `system76-power` / `UPower.PowerProfiles` (`Производительность`, `Сбалансированный`, `Энергосбережение`), а также режим переключаемой графики.

</details>

<details>
<summary><strong>5 пресетов раскладки верхней панели в один щелчок</strong></summary>

Каждый пресет настроен так, чтобы с запасом укладываться в стандартный предел ширины крыла панели COSMIC `<= 500 px`:

| Пресет | Ширина по умолчанию | Входящие модули | Лучше всего подходит для |
| :--- | :---: | :--- | :--- |
| **Минимализм** | `123 px` | ЦП % · ОЗУ % *(Без рамки)* | Сверхкомпактных панелей и узких доков |
| **Произв. Pro** *(по умолчанию)* | `483 px` | Мини-график ЦП + % + °C корпуса · ГП % + °C · Полоса ОЗУ + % · Сеть ↓/↑ | Рабочих станций, игр и повседневной работы |
| **Термоконтроль** | `427 px` | ЦП % + °C корпуса · ГП °C + Вт · Макс. обороты вентилятора · Диски R/W *(Раздельный)* | Охлаждения, температур и дискового ввода-вывода |
| **Энергопанель** | `498 px` | ЦП % + °C · ГП %/D3 · ОЗУ % · Диски R/W · Сеть ↓/↑ · Батарея % + Вт *(Мелкий)* | Ноутбуков и рабочих станций с полной телеметрией |
| **Только микрокольца** | `146 px` | Радиальные кольца для ЦП · ГП · ОЗУ · Батареи *(батарея автоматически скрывается на настольных ПК)* | Плотных верхних панелей в стиле значков |

</details>

<details>
<summary><strong>Трёхуровневая цветовая студия и все 13 подобранных палитр</strong></summary>

Откройте **«Настройки» → «Цвета»**, чтобы настроить каждый визуальный слой прямо во всплывающем окне шириной 440 px:

- **Уровень 1 — 13 подобранных палитр:** *Системная (живой акцент)*, *Бирюза и янтарь*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Тепловая карта*, *Монохром* и *Киберпанк-неон*.
- **Уровень 2 — переопределения для модулей и элементов:** независимая тонкая настройка 9 элементов цвета и прозрачности заливки (глобально или для отдельного модуля) во всех 8 доменах `ModuleId` (**ЦП**, **ГП**, **Память**, **Температура**, **Вентилятор**, **Накопители**, **Сеть**, **Батарея**).
- **Уровень 3 — студия RGBA / HSVA / HEX и защита WCAG 2.1:** регулируйте ползунки тона/насыщенности/яркости/прозрачности, вставляйте HEX-коды `#RRGGBB` / `#RRGGBBAA`, переключайтесь между сплошным цветом и пороговыми градиентами «Норма→Внимание→Критично», включайте автоматическую защиту контраста **WCAG 2.1 AA / AAA** и экспортируйте/импортируйте проверенные наборы тем в формате **RON** или **JSON** (не более `64 KiB`).

</details>

---

## Архитектура

Pulse обеспечивает строгие границы между крейтами на этапе компиляции, чтобы сборщики аппаратных данных и модели конфигурации оставались полностью автономными (headless), тестируемыми и изолированными от GUI-тулкитов:

```mermaid
flowchart LR
    subgraph T["crates/pulse-telemetry (MPL-2.0 · Zero GUI / wgpu)"]
        HOT["Hot Tier<br/>OwnedFd + pread64<br/>/proc · coretemp · RTD3 NVML"]
        WARM["Warm Tier<br/>Open-on-Demand<br/>hwmon · cpufreq · PCIe · fdinfo"]
        COLD["Cold / Push Tier<br/>Tokio-Only zbus 6<br/>SMART 60s · Power · Wi-Fi"]
        ENG["TelemetryEngine<br/>PollMask · 60s/300s Rings"]
        HOT & WARM & COLD --> ENG
    end

    subgraph C["crates/pulse-config (MPL-2.0 · Zero GUI)"]
        CFG["PulseConfig v1 (RON)<br/>DeviceCapabilities<br/>TopBarFitPlan · PollPlan<br/>3-Tier RGBA / WCAG 2.1"]
    end

    subgraph A["crates/cosmic-ext-applet-pulse (GPL-3.0-only · Zero wgpu)"]
        POLLER["pulse-poller Thread<br/>mpsc::recv_timeout<br/>XDG Portal Alerts"]
        UI["PanelRenderKey Gate<br/>libcosmic tiny-skia UI<br/>Top Bar · 440 px Bento<br/>7 Tabs · Settings · pidfd"]
        POLLER --> UI
    end

    ENG -->|"SystemSnapshot"| CFG
    ENG -->|"Sweeps"| POLLER
    CFG -->|"PollPlan"| POLLER
    CFG -->|"Theme & Fit"| UI
```

> [!NOTE]
> **Почему без `wgpu`?** Включение Vulkan/Mesa `wgpu` в долгоживущем апплете панели Wayland обычно добавляет `~150–300 MiB` резидентной памяти (RSS) на драйвер и контекст и пробуждает дискретные ГП. Pulse выполняет чёткую отрисовку с помощью программной растеризации `iced_tiny_skia`, удерживая потребление памяти при закрытой панели ниже `30 MiB` RSS (`24.9 MiB` PSS) и мгновенно освобождая весь SHM-буфер всплывающего окна HiDPI объёмом `10.27 MiB` при каждом закрытии.

---

## Проверенный бюджет производительности в реальных условиях

Все приведённые ниже измерения выполнены вживую в Pop!_OS 26.04 LTS `cosmic-panel 1.12.0` на **System76 Bonobo WS** (24-ядерный Intel Core Ultra 9 275HX, NVIDIA GeForce RTX 5090 Laptop GPU с драйвером `595.104.02`, 3840×2400 @ 200% HiDPI, Linux `7.2.15`). Полная методика, перечень потоков `/proc/<pid>/task/*/comm`, таблицы системных вызовов `strace -c`, 20-кратная проверка на утечки и воспроизводимые команды аудита описаны в [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

| Показатель | Целевой бюджет | Результат живого измерения | Примечания |
| :--- | :--- | :--- | :--- |
| **Размер релизного бинарного файла** | Компактный, без библиотек ГП | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, без отладочных символов (вкл. 11 локалей Fluent / `14,289` ключей и `DeviceCapabilities`, `+4.31%` относительно базовой сборки с 1 локалью; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` показывает зависимости только от `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Потоки в закрытом простое (без ГП / RTD3)** | `<= 8` потоков | **`8` потоков** (`8` мин. / `8` макс.) | `TOKIO_WORKER_THREADS=1`, единственный поток ОС `pulse-poller`; отображено `0` библиотек NVIDIA/CUDA |
| **Потоки в закрытом простое (NVML, активный D0)** | Задокументировать точную разницу | **`9` потоков** | `+1` поток драйвера NVIDIA `cuda0000b00002d`, когда дискретный ГП удерживается в активном состоянии PCI D0 |
| **Скрытый ГП без NVML** | Скрытый ГП пропускает NVML | **`0 kB` NVML / `8` потоков** | Включённый последний индикатор ГП, скрытый из-за нехватки места на панели, отображает `0` файлов `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS в закрытом простое (без ГП / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FD; glibc `M_ARENA_MAX=2` |
| **RSS в закрытом простое (NVML, активный D0)** | Задокументировать точную разницу | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | `+20.09 MiB` прирост от драйвера NVIDIA (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FD |
| **ЦП в закрытом простое (120 s)** | `< 0.5%` одного ядра | **`0.083%`** без ГП / **`0.108%`** активный D0 | **`-23.1%`** / **`-13.4%`** относительно базового уровня до оптимизации при интервале опроса `2 s` в закрытом состоянии |
| **Гигиена `strace` в установившемся режиме** | `0` `execve`, `0` циклов `timerfd` | **`0` `execve` телеметрии**, **`0` `timerfd_settime`** | `48.19` системных вызовов/с без ГП (`888` `pread64` против `10` `openat` за `62.7 s`); всего **`2` `ioctl` NVML за `32.6 s`** (задержка ADR 0003 15 s) |
| **20-кратная проверка утечек при открытии/закрытии всплывающего окна** | `0` утечек | **`0` утечек потоков, SHM и FD** (20/20) | `9 ↔ 10 ↔ 9` потоков, `464 ↔ 10,976 ↔ 464 kB` SHM, мгновенно `114 → 83` FD через `+0.3 s` (`5/5` подтверждено на `86c0533`); `~12.2 MiB` освобождается при каждом закрытии |
| **ЦП при открытом всплывающем окне (440 px @ 200% HiDPI)** | Честное живое измерение | **`2.53%`** «Обзор» (`1 Hz`, **`-11.8%`**) | Пауза (`0 Hz`): `1.00%` (`0.25%` UI); 7 вкладок: **`0.58%–3.00%`** (**ГП `-31.6%`**, **Диски `-46.4%`**, **Питание `-30.1%`**); «Настройки»: **`0.60%`** |
| **Стресс-тесты P0 на переполнение и устойчивость** | Ни зависаний, ни сбоев, ни паник | **Все пройдены** | Все 5 пресетов + 8 модулей при крупном шрифте (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` с открытыми «Настройками» (`0` ошибок панели/всплывающего окна), а также 25 переключений темы и восстановление после повреждённого RON |

> [!NOTE]
> **Прозрачность потоков:** собственный стек D-Bus Pulse (`zbus 6.6.0`) работает строго только на Tokio без зависимостей `async-io`/`blocking`; единственные потоки `async-io` + `blocking-1` принадлежат исключительно вышестоящему `libcosmic` `a11y` (`accesskit_unix@6c20249` → `zbus 5.19.0`). Полный перечень потоков см. в [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

### Честное сравнение с аналогами

Каждый из перечисленных ниже мониторов ориентирован на свой рабочий стол или свою философию дизайна. Вот честное архитектурное сравнение, показывающее место Pulse:

| Возможность | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Лёгкие апплеты COSMIC** *(например, `minimon`, на основе `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Целевой рабочий стол** | Нативно для Pop!_OS COSMIC™ 26.04+ (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Панель COSMIC™ (`libcosmic`) |
| **Отрисовка / инициализация ГП** | Программная отрисовка `tiny-skia` (функция `wgpu` не включена) | Композитор GNOME Shell (Clutter/Cogl) | Обычно стандартный `libcosmic` (инициализация `wgpu` / Vulkan) или минимальный текст |
| **Настройка потоков среды выполнения и кучи** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Работает внутри JS-процесса `gnome-shell` | Обычно стандартная среда Tokio, масштабируемая по числу ядер |
| **Сбор телеметрии** | Трёхуровневый Rust с учётом шин (`Hot` `OwnedFd`+`pread64` / `Warm` по запросу / `ColdPush` D-Bus) | GJS + `libgtop` + периодические опросы CLI/sysfs | Обычно снимки крейта `sysinfo` |
| **Отсутствие подпроцессов телеметрии** | Да — строго никаких оболочек и CLI-утилит | Частично (вспомогательные утилиты вроде `nvidia-smi` / `sensors` для некоторых бэкендов) | Обычно да (через `sysinfo`) |
| **Защита NVIDIA RTD3 D3cold** | Проверка PCI `runtime_status` до инициализации + задержка простоя ADR 0003 15 s + безопасное освобождение в D3cold | Настраиваемый опрос / внешняя утилита | Часто отсутствует или будит дискретный ГП при опросе |
| **Глубокая диагностика и датчики** | Bento-панель «Обзор» Frosted Glass шириной 440 px + 7 вкладок (вкл. полный `hwmon`, SMART, ZRAM/Zswap, питание) | Богатые всплывающие меню и графики GNOME | Компактная верхняя панель / лёгкая всплывающая сводка |
| **Темы и специальные возможности** | Встроенная трёхуровневая цветовая студия RGBA/WCAG 2.1, 13 палитр, наборы RON/JSON, `a11y` | Обширные настройки стилей GNOME | Наследует базовую тему / акцент COSMIC |
| **Модель привилегий** | Строго только чтение, никаких `sudo`/Polkit, никакого `X-HostWaylandDisplay`, Flatpak `--device=dri` | Расширение GNOME Shell (внутри процесса) | Зависит от апплета |

---

## Установка и быстрый старт

### 1. COSMIC Store / Flatpak (установка в песочнице)

После публикации в [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak) найдите **Pulse** в **COSMIC Store** или добавьте удалённый репозиторий Flatpak COSMIC и установите из терминала:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Внутри песочницы Flatpak изоляция пространств имён PID и монтирования Linux ограничивает доступ к спискам процессов хоста в `/proc/<pid>` и к точкам монтирования хоста. Pulse поддерживает в песочнице строгий принцип наименьших привилегий (только `--device=dri`, никаких `--filesystem=host` или `--filesystem=/sys/*`) и показывает в этих представлениях ненавязчивую кнопку **«Открыть Системный монитор»** в один щелчок. Если вам нужен полный доступ к процессам и точкам монтирования хоста без ограничений песочницы прямо в Pulse, установите нативный пакет `.deb`, описанный ниже.

### 2. Нативный пакет `.deb` (полная телеметрия хоста)

Скачайте последний `.deb` и `SHA256SUMS` со страницы [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), проверьте контрольную сумму и установите:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Или соберите `.deb` локально из исходного кода (требуется [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Сборка из исходного кода и офлайн-пакетирование для дистрибутивов

Установите стабильный Rust `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) и нативные заголовочные файлы для сборки в Pop!_OS:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Клонируйте репозиторий, соберите релизный бинарный файл с fat LTO (`just`) и установите его в `~/.local` (по умолчанию) или в собственный префикс:

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# Build optimized release binary and install to ~/.local
just
just prefix="$HOME/.local" install

# Or install system-wide / uninstall
just prefix=/usr/local install
just uninstall
```

**Для сопровождающих пакетов дистрибутивов (`rootdir` / `DESTDIR` и офлайн-вендоринг):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Добавление Pulse на панель или док COSMIC

1. Откройте **Параметры COSMIC** → **Рабочий стол** → **Панель** (или **Док**).
2. Нажмите **Настроить апплеты панели** → **Добавить апплет**.
3. Выберите **Pulse** и разместите его в нужной части панели (**Начало**, **Центр** или **Конец**).

---

## Поддерживаемые языки

Pulse поставляется с **11 полными локалями первой волны с направлением письма слева направо** (**всего `14,289` проверенных ключей Fluent; `1,299` ключей на локаль**), встроенными через [`i18n-embed`](https://crates.io/crates/i18n-embed) и [Project Fluent](https://projectfluent.org/), а также с метаданными `.desktop` и AppStream `metainfo.xml` на 11 языках и переведённой документацией в [`docs/i18n/`](..):

| Локаль | Язык | Каталог UI | Документация |
| :--- | :--- | :--- | :--- |
| `en` | Английский *(канонический резервный)* | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Немецкий (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Испанский (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Французский (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Итальянский (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Японский (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Корейский (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Польский (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Португальский — Бразилия (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](../pt-BR/README.md) |
| `ru` | Русский (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](./README.md) |
| `zh-Hans` | Китайский упрощённый (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Автоматическое согласование локали рабочего стола COSMIC:** корректно сопоставляет региональные теги рабочего стола (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) и загружает в память только активную локаль и английский резервный вариант (`+844 kB` `RssAnon`, измерено вживую в `de_DE.UTF-8`).
- **Строгая проверка в CI (`just check-i18n`):** обеспечивает 100% соответствие ключей и переменных во всех 11 локалях, 4 формы множественного числа CLDR для славянских языков (`ru`, `pl`), ограничения размера UTF-8 в байтах для `PanelStr` (`<= 32` B) и `A11yStr` (`<= 64` B), сохранение товарных знаков и бюджеты ширины всплывающего окна `440 px`.

---

## Строго только чтение и принцип наименьших привилегий

Pulse построен на проверяемых границах безопасности, соблюдение которых контролируется в CI:

- **Телеметрия строго только для чтения:** читает только `/proc`, `/sys`, защищённую проверкой RTD3 `libnvidia-ml.so.1` и конечные точки D-Bus в режиме только чтения. Никогда не записывает в `/sys` и узлы управления оборудованием.
- **Никакого повышения привилегий:** никогда не запрашивает `root`, `sudo`, `CAP_SYS_RAWIO` или аутентификацию Polkit.
- **Никаких подпроцессов телеметрии:** никогда не вызывает оболочки, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` или `ps`.
- **Никакого `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` полностью обходится без `X-HostWaylandDisplay`.
- **Минимальная песочница Flatpak:** использует только `--device=dri` (никогда `--device=all`, `--filesystem=/sys/*` или `--filesystem=host`), ограничивает `--share=network` исключительно видимостью сетевых интерфейсов хоста в `/proc/net/dev` (никаких исходящих сокетов) и отправляет оповещения через не требующий разрешений `org.freedesktop.portal.Notification`.

Полную таблицу аудита `finish-args` Flatpak, модель угроз и SLA для конфиденциальных сообщений об уязвимостях см. в [`SECURITY.md`](./SECURITY.md).

---

## Участие и разработка

Мы рады вашему вкладу! Все pull request’ы должны соответствовать правилам оригинальности «чистой комнаты» Pulse, требованиям к заголовкам SPDX, архитектурным инвариантам и **Developer Certificate of Origin (`git commit -s`)**.

### Команды быстрой проверки

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Границы крейтов рабочего пространства

| Крейт | Лицензия | Назначение и допустимые зависимости |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Автономный (headless) трёхуровневый движок телеметрии Linux (`Hot` / `Warm` / `ColdPush`, 8 аппаратных доменов, `RingBuffer`). **Никаких** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` или `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Версионированная схема `cosmic-config` v1 (RON), трёхуровневые темы RGBA/WCAG, `DeviceCapabilities` и `TopBarFitPlan`/`PollPlan`. **Только** `cosmic-config` (`macro`), `serde`, `ron` и `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Бинарный файл апплета панели COSMIC: `pulse-poller`, верхняя панель без дрожания, Bento-панель «Обзор» Frosted Glass шириной 440 px, 7 вкладок, «Настройки» и цветовая студия, оповещения через портал и интерфейс Fluent на 11 языках. |

### Добавление сборщика датчиков или перевода

- **Новый аппаратный датчик / сборщик:** реализуйте чистый, покрытый модульными тестами парсер в режиме только чтения в `crates/pulse-telemetry` (выбрав подходящий уровень `Hot`, `Warm` или `ColdPush` и убедившись в отсутствии подпроцессов и операций записи), предоставьте нужный флаг возможностей через `pulse_config::DeviceCapabilities`, подключите представление UI с ключами `fl!()` и проведите живой замер с помощью `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Новый или улучшенный перевод:** отредактируйте каталоги Fluent в `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (или зеркала документации в `docs/i18n/<locale>/`), сохраняйте названия брендов и товарных знаков дословно и выполните `just check-i18n && just test`.

### Указатель документации

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — настройка среды разработки, границы крейтов, инварианты, руководство по локализации и политика DCO
- [`SECURITY.md`](./SECURITY.md) — модель угроз, полный аудит `finish-args` Flatpak и сообщение об уязвимостях
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — живые замеры в Pop!_OS 26.04, перечень потоков, аудит `strace` и 20-кратная проверка на утечки
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — контрольный список выпуска и распространения (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — полная история выпусков

---

## Лицензирование и указание товарных знаков

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** распространяется по лицензии **GNU General Public License v3.0 only (`GPL-3.0-only`)** — см. [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** и **`crates/pulse-config`** распространяются по лицензии **Mozilla Public License 2.0 (`MPL-2.0`)** — см. [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ является товарным знаком System76, Inc. Pulse (`cosmic-ext-applet-pulse`) — независимый проект сообщества, не связанный с System76, Inc. и не одобренный ею. См. [`NOTICE`](../../../NOTICE).

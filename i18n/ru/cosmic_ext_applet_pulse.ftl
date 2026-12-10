# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Неизвестно
common-none = Нет
common-enabled = Включено
common-disabled = Отключено
common-active = Активно
common-paused = На паузе
common-pause = Пауза
common-reset = Сбросить
common-apply = Применить
common-cancel = Отмена
common-save = Сохранить
common-refresh = Обновить
common-copy = Копировать
common-default = По умолчанию
common-custom = Своё

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA (крупный)
contrast-low = Низкий

### Color Palettes
palette-system-native = Системная (живой акцент)
palette-teal-amber = Бирюза и янтарь
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Тепловая карта
palette-monochrome = Монохром
palette-cyberpunk-neon = Киберпанк-неон

### Top-Bar Item Categories
item-category-cpu = ЦП
item-category-gpu = ГП
item-category-memory = Память
item-category-fan-sensor = Вентилятор / датчик
item-category-storage = Накопители
item-category-network = Сеть
item-category-battery = Батарея
item-category-separator = Разделитель

### Top-Bar Layout Presets
preset-minimalist = Минимализм
preset-performance-pro = Произв. Pro
preset-thermal-watcher = Термоконтроль
preset-power-bar = Энергопанель
preset-micro-rings-only = Только микрокольца

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Изолировано в Flatpak — для полного просмотра процессов и точек монтирования хоста используйте Системный монитор или нативный пакет `.deb`
sandbox-open-system-monitor = Открыть Системный монитор
sandbox-open-system-monitor-desc = Запустить Системный монитор COSMIC на хосте для полного просмотра процессов и точек монтирования

### Popover Shell, Header & Footer
popup-sampling-telemetry = Сбор данных телеметрии…

header-tab-overview = Обзор
header-tab-cpu = ЦП
header-tab-gpu = ГП
header-tab-fans = Датчики
header-tab-storage = Диски
header-tab-memory = ОЗУ
header-tab-net = Сеть
header-tab-power = Питание
header-tab-desc-selected = Вкладка «{ $label }», выбрана
header-tab-desc-switch = Перейти на вкладку «{ $label }»

header-power-profile-performance = Производит.
header-power-profile-balanced = Баланс
header-power-profile-battery = Экономия
header-power-profile-power-saver = Экономия

header-pause-name = Приостановить телеметрию
header-pause-desc = Заморозить обновление данных телеметрии и графиков во всплывающем окне
header-pause-tooltip = Приостановить обновление данных
header-pause-resume-name = Возобновить телеметрию
header-pause-resume-desc = Обновление телеметрии заморожено; активируйте, чтобы возобновить опрос
header-pause-resume-tooltip = Пауза — нажмите, чтобы продолжить

header-settings-name = Настройки
header-settings-desc = Открыть настройки Pulse
header-settings-desc-active = Настройки Pulse, выбрано
header-settings-tooltip = Настройки Pulse
header-settings-tooltip-active = Настройки (открыты)

header-close-name = Закрыть Pulse
header-close-desc = Закрыть всплывающее окно Pulse
header-close-tooltip = Закрыть всплывающее окно

footer-customize-top-bar = Настроить панель
footer-customize-top-bar-desc = Открыть настройки Pulse для настройки индикаторов верхней панели и готовых раскладок
footer-system-monitor = Сис. монитор
footer-system-monitor-desc = Запустить Системный монитор COSMIC
footer-system-monitor-custom-desc = Запустить { $cmd }
footer-back-overview-desc = Вернуться на панель «Обзор»
footer-net-offline = Не в сети
footer-net-strip-desc = Открыть вкладку сведений о сети

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (все индикаторы скрыты)
panel-fallback-name = Pulse — монитор оборудования
panel-pill-desc-selected = Выбрано; нажмите, чтобы закрыть окно Pulse
panel-pill-desc-open-close = Окно Pulse открыто; нажмите, чтобы закрыть
panel-pill-desc-switch-tab = Переключить вкладку окна Pulse
panel-pill-desc-open = Открыть окно Pulse
panel-a11y-telemetry = { $prefix }: телеметрия
panel-a11y-disabled = { $prefix }: выкл.
panel-pill-cpu = ЦП
panel-pill-gpu = ГП
panel-pill-memory = Память
panel-pill-sensor = Датчик
panel-pill-fan = Вентилятор
panel-pill-storage = Диск
panel-pill-network = Сеть
panel-pill-battery = Батарея
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Набор темы вставлен — нажмите «Импорт», чтобы применить
applet-clipboard-empty = Буфер обмена пуст или недоступен
applet-copied-hex = { $hex } скопирован в буфер обмена
applet-custom-theme-name = Своя тема Pulse
applet-exported-theme-bundle = Набор темы экспортирован
applet-copied-theme-bundle = Набор темы скопирован в буфер обмена
applet-imported-theme-bundle = Набор темы импортирован и применён
applet-theme-bundle-err-too-large = Размер набора темы ({ $bytes } байт) превышает максимум ({ $max } байт)
applet-theme-bundle-err-schema = Неподдерживаемая версия схемы набора темы: { $version } (поддерживается: { $supported })
applet-theme-bundle-err-invalid-name = Недопустимое имя набора темы: { $reason }
applet-theme-bundle-err-invalid-author = Недопустимый автор набора темы: { $reason }
applet-theme-bundle-err-invalid-contrast = Недопустимый минимальный коэффициент контраста { $value }; ожидается конечное значение в диапазоне [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Недопустимая прозрачность для «{ $field }»: { $value }; ожидается конечное значение в диапазоне [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Не удалось закодировать набор темы RON: { $error }
applet-theme-bundle-err-ron-decode = Не удалось декодировать набор темы RON: { $error }
applet-theme-bundle-err-json-encode = Не удалось закодировать набор темы JSON: { $error }
applet-theme-bundle-err-json-decode = Не удалось декодировать набор темы JSON: { $error }
applet-sent-test-alert = Тестовое оповещение отправлено через { $backend }
applet-sysmon-invalid-chars = Команда системного монитора не может содержать символы NUL или перевода строки
applet-sysmon-set = Команда системного монитора: { $command }
applet-exported-config = Полная конфигурация v1 экспортирована в RON
applet-export-config-failed = Не удалось экспортировать конфигурацию: { $error }
applet-copied-config = Полная конфигурация RON скопирована в буфер обмена
applet-reset-defaults-done = Все настройки Pulse сброшены к значениям по умолчанию

### Desktop Alerts & Notifications
alerts-backend-portal = Портал XDG (org.freedesktop.portal.Notification)
alerts-backend-fdo = Уведомления рабочего стола (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: высокая загрузка ЦП
alerts-cpu-usage-warn-body = Загрузка ЦП достигла { $usage }% (предупреждение ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: критическая загрузка ЦП
alerts-cpu-usage-critical-body = Загрузка ЦП достигла { $usage }% (критично ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: высокая температура ЦП
alerts-cpu-temp-critical-title = Pulse: критическая температура ЦП
alerts-cpu-temp-body = Температура корпуса ЦП: { $current } (порог ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: высокая загрузка ГП
alerts-gpu-usage-warn-body = Загрузка ГП достигла { $usage }% (предупреждение ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: критическая загрузка ГП
alerts-gpu-usage-critical-body = Загрузка ГП достигла { $usage }% (критично ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: высокая температура ГП
alerts-gpu-temp-critical-title = Pulse: критическая температура ГП
alerts-gpu-temp-body = Температура ГП: { $current } (порог ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: высокое использование памяти
alerts-memory-usage-warn-body = Использование ОЗУ достигло { $usage }% (предупреждение ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: критическое использование памяти
alerts-memory-usage-critical-body = Использование ОЗУ достигло { $usage }% (критично ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: высокое использование подкачки
alerts-swap-usage-warn-body = Использование подкачки достигло { $usage }% (предупреждение ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: критическое использование подкачки
alerts-swap-usage-critical-body = Использование подкачки достигло { $usage }% (критично ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: диск почти заполнен
alerts-disk-usage-warn-body = Файловая система { $mount } заполнена на { $usage }% (предупреждение ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: диск критически заполнен
alerts-disk-usage-critical-body = Файловая система { $mount } заполнена на { $usage }% (критично ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: низкий заряд батареи
alerts-battery-low-warn-body = Батарея { $battery }: осталось { $percent }% (предупреждение ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: критический заряд батареи
alerts-battery-low-critical-body = Батарея { $battery }: осталось { $percent }% (критично ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: высокое значение датчика — { $label }
alerts-sensor-critical-title = Pulse: критическое значение датчика — { $label }
alerts-sensor-default-title = Pulse: оповещение датчика — { $label }
alerts-sensor-body = { $label }: достигнуто { $current } (порог ≥ { $threshold })
alerts-test-title = Тестовое оповещение Pulse
alerts-test-mode-enabled = включены
alerts-test-mode-preview = предпросмотр
alerts-test-body = Оповещения рабочего стола: { $mode } · активных правил: { $count } · интервал { $cooldown } с
alerts-err-both-failed = Ошибка портала ({ $portal }); ошибка уведомлений рабочего стола ({ $fdo })
alerts-err-dbus-timeout = Истекло время подключения к сеансовой шине D-Bus
alerts-err-dbus-connect = Ошибка подключения к сеансовой шине D-Bus: { $error }
alerts-err-portal-timeout = Истекло время вызова уведомления портала
alerts-err-fdo-timeout = Истекло время вызова уведомления рабочего стола

# === Overview Cards ===
overview-severity-warn = предупреждение
overview-severity-critical = критично

## Overview: CPU Card
overview-cpu-title = ЦП
overview-cpu-sampling-cores = Опрос ядер…
overview-cpu-fallback-model = Процессор
overview-cpu-avg-freq = сред. { $freq }
overview-cpu-load-avg = нагр. { $load }
overview-cpu-load-5m = 5м { $load }
overview-cpu-sampling = опрос…
overview-cpu-cores-compact = { $total } яд.
overview-cpu-cores-online-compact = { $online }/{ $total } яд.
overview-cpu-a11y-name = Карточка сводки ЦП
overview-cpu-a11y-utilization = { $model }, загрузка { $usage }
overview-cpu-a11y-package-temp = корпус { $temp }
overview-cpu-a11y-peak-freq = пик { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } ядро
        [few] { $count } ядра
        [many] { $count } ядер
       *[other] { $count } ядра
    }
overview-cpu-a11y-cores-online = В сети { $online } из { $total } ядер
overview-cpu-a11y-desc = { $summary }. Открыть подробную вкладку ЦП.

## Overview: GPU Card
overview-gpu-title = ГП
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Пробуждение…
overview-gpu-status-sleeping-d3 = Сон (D3)
overview-gpu-software-display = Программный дисплей
overview-gpu-wakes-on-demand = Пробуждение по запросу
overview-gpu-clock-bar-label = Частота GT
overview-gpu-status-standby = Ожидание
overview-gpu-status-resuming = Возобновление…
overview-gpu-runtime-pm = Runtime PM
overview-gpu-no-supported = Нет поддерживаемого ГП
overview-gpu-none-detected = Не обнаружено
overview-gpu-unavailable = Недоступно
overview-gpu-drm-title = ГП { $vendor }
overview-gpu-drm-title-driver = ГП { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = макс. { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Частоты
overview-gpu-footer-clock-range = Диапазон частот
overview-gpu-footer-max-clock = Макс. частота
overview-gpu-footer-driver = Драйвер
overview-gpu-a11y-name = Карточка сводки ГП
overview-gpu-a11y-name-named = Сводка ГП: { $name }
overview-gpu-a11y-none = Поддерживаемые ГП не обнаружены. Открыть вкладку ГП.
overview-gpu-a11y-active-nvidia = { $name } активен: загрузка { $usage }, { $temp }, { $power }, VRAM { $vram }. Открыть вкладку ГП.
overview-gpu-a11y-active-nvidia-hybrid = { $name } активен: загрузка { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion }: { $companion_status }. Открыть вкладку ГП.
overview-gpu-a11y-state-waking-d3 = пробуждается из D3
overview-gpu-a11y-state-sleeping-d3 = в режиме сна D3
overview-gpu-a11y-dormant = { $name } { $state }. Открыть вкладку ГП.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu }: { $value }. Открыть вкладку ГП.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu }: { $value }, { $detail }. Открыть вкладку ГП.
overview-gpu-a11y-active-drm = { $name } активен: { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Открыть вкладку ГП.

## Overview: Memory Card
overview-memory-title = Память
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Подкачка
overview-memory-swapfile = Файл подкачки
overview-memory-swap-partition = Раздел подк.
overview-memory-disk-swap = Подкачка на диске
overview-memory-legend-active = Занято
overview-memory-legend-cache = Кэш
overview-memory-legend-free = Своб.
overview-memory-status-off = Выкл.
overview-memory-status-idle = Простой
overview-memory-status-no-swap = Нет подкачки
overview-memory-status-zram-only = Только ZRAM
overview-memory-status-high = Высокое
overview-memory-status-crit = Крит.
overview-memory-a11y-name = Карточка сводки памяти
overview-memory-a11y-sampling = Сбор данных о памяти. Открыть подробную вкладку «Память».
overview-memory-a11y-ram = ОЗУ { $percent }, активно { $used_of_total }, кэш { $cache }, свободно { $free }.
overview-memory-a11y-zram-compressed = ZRAM { $orig } (сжато { $compr }, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM простаивает.
overview-memory-a11y-no-swap = Подкачка не настроена.
overview-memory-a11y-zram-only = Только ZRAM, без подкачки на диске.
overview-memory-a11y-disk-swap-idle = { $label } простаивает ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Открыть подробную вкладку «Память».

## Overview: Storage Card
overview-storage-title = Накопители
overview-storage-flatpak-sandbox-note = Ёмкость точек монтирования хоста скрыта в песочнице Flatpak
overview-storage-mounts-unavailable-note = Ёмкость смонтированных файловых систем недоступна
overview-storage-smart-ok = SMART ОК
overview-storage-smart-warn = SMART ВНИМ.
overview-storage-read-only-badge = RO
overview-storage-wear = Износ { $percent }%
overview-storage-fallback-drive = Накопитель
overview-storage-empty = Накопители и точки монтирования не обнаружены
overview-storage-empty-flatpak = Накопители UDisks2 и блочные устройства не обнаружены
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } точка монтирования — см. вкладку «Диски»
        [few] +{ $count } точки монтирования — см. вкладку «Диски»
        [many] +{ $count } точек монтирования — см. вкладку «Диски»
       *[other] +{ $count } точки монтирования — см. вкладку «Диски»
    }
overview-storage-a11y-name = Накопители
overview-storage-a11y-io = Суммарный ввод-вывод { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } смонтированная файловая система, максимум { $percent } на { $mount }.
        [few] { $count } смонтированные файловые системы, максимум { $percent } на { $mount }.
        [many] { $count } смонтированных файловых систем, максимум { $percent } на { $mount }.
       *[other] { $count } смонтированной файловой системы, максимум { $percent } на { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } накопитель через UDisks2.
        [few] { $count } накопителя через UDisks2.
        [many] { $count } накопителей через UDisks2.
       *[other] { $count } накопителя через UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Активен порог предупреждения.
overview-storage-a11y-critical = Активно критическое оповещение о накопителе.
overview-storage-a11y-open-tab = Открыть вкладку «Диски».

## Overview: Fans & Thermals Card
overview-fans-title = Охлаждение
overview-fans-badge-crit = Крит.
overview-fans-badge-warn = Вним.
overview-fans-unit-rpm = об/мин
overview-fans-passive-no-fans = Нет датчиков вентиляторов
overview-fans-vm-empty-title = Нет датчиков температуры и вентиляторов
overview-fans-vm-empty-sub = Аппаратные датчики недоступны
overview-fans-all-hidden = Все вентиляторы скрыты
overview-fans-overflow = ещё +{ $count } · макс. { $max_rpm } об/мин
overview-fans-no-board-thermals = Нет датчиков платы
overview-fans-thermals-hidden = Температуры скрыты
overview-fans-fallback-fan = Вентилятор { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Плата
overview-fans-thermal-battery = Батарея
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Карточка сводки вентиляторов и температур
overview-fans-a11y-passive = Пассивное охлаждение, вентиляторы не обнаружены
overview-fans-a11y-all-hidden = Все обнаруженные вентиляторы скрыты
overview-fans-a11y-fan-item = { $label } { $rpm } об/мин
overview-fans-a11y-fan-overflow = ещё +{ $count } (макс. { $max_rpm } об/мин)
overview-fans-a11y-fans-list = Вентиляторы: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp }, предупреждение
overview-fans-a11y-thermal-item-critical = { $label } { $temp }, критично
overview-fans-a11y-thermals-list = Температуры: { $items }
overview-fans-a11y-open-tab = Открыть подробную вкладку вентиляторов и датчиков
overview-fans-a11y-open-tab-warn = Превышен порог предупреждения по температуре; откройте вкладку вентиляторов и датчиков
overview-fans-a11y-open-tab-critical = Превышен критический порог температуры; откройте вкладку вентиляторов и датчиков

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Сеть
tab-net-empty-no-interfaces-title = Нет сетевых интерфейсов
tab-net-empty-no-interfaces-subtitle = На этом хосте не обнаружено сетевых интерфейсов.
tab-net-empty-filtered-title = Все интерфейсы скрыты
tab-net-empty-filtered-both = Скрыто виртуальных интерфейсов: { $virtual_count }, интерфейсов VPN: { $vpn_count }. Чтобы показать их, используйте кнопки фильтров выше.
tab-net-empty-filtered-virtual =
    { $count ->
        [one] { $count } виртуальный/контейнерный интерфейс скрыт. Включите фильтр «Виртуальные» выше, чтобы показать его.
        [few] { $count } виртуальных/контейнерных интерфейса скрыты. Включите фильтр «Виртуальные» выше, чтобы показать их.
        [many] { $count } виртуальных/контейнерных интерфейсов скрыто. Включите фильтр «Виртуальные» выше, чтобы показать их.
       *[other] { $count } виртуального/контейнерного интерфейса скрыто. Включите фильтр «Виртуальные» выше, чтобы показать их.
    }
tab-net-empty-filtered-vpn =
    { $count ->
        [one] { $count } интерфейс VPN скрыт. Включите фильтр VPN выше, чтобы показать его.
        [few] { $count } интерфейса VPN скрыты. Включите фильтр VPN выше, чтобы показать их.
        [many] { $count } интерфейсов VPN скрыто. Включите фильтр VPN выше, чтобы показать их.
       *[other] { $count } интерфейса VPN скрыто. Включите фильтр VPN выше, чтобы показать их.
    }
tab-net-empty-filtered-generic = Все интерфейсы сейчас скрыты активными фильтрами.
tab-net-link-up = Подключено
tab-net-link-lower-layer-down = Нет сигнала
tab-net-link-dormant = Неактивно
tab-net-link-down = Отключено
tab-net-link-unknown = Неизвестно
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Мост
tab-net-kind-virtual = Виртуальный
tab-net-kind-loopback = Петлевой
tab-net-kind-other = Другой
tab-net-summary-primary = Основной: { $name }
tab-net-summary-physical-up = { $active }/{ $total } физ. подключено
tab-net-summary-no-physical = Нет физических адаптеров
tab-net-summary-phys-count = { $count } физ.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } вирт.
tab-net-filter-virtual-count = Виртуальные ({ $count })
tab-net-filter-virtual-hidden = Виртуальные (скрыто { $count })
tab-net-filter-virtual-a11y-empty = Переключить виртуальные и контейнерные интерфейсы (обнаружено 0)
tab-net-filter-virtual-a11y-hide =
    { $count ->
        [one] Скрыть { $count } виртуальный или контейнерный интерфейс (lo, docker, мосты, veth)
        [few] Скрыть { $count } виртуальных или контейнерных интерфейса (lo, docker, мосты, veth)
        [many] Скрыть { $count } виртуальных и контейнерных интерфейсов (lo, docker, мосты, veth)
       *[other] Скрыть { $count } виртуального или контейнерного интерфейса (lo, docker, мосты, veth)
    }
tab-net-filter-virtual-a11y-show =
    { $count ->
        [one] Показать { $count } скрытый виртуальный или контейнерный интерфейс (lo, docker, мосты, veth)
        [few] Показать { $count } скрытых виртуальных или контейнерных интерфейса (lo, docker, мосты, veth)
        [many] Показать { $count } скрытых виртуальных и контейнерных интерфейсов (lo, docker, мосты, veth)
       *[other] Показать { $count } скрытого виртуального или контейнерного интерфейса (lo, docker, мосты, veth)
    }
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN (скрыто { $count })
tab-net-filter-vpn-a11y-empty = Переключить туннельные интерфейсы VPN и Tailscale (обнаружено 0)
tab-net-filter-vpn-a11y-hide =
    { $count ->
        [one] Скрыть { $count } туннельный интерфейс VPN и Tailscale
        [few] Скрыть { $count } туннельных интерфейса VPN и Tailscale
        [many] Скрыть { $count } туннельных интерфейсов VPN и Tailscale
       *[other] Скрыть { $count } туннельного интерфейса VPN и Tailscale
    }
tab-net-filter-vpn-a11y-show =
    { $count ->
        [one] Показать { $count } скрытый туннельный интерфейс VPN и Tailscale
        [few] Показать { $count } скрытых туннельных интерфейса VPN и Tailscale
        [many] Показать { $count } скрытых туннельных интерфейсов VPN и Tailscale
       *[other] Показать { $count } скрытого туннельного интерфейса VPN и Tailscale
    }
tab-net-sparkline-max = макс. { $ceiling }
tab-net-label-session = Сеанс
tab-net-label-since-boot = С загрузки
tab-net-errors-and-drops = Ошибки / потери
tab-net-errors = Ошибки
tab-net-drops = Потери
tab-net-errors-drops-summary = Ош. ↓{ $rx_err } ↑{ $tx_err } · Пот. ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Отключено
tab-net-wifi-hidden = Скрытая сеть

### Power Tab
tab-power-desktop-empty-title = Питание ПК · батарея не обнаружена
tab-power-desktop-empty-online = Сеть подключена — работа от внешнего электропитания. Профиль питания системы и состояние графики показаны ниже.
tab-power-desktop-empty-on-battery = Сообщается об отключении сети, но батарея не обнаружена. Профиль питания системы и состояние графики показаны ниже.
tab-power-desktop-empty-unknown = Состояние сети неизвестно — системная батарея не обнаружена. Профиль питания системы и состояние графики показаны ниже.
tab-power-ac-online = От сети
tab-power-ac-on-battery = От батареи
tab-power-ac-unknown = Сеть: неизвестно
tab-power-battery-numbered = Батарея { $index }
tab-power-battery-named = Батарея · { $name }
tab-power-status-charging = Заряжается
tab-power-status-discharging = Разряжается
tab-power-status-full = Заряжена
tab-power-status-not-charging = Не заряжается
tab-power-status-unknown = Неизвестно
tab-power-alert-critical = Критический заряд батареи (≤ { $percent }%)
tab-power-alert-critical-charging = Критический заряд батареи (≤ { $percent }%) · Заряжается
tab-power-alert-low = Низкий заряд батареи (≤ { $percent }%)
tab-power-alert-low-charging = Низкий заряд батареи (≤ { $percent }%) · Заряжается
tab-power-duration-under-min = <1 мин
tab-power-duration-over-99h = 99 ч+
tab-power-duration-hours-mins = { $hours } ч { $mins } мин
tab-power-duration-mins = { $mins } мин
tab-power-eta-remaining = Осталось { $duration }
tab-power-eta-until-full = { $duration } до полного заряда
tab-power-eta-fully-charged = Полностью заряжена
tab-power-eta-not-charging-ac = Не заряжается (от сети)
tab-power-label-voltage-current = Напряжение / ток
tab-power-label-stored-full = Запас / полная
tab-power-label-design-capacity = Проектная ёмкость
tab-power-label-battery-health = Состояние батареи
tab-power-label-cycle-count = Число циклов
tab-power-label-charge-thresholds = Пороги заряда
tab-power-unavailable = Недоступно
tab-power-cycles-not-reported = Не сообщается
tab-power-cycles-not-reported-zero = Не сообщается (0)
tab-power-cycles-count =
    { $count ->
        [one] { $count } цикл
        [few] { $count } цикла
        [many] { $count } циклов
       *[other] { $count } цикла
    }
tab-power-thresholds-start-stop = Начало { $start }% · Конец { $stop }%
tab-power-thresholds-start-only = Начало { $start }%
tab-power-thresholds-stop-only = Конец { $stop }%
tab-power-thresholds-unsupported = По умолчанию / не поддерживается
tab-power-section-system-power = Питание системы и графика
tab-power-badge-read-only = Только чтение
tab-power-label-power-profile = Профиль питания
tab-power-label-cpu-governor = Регулятор ЦП
tab-power-label-cpu-epp = Энергопредпочтение
tab-power-label-gpu-power = Потребление ГП
tab-power-label-graphics-mode = Графический режим
tab-power-label-discrete-gpu = Дискретный ГП
tab-power-profile-performance = Производительность
tab-power-profile-balanced = Сбалансированный
tab-power-profile-battery = Энергосбережение
tab-power-profile-power-saver = Энергосбережение
tab-power-gfx-integrated = Встроенная
tab-power-gfx-hybrid = Гибридная
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Вычисления
tab-power-dgpu-powered-off = Выключен
tab-power-dgpu-active = Активен
tab-power-dgpu-suspended-d3cold = Приостановлен (D3cold)
tab-power-dgpu-transitioning = Переход
tab-power-dgpu-none-detected = Не обнаружен
tab-power-dgpu-nvidia-fallback = ГП NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = ГП { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Нет аппаратных датчиков
tab-sensors-empty-no-sensors-subtitle = В этой системе не обнаружено читаемых каналов вентиляторов или датчиков Linux hwmon.
tab-sensors-empty-all-hidden-title = Все датчики скрыты
tab-sensors-empty-all-hidden-subtitle =
    { $count ->
        [one] { $count } обнаруженный датчик hwmon скрыт в вашей конфигурации.
        [few] Все { $count } обнаруженных датчика hwmon скрыты в вашей конфигурации.
        [many] Все { $count } обнаруженных датчиков hwmon скрыты в вашей конфигурации.
       *[other] Все { $count } обнаруженного датчика hwmon скрыты в вашей конфигурации.
    }
tab-sensors-hidden-count =
    { $count ->
        [one] { $count } датчик скрыт в настройках
        [few] { $count } датчика скрыто в настройках
        [many] { $count } датчиков скрыто в настройках
       *[other] { $count } датчика скрыто в настройках
    }
tab-sensors-section-fans = Вентиляторы
tab-sensors-fans-count =
    { $count ->
        [one] { $count } вентилятор
        [few] { $count } вентилятора
        [many] { $count } вентиляторов
       *[other] { $count } вентилятора
    }
tab-sensors-fan-numbered = Вентилятор { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = макс. { $rpm }
tab-sensors-fan-target = цель { $rpm } об/мин
tab-sensors-fan-tachometer = Тахометр
tab-sensors-chip-sensor-count =
    { $count ->
        [one] { $count } датчик
        [few] { $count } датчика
        [many] { $count } датчиков
       *[other] { $count } датчика
    }
tab-sensors-badge-crit = Крит.
tab-sensors-badge-warn = Вним.
tab-sensors-badge-fault = Сбой
tab-sensors-pin = Закрепить
tab-sensors-pinned = Закреплено
tab-sensors-pin-a11y = Закрепить { $label } на верхней панели
tab-sensors-unpin-a11y = Открепить { $label } от верхней панели
tab-sensors-tag-fan = Вент.
tab-sensors-tag-cpu = ЦП
tab-sensors-tag-gpu = ГП
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = ОЗУ
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Диск
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = Сеть
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Плата
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Питание
tab-sensors-fault-reported = Сообщается о сбое датчика
tab-sensors-bound-min = мин. { $value }
tab-sensors-bound-max = макс. { $value }
tab-sensors-bound-crit = крит. { $value }
tab-sensors-bound-range = диапазон { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Точки монтирования файловых систем хоста скрыты внутри песочницы Flatpak; показана диагностика накопителей UDisks2.
tab-storage-empty-title = Нет накопителей
tab-storage-empty-subtitle = Блочные устройства и смонтированные файловые системы не обнаружены.
tab-storage-section-smart = Диагностика SMART
tab-storage-smart-empty = Телеметрия SMART через UDisks2 недоступна или ожидает первого сканирования
tab-storage-smart-virtual-note = Диагностика SMART недоступна на виртуальных дисках.
tab-storage-smart-refreshing-msg = Запрос диагностики SMART через UDisks2…
tab-storage-refreshing = Обновление…
tab-storage-refresh-a11y = Немедленно обновить диагностику SMART через UDisks2 (только чтение)
tab-storage-smart-badge-ok = SMART ОК
tab-storage-smart-badge-warn = SMART ВНИМ.
tab-storage-smart-badge-na = SMART Н/Д
tab-storage-smart-warning = Предупреждение: { $details }
tab-storage-smart-no-counters = Подробные счётчики SMART не предоставлены
tab-storage-drive-fallback = Накопитель
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Вирт.
tab-storage-metric-temp = Темп.
tab-storage-metric-wear = Износ
tab-storage-metric-avail-spare = Резерв
tab-storage-metric-data-written = Записано
tab-storage-metric-power-on = Наработка
tab-storage-metric-media-errors = Ошибки носителя
tab-storage-metric-data-read = Прочитано
tab-storage-metric-unsafe-off = Аварийн. откл.
tab-storage-metric-power-cycles = Циклы питания
tab-storage-metric-bad-sectors = Сбойные сектора
tab-storage-smart-cache-ttl = кэш { $ttl } с
tab-storage-smart-cache-secs-ago = кэш { $ttl } с · { $age } с назад
tab-storage-smart-cache-mins-ago = кэш { $ttl } с · { $age } мин назад
tab-storage-smart-cache-hours-ago = кэш { $ttl } с · { $age } ч назад
tab-storage-power-on-hours = { $hours } ч
tab-storage-section-block-io = Блочный ввод-вывод
tab-storage-io-read-rate = Чт: { $rate }
tab-storage-io-write-rate = Зп: { $rate }
tab-storage-io-busy = занято { $percent }
tab-storage-section-mounts = Смонтированные файловые системы
tab-storage-mounts-count =
    { $count ->
        [one] { $count } том
        [few] { $count } тома
        [many] { $count } томов
       *[other] { $count } тома
    }
tab-storage-mounts-empty = Локальные смонтированные файловые системы не найдены.
tab-storage-badge-ro = RO
tab-storage-mount-free = свободно { $size }

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60 с
tabs-history-range-5m = 5 мин
tabs-history-range-60s-desc = Показать историю телеметрии за 60 секунд
tabs-history-range-5m-desc = Показать прореженную историю телеметрии за 5 минут

### CPU Tab
tab-cpu-title = ЦП
tab-cpu-default-model = Процессор
tab-cpu-freq-max = Макс.
tab-cpu-freq-avg = Сред.
tab-cpu-core-count =
    { $count ->
        [one] { $count } ядро
        [few] { $count } ядра
        [many] { $count } ядер
       *[other] { $count } ядра
    }
tab-cpu-cores-online = в сети { $online }/{ $total }
tab-cpu-history-sampling = Сбор истории…
tab-cpu-history-60s = История за 60 с · 0–100%
tab-cpu-history-5m-downsampled = История за 5 мин (прорежено) · 0–100%
tab-cpu-history-5m-warming-up = История за 5 мин (накопление) · 0–100%
tab-cpu-breakdown-user = Польз.
tab-cpu-breakdown-sys = Сист.
tab-cpu-breakdown-iowait = Ожид. В/В
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Украд.
tab-cpu-section-scheduler = Система и планировщик
tab-cpu-label-governor = Регулятор
tab-cpu-label-scaling-driver = Драйвер масштабирования
tab-cpu-label-epp = Предпочтение EPP
tab-cpu-label-load-avg = Средняя нагрузка (1 / 5 / 15 мин)
tab-cpu-label-scheduler-entities = Сущности планировщика
tab-cpu-scheduler-entities-value = готовы { $runnable } / всего { $total }
tab-cpu-label-tasks = Задачи (вып. / блок.)
tab-cpu-tasks-value = выполняется { $running } / заблокировано { $blocked }
tab-cpu-label-context-switches = Переключения контекста
tab-cpu-label-interrupts = Прерывания
tab-cpu-section-per-core = Загрузка по ядрам
tab-cpu-sampling-per-core = Сбор телеметрии по ядрам…
tab-cpu-core-offline = не в сети
tab-cpu-core-temps-title = Температуры ядер / кристаллов
tab-cpu-core-temps-peak = Температуры ядер / кристаллов · пик { $peak }
tab-cpu-core-temps-unavailable = Датчики температуры ядер недоступны (--)
tab-cpu-core-temps-unavailable-pkg = Датчики температуры ядер недоступны · Корпус { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } датчик
        [few] { $cores } · { $count } датчика
        [many] { $cores } · { $count } датчиков
       *[other] { $cores } · { $count } датчика
    }
tab-cpu-per-core-summary-pkg = { $cores } · Корп. { $temp }
tab-cpu-section-top-processes = Самые активные процессы ЦП
tab-cpu-sampling-processes = Сбор данных об активных процессах хоста…
tab-cpu-top-count = Топ-{ $count }
tab-cpu-col-process = Процесс
tab-cpu-col-pid-threads-state = PID · Пот. · Сост.
tab-cpu-col-cpu = ЦП
tab-cpu-process-unknown = <неизвестно>
tab-cpu-process-meta = PID { $pid } · { $threads } пот. · { $state }
tab-cpu-flatpak-process-detail = Список процессов хоста изолирован внутри Flatpak.

### GPU Tab
tab-gpu-empty-title = ГП не обнаружены
tab-gpu-empty-subtitle = В этой системе не обнаружено графических адаптеров NVIDIA NVML или Linux DRM.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Пробужд.
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = активен
tab-gpu-state-sleeping-d3 = в режиме сна D3
tab-gpu-state-waking-d3 = пробуждается из D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), выбран
tab-gpu-selector-select-desc = Выбрать { $name } ({ $state })
tab-gpu-hero-core = Ядро
tab-gpu-hero-busy = Загрузка
tab-gpu-hero-clock = Частота
tab-gpu-hero-state = Состояние
tab-gpu-mem-util-inline = Пам. { $percent }
tab-gpu-badge-throttled = Троттлинг
tab-gpu-subtitle-driver = Драйвер { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Занято
tab-gpu-vram-free = Свободно
tab-gpu-vram-total = Всего
tab-gpu-label-memory-controller = Контроллер памяти
tab-gpu-label-gtt-memory = Память GTT
tab-gpu-section-power-cooling = Питание и охлаждение
tab-gpu-power-pending-after-wake = Потребление ожидается или отфильтровано после пробуждения.
tab-gpu-label-power-draw = Потребление
tab-gpu-label-power-limit = Предел мощности
tab-gpu-label-die-temp = Температура кристалла
tab-gpu-label-hotspot-temp = Температура горячей точки
tab-gpu-label-memory-temp = Температура памяти
tab-gpu-label-fan-speed = Скорость вентилятора
tab-gpu-section-clocks-pcie-media = Частоты, PCIe и медиа
tab-gpu-label-graphics-clock = Частота графики
tab-gpu-label-memory-clock = Частота памяти
tab-gpu-label-sm-clock = Частота SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Кодер (NVENC)
tab-gpu-label-decoder-nvdec = Декодер (NVDEC)
tab-gpu-section-clocks-device = Частоты и устройство
tab-gpu-label-actual-clock = Фактическая частота
tab-gpu-label-current-clock = Текущая частота
tab-gpu-label-min-max-clock = Мин. / макс. частота
tab-gpu-label-min-clock = Мин. частота
tab-gpu-label-max-clock = Макс. частота
tab-gpu-gt0-render = GT0 (рендеринг)
tab-gpu-gt1-media = GT1 (медиа)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Температура
tab-gpu-label-vendor = Производитель
tab-gpu-label-driver = Драйвер
tab-gpu-label-drm-card = Карта DRM
tab-gpu-label-pci-address = Адрес PCI
tab-gpu-label-gpu = ГП
tab-gpu-label-vram-capacity = Объём VRAM
tab-gpu-label-rtd3-guard = Защита сна RTD3
tab-gpu-label-runtime-pm = Runtime PM
tab-gpu-pm-transitioning = Переход
tab-gpu-pm-suspended-d3 = Приостановлен (D3)
tab-gpu-status-waking = Пробуждение…
tab-gpu-status-sleeping-d3 = Сон (D3)
tab-gpu-status-standby = Ожидание
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = ГП переходит между состояниями D0 и D3; запросы NVML не выполняются, пока состояние питания не стабилизируется, — это бережёт батарею и предотвращает задержки пробуждения.
tab-gpu-nvidia-d3-note = Пока ГП приостановлен в D3cold, запросы NVML не выполняются: батарея сберегается, а дискретный ГП не пробуждается.
tab-gpu-drm-waking-note = ГП переключает состояния питания; запросы частоты DRM и sysfs hwmon приостановлены до стабилизации устройства.
tab-gpu-drm-d3-note = В состоянии D3cold частота DRM и sysfs hwmon не считываются, чтобы сберечь батарею и не пробуждать ГП.
tab-gpu-section-fdinfo = Загрузка движков (fdinfo)
tab-gpu-fdinfo-on = fdinfo: вкл.
tab-gpu-fdinfo-off = fdinfo: выкл.
tab-gpu-fdinfo-disable-desc = Отключить добровольное профилирование движков ГП через /proc/<pid>/fdinfo (тот же UID)
tab-gpu-fdinfo-enable-desc = Включить добровольное профилирование движков ГП через /proc/<pid>/fdinfo (тот же UID), пока открыта вкладка ГП
tab-gpu-fdinfo-disabled-note = Добровольная функция отключена. При включении fdinfo сканирует /proc/<pid>/fdinfo процессов того же UID ТОЛЬКО пока открыта вкладка ГП, показывая загрузку каждого движка (рендеринг, видео, вычисления, копирование).
tab-gpu-fdinfo-idle = Простой / нет активных клиентов DRM
tab-gpu-flatpak-fdinfo-detail = Межпроцессный анализ fdinfo ГП изолирован внутри Flatpak.
tab-gpu-throttle-hw-thermal = Аппарат. перегрев
tab-gpu-throttle-power-brake = Тормоз питания
tab-gpu-throttle-hw-slowdown = Аппарат. замедление
tab-gpu-throttle-sw-thermal = Програм. перегрев
tab-gpu-throttle-power-cap = Предел мощности
tab-gpu-throttle-sync-boost = Синхр. ускорение
tab-gpu-throttle-app-clocks = Частоты прилож.
tab-gpu-throttle-display-clock = Частота дисплея
tab-gpu-throttle-flags = Флаги 0x{ $hex }
tab-gpu-nvidia-default-title = ГП NVIDIA
tab-gpu-pill-nvidia-dgpu = NVIDIA dGPU
tab-gpu-drm-title-intel-igpu = Встроенный ГП Intel
tab-gpu-drm-title-intel = Графика Intel
tab-gpu-drm-title-amd-dgpu = AMD Radeon dGPU
tab-gpu-drm-title-amd = Графика AMD
tab-gpu-drm-title-amd-apu = Графика AMD Radeon
tab-gpu-drm-title-nvidia = ГП NVIDIA DRM
tab-gpu-drm-title-generic = Графика DRM
tab-gpu-drm-title-driver = ГП DRM ({ $driver })
tab-gpu-pill-intel-igpu = Intel iGPU
tab-gpu-pill-intel-dgpu = Intel dGPU
tab-gpu-pill-amd-dgpu = AMD dGPU
tab-gpu-pill-amd-igpu = AMD iGPU
tab-gpu-pill-amd = ГП AMD
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = ГП DRM
tab-gpu-engine-render = Рендеринг
tab-gpu-engine-graphics = Графика
tab-gpu-engine-compute = Вычисления
tab-gpu-engine-video = Видео
tab-gpu-engine-video-enhance = Улучшение видео
tab-gpu-engine-copy = Копирование
tab-gpu-engine-dma-copy = Копирование DMA
tab-gpu-engine-encode = Кодирование
tab-gpu-engine-decode = Декодирование
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Видео (VCN)
tab-gpu-engine-video-uvd = Видео (UVD)
tab-gpu-engine-encode-vce = Кодирование (VCE)
tab-gpu-engine-generic = Движок

### Memory Tab
tab-memory-title = Память
tab-memory-status-high = Высокое
tab-memory-status-critical = Критично
tab-memory-status-idle = Простой
tab-memory-legend-used = Занято
tab-memory-legend-cache = Кэш
tab-memory-legend-free = Свободно
tab-memory-label-active = Активная
tab-memory-label-inactive = Неактивная
tab-memory-label-cached = Кэшировано
tab-memory-label-buffers = Буферы
tab-memory-label-available = Доступно
tab-memory-label-usable-total = Доступно / всего
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Общая
tab-memory-label-dirty = Грязные
tab-memory-slab-with-recl = { $total } ({ $recl } освоб.)
tab-memory-slab-recl-only = { $recl } освоб.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } запись)
tab-memory-section-history = История ОЗУ
tab-memory-history-peak = Пик { $percent }
tab-memory-sampling-history = Сбор истории ОЗУ…
tab-memory-section-zram = Сжатие ZRAM
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } устройство
        [few] { $count } устройства
        [many] { $count } устройств
       *[other] { $count } устройства
    }
tab-memory-zram-disksize = Размер диска
tab-memory-zram-priority = Приоритет
tab-memory-zram-uncompressed = Без сжатия
tab-memory-zram-compressed = Сжато
tab-memory-zram-allocator = Аллокатор
tab-memory-zram-ram-saved = Сэкономлено ОЗУ
tab-memory-zram-not-configured = ZRAM: не настроен
tab-memory-section-swap-and-zram = Подкачка и ZRAM
tab-memory-section-disk-swap = Подкачка на диске
tab-memory-swap-total = Всего подкачки
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Диск
tab-memory-swap-not-configured = Не настроена
tab-memory-swap-zram-only = Только ZRAM
tab-memory-swap-empty-none = На этом хосте не настроены ни подкачка на диске, ни устройства ZRAM.
tab-memory-swap-empty-disk = Файл или раздел подкачки на диске не настроен.
tab-memory-swap-priority-value = приор. { $priority }
tab-memory-system-swap = Системная подкачка
tab-memory-swap-kind-file = Файл
tab-memory-swap-kind-partition = Раздел
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Подкачка
tab-memory-section-top-processes = Самые активные процессы памяти
tab-memory-processes-col-rss-ram = RSS / ОЗУ
tab-memory-sampling-processes = Сбор данных о памяти процессов…
tab-memory-process-unknown = [неизвестно]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = Список памяти процессов хоста изолирован внутри Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Панель
settings-tab-colors = Цвета
settings-tab-sensors = Датчики
settings-tab-alerts = Оповещ.
settings-tab-general = Общие
settings-tab-top-bar-desc = Настроить индикаторы верхней панели, раскладки и поведение при нажатии
settings-tab-colors-desc = Настроить цветовые палитры, цвета RGBA модулей и контраст WCAG
settings-tab-sensors-desc = Настроить псевдонимы датчиков hwmon, скрытые датчики, сетевые интерфейсы и опрос ГП
settings-tab-alerts-desc = Настроить пороговые оповещения и уведомления рабочего стола
settings-tab-general-desc = Настроить интервалы опроса, единицы, команду системного монитора и резервную копию конфигурации
settings-tab-selected-desc = Раздел настроек «{ $section }», выбран
settings-seconds-short = { $value } с

### Color & Hex Studio Widget
color-studio-default-theme-name = Своя тема Pulse
color-studio-element-icon = Значок
color-studio-element-primary-text = Основной текст
color-studio-element-secondary-text = Вторичный текст
color-studio-element-graph-stroke = Линия графика / кольца
color-studio-element-graph-fill = Заливка графика + прозрачность
color-studio-element-pill-bg = Фон индикатора
color-studio-element-pill-border = Рамка индикатора
color-studio-element-warn = Порог предупреждения
color-studio-element-critical = Критический порог
color-studio-element-short-icon = Значок
color-studio-element-short-primary-text = Осн. текст
color-studio-element-short-secondary-text = Втор. текст
color-studio-element-short-graph-stroke = Линия графика
color-studio-element-short-graph-fill = Заливка графика
color-studio-element-short-pill-bg = Фон
color-studio-element-short-pill-border = Рамка
color-studio-element-short-warn = Вним.
color-studio-element-short-critical = Критично
color-studio-target-global = Глобально · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = ЦП
color-studio-module-gpu = ГП
color-studio-module-memory = Память
color-studio-module-thermal = Температура
color-studio-module-fan = Вентилятор
color-studio-module-storage = Накопители
color-studio-module-network = Сеть
color-studio-module-battery = Батарея
color-studio-stop-normal = Норма
color-studio-stop-warn = Вним.
color-studio-stop-critical = Критично
color-studio-stop-sub = Точка «{ $stop }» · { $hex }
color-studio-stop-name = Пороговая точка «{ $stop }»
color-studio-stop-desc = Выбрать цвет точки «{ $stop }» для редактирования HSVA и HEX
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Контраст ниже { $ratio }:1 на активной панели COSMIC
color-studio-fix-contrast = Исправить контраст
color-studio-fix-contrast-desc = Подстроить яркость или прозрачность для достижения целевого контраста WCAG
color-studio-fill-opacity-sub = Непрозрачность заливки { $percent }% (наследует оттенок линии)
color-studio-area-fill-opacity = Непрозрачность заливки области
color-studio-graph-fill-opacity-a11y = Непрозрачность заливки графика
color-studio-graph-fill-opacity-desc = Настроить процент непрозрачности заливки мини-графика
color-studio-hex-placeholder = #RRGGBB или #RRGGBBAA
color-studio-hex-hint = Введите #RGB, #RGBA, #RRGGBB или #RRGGBBAA
color-studio-hex-err-empty = Строка цвета HEX пуста
color-studio-hex-err-prefix = Цвет HEX содержит лишние пробелы или повторный префикс «#»
color-studio-hex-err-length = Недопустимая длина цвета HEX: { $actual }; ожидается 3, 4, 6 или 8 шестнадцатеричных цифр
color-studio-hex-err-digit = Недопустимая шестнадцатеричная цифра «{ $ch }» в позиции { $index }
color-studio-hex-apply-desc = Применить введённый цвет HEX
color-studio-hex-copy-desc = Скопировать активный цвет HEX в буфер обмена
color-studio-paste = Вставить
color-studio-hex-paste-desc = Вставить цвет HEX из буфера обмена
color-studio-channel-hue = Оттенок
color-studio-channel-hue-desc = Угол оттенка в градусах
color-studio-channel-saturation = Насыщенность
color-studio-channel-saturation-desc = Насыщенность цвета в процентах
color-studio-channel-value = Яркость
color-studio-channel-value-desc = Яркость цвета в процентах
color-studio-channel-alpha = Альфа
color-studio-channel-alpha-desc = Альфа-непрозрачность цвета от 0 до 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Режим цвета
color-studio-mode-solid = Сплошной
color-studio-mode-solid-desc = Редактировать один сплошной цвет RGBA
color-studio-mode-threshold = Пороговый
color-studio-mode-threshold-desc = Редактировать динамические пороговые точки цвета «Норма / Вним. / Критично»
color-studio-transition = Переход
color-studio-transition-step = Ступенчатый
color-studio-transition-step-desc = Чёткое переключение на порогах предупреждения и критичности
color-studio-transition-smooth = Плавный градиент
color-studio-transition-smooth-desc = Плавная интерполяция между точками «Норма», «Вним.» и «Критично»
color-studio-curated-swatches = Подборка образцов
color-studio-recent-colors = Недавние свои цвета
color-studio-recent-empty = Здесь появятся применённые цвета HEX или образцы (макс. 8)
color-studio-recent-swatch-name = Недавний { $index } ({ $hex })
color-studio-swatch-apply-desc = Применить образец { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Голубой COSMIC
color-studio-swatch-teal = Бирюзовый
color-studio-swatch-sapphire = Сапфировый
color-studio-swatch-indigo = Индиго
color-studio-swatch-amethyst = Аметистовый
color-studio-swatch-rose = Розовый
color-studio-swatch-coral = Коралловый
color-studio-swatch-amber = Янтарный
color-studio-swatch-emerald = Изумрудный
color-studio-swatch-mint = Мятный
color-studio-swatch-sky = Небесный
color-studio-swatch-lavender = Лавандовый
color-studio-swatch-crimson = Малиновый
color-studio-swatch-gold = Золотой
color-studio-swatch-lime = Лаймовый
color-studio-swatch-cobalt = Кобальтовый
color-studio-swatch-slate = Сланцевый
color-studio-swatch-graphite = Графитовый
color-studio-swatch-charcoal = Угольный
color-studio-swatch-ink = Чернильный
color-studio-swatch-frost = Морозный
color-studio-swatch-cloud = Облачный
color-studio-swatch-glass-dark = Тёмное стекло
color-studio-swatch-glass-light = Светлое стекло

### Settings: Colors Sub-Tab
settings-colors-palette-title = Цветовая палитра
settings-colors-live-dark-sync = Синхр. с тёмной темой
settings-colors-live-light-sync = Синхр. со светлой темой
settings-colors-palette-apply-desc = Применить цветовую палитру { $palette }
settings-colors-contrast-title = Читаемость и контроль контраста
settings-colors-contrast-auto-adjust = Автоподстройка читаемости для светлой/тёмной темы
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Мин. контраст { $ratio }:1
settings-colors-min-contrast-preset-desc = Установить минимальный целевой контраст WCAG { $ratio }:1
settings-colors-min-contrast-slider-name = Минимальный коэффициент контраста WCAG
settings-colors-min-contrast-slider-desc = Настроить минимальный целевой коэффициент контраста от 1.0 до 10.0
settings-colors-overrides-active = Активны глобальные или модульные переопределения
settings-colors-overrides-clean = Все модули используют значения палитры
settings-colors-reset-all = Сбросить всё к палитре
settings-colors-reset-all-desc = Удалить все глобальные и модульные переопределения цветов
settings-colors-global-overrides-title = Глобальные переопределения
settings-colors-custom-count = своих: { $count }
settings-colors-module-overrides-title = Переопределения модулей
settings-colors-modules-count =
    { $count ->
        [one] { $count } модуль
        [few] { $count } модуля
        [many] { $count } модулей
       *[other] { $count } модуля
    }
settings-colors-module-overrides-name = Переопределения цветов: { $module }
settings-colors-module-overrides-desc = Развернуть или свернуть переопределения цветов элементов: { $module }
settings-colors-select-target-desc = Выбрать { $target } для редактирования в Студии цвета
settings-colors-graph-fill-opacity = Непрозрачность заливки графика
settings-colors-reset-global = Сбросить глобальные
settings-colors-reset-global-desc = Удалить все глобальные переопределения элементов
settings-colors-reset-module = Сбросить к палитре
settings-colors-reset-module-desc = Удалить переопределения цветов модуля { $module }
settings-colors-apply-all = Применить «{ $element }» ко всем
settings-colors-apply-all-desc = Применить цвет активного элемента глобально ко всем 8 модулям
settings-colors-theme-share-title = Обмен темами (RON / JSON)
settings-colors-theme-name-placeholder = Название темы
settings-colors-bundle-format-desc = Выбрать формат набора темы { $format }
settings-colors-bundle-export = Экспорт
settings-colors-bundle-export-desc = Создать набор темы RON или JSON для обмена
settings-colors-bundle-copy-desc = Скопировать текст набора темы в буфер обмена
settings-colors-bundle-paste-desc = Вставить набор темы из буфера обмена
settings-colors-bundle-import = Импорт
settings-colors-bundle-import-desc = Проверить и применить вставленный набор темы
settings-colors-bundle-payload-placeholder = Вставьте набор темы RON или JSON…
settings-colors-bundle-hint = Экспорт создаёт переносимые наборы RON или компактные наборы JSON

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = сбой
settings-top-bar-val-rpm = { $value } об/мин
settings-top-bar-val-volts = { $value } В
settings-top-bar-val-amps = { $value } А
settings-top-bar-val-watts = { $value } Вт
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = вкл. { $enabled }/{ $total }
settings-top-bar-preview-title = Живой предпросмотр панели
settings-top-bar-preview-hint = Неактивный живой предпросмотр в текущей теме панели COSMIC (прокручивается, если широкий)
settings-top-bar-budget-title = Место на панели
settings-top-bar-budget-fits = { $used } / { $budget } px · Помещается
settings-top-bar-budget-shed = { $requested } / { $budget } px · скрыто из-за нехватки места: { $count }
settings-top-bar-budget-icon-fallback = Резервный значок
settings-top-bar-budget-fallback-notice = Доступное место на панели ({ $budget } px) уже первого индикатора — Pulse показывает компактную кнопку-значок.
settings-top-bar-budget-compact-tip = Место на панели заполнено — переместите важные модули вверх, выберите компактный шрифт или уберите лишние показатели.
settings-top-bar-presets-title = Готовые раскладки в один клик
settings-top-bar-preset-apply-desc = Применить раскладку панели «{ $preset }»
settings-top-bar-modules-title = Порядок модулей панели
settings-top-bar-priority-hint = Порядок задаёт приоритет: при сужении панели место сохраняют верхние элементы.
settings-top-bar-hidden-no-space = Скрыто — нет места
settings-top-bar-items-count =
    { $count ->
        [one] { $count } элемент
        [few] { $count } элемента
        [many] { $count } элементов
       *[other] { $count } элемента
    }
settings-top-bar-close-module-picker = − Закрыть выбор модулей
settings-top-bar-add-module = + Добавить модуль
settings-top-bar-add-module-desc = Показать или скрыть встроенный выбор модуля телеметрии для панели
settings-top-bar-close-sensor-picker = − Закрыть выбор датчиков
settings-top-bar-add-sensor = + Свой датчик hwmon
settings-top-bar-add-sensor-desc = Показать или скрыть выбор датчиков hwmon, чтобы закрепить свой индикатор
settings-top-bar-add-separator = Добавить разделитель:
settings-top-bar-sep-pipe = | Черта
settings-top-bar-sep-dot = · Точка
settings-top-bar-sep-gap = Отступ
settings-top-bar-sep-pipe-append-desc = Добавить вертикальную черту-разделитель
settings-top-bar-sep-dot-append-desc = Добавить точку-разделитель по центру
settings-top-bar-sep-gap-append-desc = Добавить отступ-разделитель
settings-top-bar-modules-empty = Модули и разделители не настроены. Выберите раскладку или нажмите «+ Добавить модуль» выше.
settings-top-bar-pick-module-hint = Нажмите на модуль или разделитель, чтобы добавить его:
settings-top-bar-pick-cpu = + ЦП
settings-top-bar-pick-cpu-desc = Добавить индикатор телеметрии ЦП
settings-top-bar-pick-gpu = + ГП
settings-top-bar-pick-gpu-desc = Добавить индикатор телеметрии ГП
settings-top-bar-pick-memory = + Память
settings-top-bar-pick-memory-desc = Добавить индикатор телеметрии памяти
settings-top-bar-pick-fan = + Вентилятор
settings-top-bar-pick-fan-desc = Добавить индикатор вентилятора / датчика
settings-top-bar-pick-storage = + Накопители
settings-top-bar-pick-storage-desc = Добавить индикатор ввода-вывода накопителей
settings-top-bar-pick-network = + Сеть
settings-top-bar-pick-network-desc = Добавить индикатор пропускной способности сети
settings-top-bar-pick-battery = + Батарея
settings-top-bar-pick-battery-desc = Добавить индикатор батареи / питания
settings-top-bar-pick-pipe = + | Черта
settings-top-bar-pick-pipe-desc = Добавить вертикальную черту-разделитель
settings-top-bar-pick-dot = + · Точка
settings-top-bar-pick-dot-desc = Добавить точку-разделитель по центру
settings-top-bar-pick-gap = + Отступ
settings-top-bar-pick-gap-desc = Добавить прозрачный отступ
settings-top-bar-sensor-picker-title = Доступные датчики hwmon
settings-top-bar-sensor-picker-sampling = Опрос микросхем hwmon… датчики медленных шин (NVMe, SPD5118 DDR5, вентиляторы) появятся чуть позже.
settings-common-not-detected = Не обнаружено
settings-top-bar-sensor-picker-empty = В этой системе датчики hwmon не обнаружены.
settings-top-bar-sensor-picker-hint = Выберите любой обнаруженный канал hwmon, чтобы добавить его как свой индикатор:
settings-top-bar-sensor-pinned = Закреплено
settings-top-bar-sensor-add = + Добавить
settings-top-bar-sensor-pin-desc = Закрепить { $sensor } на верхней панели
settings-top-bar-move-up-desc = Переместить элемент влево / вверх на панели
settings-top-bar-move-down-desc = Переместить элемент вправо / вниз на панели
settings-top-bar-item-done = Готово
settings-top-bar-item-edit = Изменить
settings-top-bar-item-edit-desc = Развернуть или свернуть подробные параметры
settings-top-bar-item-remove-desc = Удалить этот элемент с верхней панели
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Корп.°
settings-top-bar-sub-max-temp = Макс.°
settings-top-bar-sub-ghz = ГГц
settings-top-bar-sub-load = Нагр.
settings-top-bar-sub-icon-only = Только значок
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = Вт
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:скрыть
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Графика
settings-top-bar-sub-avail = Доступно
settings-top-bar-sub-fastest-fan-pwm = Самый быстрый вентилятор · PWM %
settings-top-bar-sub-fastest-fan-rpm = Самый быстрый вентилятор, об/мин
settings-top-bar-sub-all-fans = Все вентиляторы
settings-top-bar-sub-two-line = 2 строки
settings-top-bar-sub-hide-below = { $parts } · Скрыть <{ $kbs } К
settings-top-bar-sub-hide-below-only = Скрыть <{ $kbs } К
settings-top-bar-sub-auto-hide-ac = Автоскрытие от сети
settings-top-bar-sep-pipe-sub = Вертикальная черта (|)
settings-top-bar-sep-dot-sub = Точка по центру (·)
settings-top-bar-sep-gap-sub = Прозрачный отступ
settings-top-bar-title-sensor-named = Датчик · { $label }
settings-top-bar-title-fan-max = Вентилятор · макс. об/мин
settings-top-bar-title-fan-all = Вентилятор · все вентиляторы
settings-top-bar-title-sep-pipe = Разделитель · черта
settings-top-bar-title-sep-dot = Разделитель · точка
settings-top-bar-title-sep-gap = Разделитель · отступ
settings-top-bar-visual-area = Область
settings-top-bar-visual-line = Линия
settings-top-bar-visual-ring = Кольцо
settings-top-bar-visual-bar = Полоса
settings-top-bar-visual-cores = Ядра
settings-top-bar-visual-style = Встроенная визуализация:
settings-top-bar-visual-set-desc = Установить визуализацию «{ $style }»
settings-top-bar-decimals = Знаки после запятой:
settings-top-bar-decimals-desc =
    { $count ->
        [one] Показывать { $count } знак после запятой
        [few] Показывать { $count } знака после запятой
        [many] Показывать { $count } знаков после запятой
       *[other] Показывать { $count } знака после запятой
    }
settings-top-bar-field-label = Подпись
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Очистить
settings-top-bar-clear-field-desc = Очистить: { $label }
settings-top-bar-toggle-icon = Значок
settings-top-bar-toggle-usage = Загрузка %
settings-top-bar-toggle-percent = Проценты %
settings-top-bar-toggle-power = Мощность Вт
settings-top-bar-toggle-two-line = 2 строки
settings-top-bar-toggle-two-line-stack = В 2 строки
settings-top-bar-quick-combos = Быстрые наборы:
settings-top-bar-cpu-usage-only = Только загрузка
settings-top-bar-cpu-usage-only-desc = Показывать загрузку ЦП в % без температуры и графика
settings-top-bar-cpu-usage-temp = Загрузка + °C
settings-top-bar-cpu-usage-temp-desc = Показывать загрузку ЦП в % и температуру корпуса
settings-top-bar-cpu-ghz-spark = ГГц + график
settings-top-bar-cpu-ghz-spark-desc = Показывать загрузку ЦП в %, частоту в ГГц и мини-график области
settings-top-bar-cpu-icon-desc = Переключить значок ЦП
settings-top-bar-cpu-usage-desc = Переключить загрузку ЦП в %
settings-top-bar-cpu-clock = Частота ГГц
settings-top-bar-cpu-clock-desc = Переключить частоту ЦП
settings-top-bar-cpu-load = Ср. нагрузка
settings-top-bar-cpu-load-desc = Переключить нагрузку ядра за 1 мин
settings-top-bar-cpu-stack-desc = Выводить дополнительные показатели ЦП в 2 строки
settings-top-bar-cpu-temp-source = Источник температуры:
settings-top-bar-cpu-temp-off = Темп.: выкл.
settings-top-bar-cpu-temp-off-desc = Скрыть температуру ЦП
settings-top-bar-cpu-temp-pkg = Корпус
settings-top-bar-cpu-temp-pkg-desc = Показывать температуру корпуса ЦП (FD горячего уровня)
settings-top-bar-cpu-temp-max = Макс. ядро
settings-top-bar-cpu-temp-max-desc = Показывать температуру самого горячего ядра
settings-top-bar-cpu-label-placeholder = Необязательный префикс (напр. ЦП)
settings-top-bar-gpu-icon-desc = Переключить значок ГП
settings-top-bar-gpu-usage-desc = Переключить загрузку ГП в %
settings-top-bar-gpu-temp = Темп.
settings-top-bar-gpu-temp-desc = Переключить температуру ГП
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Переключить использование VRAM
settings-top-bar-gpu-power-desc = Переключить мощность ГП
settings-top-bar-gpu-clock = Частота
settings-top-bar-gpu-clock-desc = Переключить частоту графики ГП
settings-top-bar-gpu-stack-desc = Выводить дополнительные показатели ГП в 2 строки
settings-top-bar-gpu-selector = Выбор ГП:
settings-top-bar-gpu-auto = Авто
settings-top-bar-gpu-auto-desc = Предпочитать активный dGPU, иначе iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Закрепить дискретный ГП
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Закрепить встроенный ГП
settings-top-bar-gpu-both = Оба
settings-top-bar-gpu-both-desc = Показывать и dGPU, и iGPU
settings-top-bar-gpu-d3-label = Поведение во сне D3cold:
settings-top-bar-gpu-d3-zzz = Тусклый Zzz
settings-top-bar-gpu-d3-zzz-desc = Показывать тусклый Zzz, пока dGPU спит в D3cold
settings-top-bar-gpu-d3-hide = Скрыть
settings-top-bar-gpu-d3-hide-desc = Скрывать индикатор ГП, пока dGPU спит в D3cold
settings-top-bar-gpu-d3-igpu = Показать iGPU
settings-top-bar-gpu-d3-igpu-desc = Переключаться на телеметрию iGPU, пока dGPU спит в D3cold
settings-top-bar-gpu-label-placeholder = Необязательный префикс (напр. ГП)
settings-top-bar-mem-format = Формат отображения ОЗУ:
settings-top-bar-mem-percent-desc = Показывать процент занятой ОЗУ
settings-top-bar-mem-used = Занято
settings-top-bar-mem-used-desc = Показывать объём занятой ОЗУ
settings-top-bar-mem-used-total = Занято/всего
settings-top-bar-mem-used-total-desc = Показывать занятую/общую ОЗУ
settings-top-bar-mem-available = Доступно
settings-top-bar-mem-available-desc = Показывать доступную ОЗУ
settings-top-bar-mem-text-off = Без текста
settings-top-bar-mem-text-off-desc = Показывать только значок/графику без текста ОЗУ
settings-top-bar-mem-icon-desc = Переключить значок памяти
settings-top-bar-mem-swap = Подкачка
settings-top-bar-mem-swap-desc = Показывать использование подкачки
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Показывать коэффициент сжатия ZRAM
settings-top-bar-mem-stack-desc = Выводить дополнительные показатели памяти в 2 строки
settings-top-bar-mem-label-placeholder = Необязательный префикс (напр. ОЗУ)
settings-top-bar-fan-target = Целевой датчик:
settings-top-bar-fan-fastest = Самый быстрый
settings-top-bar-fan-fastest-desc = Показывать об/мин самого быстрого обнаруженного вентилятора
settings-top-bar-fan-all = Все вентиляторы
settings-top-bar-fan-all-desc = Показывать все обнаруженные тахометры вентиляторов
settings-top-bar-fan-pick-sensor = Выбрать датчик
settings-top-bar-fan-pick-sensor-desc = Открыть выбор датчиков hwmon, чтобы добавить индикатор конкретного датчика
settings-top-bar-fan-bound-key = Привязанный ключ: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Переключить значок вентилятора/датчика
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Показывать скважность PWM в процентах
settings-top-bar-fan-hide-zero = Скрыть 0 об/мин
settings-top-bar-fan-hide-zero-desc = Скрывать индикатор, когда вентилятор стоит (0 об/мин)
settings-top-bar-fan-stack-desc = Выводить дополнительное значение во 2-й строке
settings-top-bar-fan-label-placeholder = Своя подпись индикатора (напр. DIMM)
settings-top-bar-storage-icon-desc = Переключить значок накопителя
settings-top-bar-storage-read = Чтение
settings-top-bar-storage-read-desc = Показывать скорость чтения диска
settings-top-bar-storage-write = Запись
settings-top-bar-storage-write-desc = Показывать скорость записи диска
settings-top-bar-storage-mount-pct = Точка монт. %
settings-top-bar-storage-mount-pct-desc = Показывать заполненность файловой системы в %
settings-top-bar-storage-stack = Чт/Зп в 2 строки
settings-top-bar-storage-stack-desc = Выводить скорости чтения и записи друг под другом
settings-top-bar-storage-mount = Точка монтирования
settings-top-bar-storage-mount-placeholder = Путь монтирования (напр. / или /home)
settings-top-bar-storage-device = Устройство
settings-top-bar-storage-device-placeholder = Фильтр дисков (пусто = все физические)
settings-top-bar-storage-all-disks = Все диски
settings-top-bar-storage-all-disks-desc = Суммировать все физические диски
settings-top-bar-storage-filter-disk-desc = Ограничить индикатор накопителя диском { $disk }
settings-top-bar-storage-label-placeholder = Необязательный префикс (напр. SSD)
settings-top-bar-net-layout = Раскладка направлений:
settings-top-bar-net-two-line = ↓/↑ в 2 строки
settings-top-bar-net-two-line-desc = Показывать скорости загрузки и отдачи в 2 строки
settings-top-bar-net-down-only = Только загрузка
settings-top-bar-net-down-only-desc = Показывать только скорость загрузки (RX)
settings-top-bar-net-up-only = Только отдача
settings-top-bar-net-up-only-desc = Показывать только скорость отдачи (TX)
settings-top-bar-net-icon-desc = Переключить значок сети
settings-top-bar-net-down = Загрузка ↓
settings-top-bar-net-down-desc = Показывать скорость загрузки
settings-top-bar-net-up = Отдача ↑
settings-top-bar-net-up-desc = Показывать скорость отдачи
settings-top-bar-net-stack-desc = Выводить скорости ↓ и ↑ друг под другом
settings-top-bar-net-wifi = Сигнал Wi-Fi %
settings-top-bar-net-wifi-desc = Показывать уровень сигнала Wi-Fi в процентах (включает опрос Wi-Fi через D-Bus)
settings-top-bar-net-auto-hide = Скрывать при простое
settings-top-bar-net-auto-hide-threshold = < { $kbs } КБ/с
settings-top-bar-net-interface = Интерфейс
settings-top-bar-net-interface-placeholder = Фильтр интерфейсов (пусто = сумма физических)
settings-top-bar-net-all-phys = Все физ.
settings-top-bar-net-all-phys-desc = Суммировать все физические сетевые интерфейсы
settings-top-bar-net-pin-nic-desc = Закрепить интерфейс { $nic }
settings-top-bar-net-label-placeholder = Необязательный префикс (напр. СЕТЬ)
settings-top-bar-battery-icon-desc = Переключить значок батареи
settings-top-bar-battery-percent-desc = Показывать процент заряда
settings-top-bar-battery-power-desc = Показывать мощность заряда/разряда в ваттах
settings-top-bar-battery-eta = Время
settings-top-bar-battery-eta-desc = Показывать время до полного заряда/разряда
settings-top-bar-battery-hide-full = Скрыть при полном заряде
settings-top-bar-battery-hide-full-desc = Скрывать индикатор батареи при полном заряде и питании от сети
settings-top-bar-battery-stack-desc = Выводить дополнительный показатель батареи во 2-й строке
settings-top-bar-battery-label-placeholder = Необязательный префикс (напр. БАТ)
settings-top-bar-sep-style = Стиль разделителя:
settings-top-bar-sep-pipe-desc = Отображать тонкую вертикальную линию
settings-top-bar-sep-dot-desc = Отображать тонкую точку по центру
settings-top-bar-sep-gap-desc = Отображать прозрачный отступ
settings-top-bar-global-title = Общие параметры панели
settings-top-bar-container-style = Стиль контейнера:
settings-top-bar-container-unified = Единый
settings-top-bar-container-unified-desc = Одна общая капсула под всеми элементами панели
settings-top-bar-container-individual = Раздельный
settings-top-bar-container-individual-desc = Отдельная капсула вокруг каждого индикатора панели
settings-top-bar-container-borderless = Без рамки
settings-top-bar-container-borderless-desc = Прозрачные показатели прямо на панели COSMIC
settings-top-bar-corner-radius = Радиус углов
settings-top-bar-pill-padding = Внутренний отступ индикатора
settings-top-bar-font-scale = Масштаб шрифта:
settings-top-bar-font-compact = Мелкий (0.88×)
settings-top-bar-font-compact-desc = Компактный шрифт панели
settings-top-bar-font-default = Обычный (1.0×)
settings-top-bar-font-default-desc = Стандартный шрифт панели COSMIC
settings-top-bar-font-large = Крупный (1.15×)
settings-top-bar-font-large-desc = Увеличенный шрифт для лучшей читаемости
settings-top-bar-click-behavior = Действие при нажатии на панель:
settings-top-bar-click-overview = Открыть обзор
settings-top-bar-click-overview-desc = Нажатие на любой индикатор открывает панель «Обзор»
settings-top-bar-click-jump = Перейти на вкладку
settings-top-bar-click-jump-desc = Нажатие на индикатор открывает вкладку телеметрии этого модуля
settings-top-bar-click-jump-hint = Нажатие на индикатор сразу открывает соответствующую вкладку (ЦП, ГП, память и т. д.)
settings-top-bar-click-overview-hint = Нажатие на любой индикатор панели открывает общую панель «Обзор»

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Фильтр датчиков или интерфейсов…
settings-sensors-clear = Очистить
settings-sensors-clear-search-desc = Очистить фильтр поиска датчиков
settings-sensors-search-summary =
    Показано { $matching } из { $total } { $total ->
        [one] датчика hwmon
        [few] датчиков hwmon
        [many] датчиков hwmon
       *[other] датчика hwmon
    } · { $nics } { $nics ->
        [one] сетевой интерфейс
        [few] сетевых интерфейса
        [many] сетевых интерфейсов
       *[other] сетевого интерфейса
    }
settings-sensors-probes-title = Телеметрия оборудования и ГП
settings-sensors-rtd3-title = Защита сна NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Проверяет PCI runtime_status перед вызовами NVML и снижает частоту проверок простаивающего ГП до 15 с после 3 замеров с 0%.
settings-sensors-fdinfo-title = Загрузка движков GPU DRM (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Добровольное профилирование движков через /proc/<pid>/fdinfo (тот же UID), пока открыта вкладка ГП.
settings-sensors-fdinfo-desc-native = Добровольная разбивка движков Intel/DRM через /proc/<pid>/fdinfo (тот же UID); работает только при открытой вкладке ГП, песочницы Flatpak изолируют PID хоста.
settings-sensors-flatpak-fdinfo-warning = Обнаружена песочница Flatpak: пространства имён PID хоста изолированы, поэтому fdinfo видит только процессы внутри этой песочницы.
settings-sensors-nics-title = Сетевые интерфейсы
settings-sensors-nics-empty = Сетевые интерфейсы не обнаружены.
settings-sensors-nics-detected = обнаружено: { $count }
settings-sensors-show-virtual-nics = Показывать виртуальные и контейнерные интерфейсы (lo, docker, veth)
settings-sensors-show-vpn-nics = Показывать туннели VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Ожидание первого снимка телеметрии для списка интерфейсов…
settings-sensors-nics-no-match = Нет сетевых интерфейсов, соответствующих фильтру.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Виртуальный
settings-sensors-nic-cat-physical = Физический
settings-sensors-nic-cat-saved = Сохранённый
settings-sensors-link-up = Подключено
settings-sensors-link-down = Отключено
settings-sensors-link-dormant = Неактивно
settings-sensors-link-offline = Не в сети
settings-sensors-hidden = Скрыт
settings-sensors-visible = Виден
settings-sensors-nic-show-desc = Показывать { $nic } в диагностике сети
settings-sensors-nic-hide-desc = Скрыть { $nic } из диагностики сети
settings-sensors-hwmon-title = Аппаратные датчики (hwmon)
settings-sensors-hwmon-sampling = Опрос дерева датчиков hwmon… Датчики скоро появятся здесь.
settings-sensors-hwmon-empty = На этом хосте не обнаружено каналов датчиков hwmon.
settings-sensors-hwmon-no-match = Нет датчиков hwmon, соответствующих фильтру поиска.
settings-sensors-channel-count = { $count } кан.
settings-sensors-fault = Сбой
settings-sensors-badge-aliased = Псевдоним
settings-sensors-val-rpm = { $value } об/мин
settings-sensors-val-volts = { $value } В
settings-sensors-val-amps = { $value } А
settings-sensors-val-watts = { $value } Вт
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Свой псевдоним…
settings-sensors-alias-save-desc = Сохранить свой псевдоним датчика
settings-sensors-alias-clear-desc = Вернуть аппаратное название датчика
settings-sensors-action-alias = Псевдоним
settings-sensors-action-alias-desc = Переименовать { $sensor }
settings-sensors-action-reset-alias = Сбросить псевдоним
settings-sensors-action-reset-alias-desc = Удалить свой псевдоним для { $sensor }
settings-sensors-action-show = Показать
settings-sensors-action-hide = Скрыть
settings-sensors-action-show-desc = Снова показывать { $sensor } на вкладке датчиков
settings-sensors-action-hide-desc = Скрыть { $sensor } с вкладки датчиков
settings-sensors-action-pinned = Закреплено
settings-sensors-action-pin = Закрепить на панели
settings-sensors-action-unpin-desc = Открепить { $sensor } от верхней панели COSMIC
settings-sensors-action-pin-desc = Закрепить { $sensor } на верхней панели COSMIC
settings-sensors-offline-title = Сохранённые отключённые датчики
settings-sensors-action-unhide = Показать
settings-sensors-action-unhide-key-desc = Снова показывать { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Оповещения рабочего стола
settings-alerts-status-off = Выкл.
settings-alerts-enable-title = Включить оповещения рабочего стола
settings-alerts-enable-desc = Доставляются через портал XDG без дополнительных разрешений (org.freedesktop.portal.Notification) с плавным переходом на org.freedesktop.Notifications.
settings-alerts-test-prompt = Проверить доставку через портал / уведомления COSMIC:
settings-alerts-send-test = Отправить тест
settings-alerts-send-test-desc = Отправить тестовое уведомление рабочего стола сейчас
settings-alerts-cooldown = Интервал между уведомлениями
settings-alerts-builtin-title = Пороговые правила показателей
settings-alerts-rule-cpu-usage = Загрузка ЦП
settings-alerts-rule-cpu-temp = Температура корпуса ЦП
settings-alerts-rule-gpu-usage = Загрузка ГП
settings-alerts-rule-gpu-temp = Температура ГП
settings-alerts-rule-memory-usage = Использование памяти
settings-alerts-rule-swap-usage = Использование подкачки
settings-alerts-rule-disk-usage = Заполненность дисков
settings-alerts-rule-battery-low = Низкий заряд (разряд)
settings-alerts-custom-title = Свои пороги датчиков (NVMe / DIMM / hwmon)
settings-alerts-rule-count =
    { $count ->
        [one] { $count } правило
        [few] { $count } правила
        [many] { $count } правил
       *[other] { $count } правила
    }
settings-alerts-waiting-snapshot = Ожидание снимка hwmon для обнаружения датчиков NVMe, DIMM и вентиляторов…
settings-alerts-no-hwmon-detected = В этой системе датчики hwmon не обнаружены.
settings-alerts-all-configured = Для всех обнаруженных видимых датчиков hwmon уже есть свои правила оповещений.
settings-alerts-no-custom-rules = Свои правила для датчиков hwmon пока не настроены.
settings-alerts-quick-select-label = Быстрый выбор датчиков температуры NVMe и DIMM:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Выбрать { $sensor } для своего правила оповещения
settings-alerts-add-sensor-rule = Добавить правило
settings-alerts-add-sensor-rule-desc = Добавить пороговое правило оповещения для { $sensor }
settings-alerts-remove = Удалить
settings-alerts-remove-desc = Удалить правило оповещения для { $rule }
settings-alerts-bound-warn = Вним.
settings-alerts-bound-crit = Крит.
settings-alerts-decrease-desc = Уменьшить порог «{ $bound }»
settings-alerts-increase-desc = Увеличить порог «{ $bound }»
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } об/мин
settings-alerts-val-watts = { $value } Вт

### Settings: General Sub-Tab
settings-general-polling-title = Интервалы опроса и кэша
settings-general-closed-poll = Опрос при закрытом окне (панель)
settings-general-open-poll = Опрос при открытом окне (обзор)
settings-general-smart-ttl = Время жизни кэша SMART
settings-general-polling-hint = Более длинные интервалы при закрытом окне уменьшают число пробуждений; запросы SMART через UDisks2 выполняются только при открытом «Обзоре» или вкладке «Диски».
settings-general-units-title = Единицы измерения
settings-general-units-temp = Температура
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Использовать градусы Цельсия
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Использовать градусы Фаренгейта
settings-general-units-size = Накопители и память
settings-general-unit-iec = IEC ГиБ
settings-general-unit-iec-desc = Использовать двоичные префиксы IEC (КиБ, МиБ, ГиБ)
settings-general-unit-si = SI ГБ
settings-general-unit-si-desc = Использовать десятичные префиксы SI (кБ, МБ, ГБ)
settings-general-units-net = Пропускная способность сети
settings-general-unit-bytes-per-sec = Б/с (МБ/с)
settings-general-unit-bytes-per-sec-desc = Показывать скорость сети в байтах в секунду
settings-general-unit-bits-per-sec = бит/с (Мбит/с)
settings-general-unit-bits-per-sec-desc = Показывать скорость сети в битах в секунду
settings-general-unit-compact = Компактно
settings-general-unit-compact-desc = Показывать сверхкомпактный суффикс скорости сети
settings-general-sysmon-title = Внешний системный монитор
settings-general-sysmon-apply-desc = Сохранить свою команду системного монитора
settings-general-sysmon-default-desc = Очистить черновик и вернуть команду cosmic-monitor
settings-general-sysmon-active = Активная команда: { $command }
settings-general-sysmon-draft = Активная: { $command } (несохранённый черновик — нажмите «Применить»)
settings-general-sysmon-hint-flatpak = Запускается через flatpak-spawn --host при нажатии в нижней панели. Оставьте поле пустым и нажмите «Применить», чтобы вернуть cosmic-monitor.
settings-general-sysmon-hint-native = Запускается при нажатии в нижней панели (аргументы разделяются пробелами, без оболочки). Оставьте поле пустым и нажмите «Применить», чтобы вернуть cosmic-monitor.
settings-general-backup-title = Резервная копия и сброс конфигурации
settings-general-schema-badge = v1 RON
settings-general-export-config = Экспорт конфигурации (RON)
settings-general-export-config-desc = Сериализовать полную PulseConfig в читаемый текст RON
settings-general-copy-config-desc = Скопировать экспортированную конфигурацию RON в буфер обмена
settings-general-reset-confirm-prompt = Сбросить все настройки, палитры и оповещения Pulse?
settings-general-reset-confirm = Подтвердить сброс
settings-general-reset-confirm-desc = Подтвердить сброс всех настроек Pulse к заводским значениям
settings-general-reset-cancel-desc = Отменить сброс к значениям по умолчанию
settings-general-reset-hint = Восстановить заводские значения (сначала запрашивается подтверждение).
settings-general-reset-defaults = Сбросить по умолчанию
settings-general-reset-defaults-desc = Запросить подтверждение сброса всех настроек Pulse к значениям по умолчанию

# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Nieznane
common-none = Brak
common-enabled = Włączone
common-disabled = Wyłączone
common-active = Aktywne
common-paused = Wstrzymano
common-pause = Wstrzymaj
common-reset = Resetuj
common-apply = Zastosuj
common-cancel = Anuluj
common-save = Zapisz
common-refresh = Odśwież
common-copy = Kopiuj
common-default = Domyślne
common-custom = Własne

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA (duży tekst)
contrast-low = Niski

### Color Palettes
palette-system-native = Systemowa (akcent na żywo)
palette-teal-amber = Morski i bursztyn
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Mapa cieplna
palette-monochrome = Monochromatyczna
palette-cyberpunk-neon = Cyberpunkowy neon

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Pamięć
item-category-fan-sensor = Wentylator / czujnik
item-category-storage = Pamięć masowa
item-category-network = Sieć
item-category-battery = Bateria
item-category-separator = Separator

### Top-Bar Layout Presets
preset-minimalist = Minimalistyczny
preset-performance-pro = Wydajność Pro
preset-thermal-watcher = Kontrola temp.
preset-power-bar = Pasek zasilania
preset-micro-rings-only = Tylko mikropierścienie

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Izolacja w Flatpak — pełny wgląd w procesy i punkty montowania hosta zapewnia Monitor systemu lub natywny pakiet `.deb`
sandbox-open-system-monitor = Otwórz Monitor systemu
sandbox-open-system-monitor-desc = Uruchom Monitor systemu COSMIC na hoście, aby w pełni przeglądać procesy i punkty montowania

### Popover Shell, Header & Footer
popup-sampling-telemetry = Zbieranie danych telemetrycznych…

header-tab-overview = Przegląd
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Czujniki
header-tab-storage = Dyski
header-tab-memory = Pamięć
header-tab-net = Sieć
header-tab-power = Zasil.
header-tab-desc-selected = Karta { $label }, wybrana
header-tab-desc-switch = Przełącz na kartę { $label }

header-power-profile-performance = Wydajność
header-power-profile-balanced = Zrównoważony
header-power-profile-battery = Oszczędny
header-power-profile-power-saver = Oszczędny

header-pause-name = Wstrzymaj telemetrię na żywo
header-pause-desc = Zamroź aktualizacje telemetrii i wykresów w wyskakującym oknie
header-pause-tooltip = Wstrzymaj aktualizację danych
header-pause-resume-name = Wznów telemetrię na żywo
header-pause-resume-desc = Aktualizacje telemetrii są zamrożone; aktywuj, aby wznowić odpytywanie
header-pause-resume-tooltip = Wstrzymano — kliknij, aby wznowić

header-settings-name = Ustawienia
header-settings-desc = Otwórz ustawienia Pulse
header-settings-desc-active = Ustawienia Pulse, wybrane
header-settings-tooltip = Ustawienia Pulse
header-settings-tooltip-active = Ustawienia (aktywne)

header-close-name = Zamknij Pulse
header-close-desc = Zamknij wyskakujące okno Pulse
header-close-tooltip = Zamknij wyskakujące okno

footer-customize-top-bar = Dostosuj pasek
footer-customize-top-bar-desc = Otwórz ustawienia Pulse, aby dostosować wskaźniki górnego paska i gotowe układy
footer-system-monitor = Monitor systemu
footer-system-monitor-desc = Uruchom Monitor systemu COSMIC
footer-system-monitor-custom-desc = Uruchom { $cmd }
footer-back-overview-desc = Wróć do panelu Przegląd
footer-net-offline = Offline
footer-net-strip-desc = Otwórz kartę szczegółów sieci

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (wszystkie wskaźniki ukryte)
panel-fallback-name = Pulse — monitor sprzętu
panel-pill-desc-selected = Wybrano; naciśnij, aby zamknąć okno Pulse
panel-pill-desc-open-close = Okno Pulse otwarte; naciśnij, aby zamknąć
panel-pill-desc-switch-tab = Przełącz kartę okna Pulse
panel-pill-desc-open = Otwórz okno Pulse
panel-a11y-telemetry = Telemetria: { $prefix }
panel-a11y-disabled = { $prefix }: wył.
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Pamięć
panel-pill-sensor = Czujnik
panel-pill-fan = Wentylator
panel-pill-storage = Dysk
panel-pill-network = Sieć
panel-pill-battery = Bateria
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Wklejono pakiet motywu — kliknij Importuj, aby zastosować
applet-clipboard-empty = Schowek jest pusty lub niedostępny
applet-copied-hex = Skopiowano { $hex } do schowka
applet-custom-theme-name = Własny motyw Pulse
applet-exported-theme-bundle = Wyeksportowano pakiet motywu
applet-copied-theme-bundle = Skopiowano pakiet motywu do schowka
applet-imported-theme-bundle = Zaimportowano i zastosowano pakiet motywu
applet-theme-bundle-err-too-large = Rozmiar pakietu motywu ({ $bytes } B) przekracza maksimum ({ $max } B)
applet-theme-bundle-err-schema = Nieobsługiwana wersja schematu pakietu motywu: { $version } (obsługiwana: { $supported })
applet-theme-bundle-err-invalid-name = Nieprawidłowa nazwa pakietu motywu: { $reason }
applet-theme-bundle-err-invalid-author = Nieprawidłowy autor pakietu motywu: { $reason }
applet-theme-bundle-err-invalid-contrast = Nieprawidłowy minimalny współczynnik kontrastu { $value }; oczekiwano skończonej wartości z zakresu [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Nieprawidłowa przezroczystość dla „{ $field }”: { $value }; oczekiwano skończonej wartości z zakresu [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Nie udało się zakodować pakietu motywu RON: { $error }
applet-theme-bundle-err-ron-decode = Nie udało się zdekodować pakietu motywu RON: { $error }
applet-theme-bundle-err-json-encode = Nie udało się zakodować pakietu motywu JSON: { $error }
applet-theme-bundle-err-json-decode = Nie udało się zdekodować pakietu motywu JSON: { $error }
applet-sent-test-alert = Wysłano alert testowy przez { $backend }
applet-sysmon-invalid-chars = Polecenie monitora systemu nie może zawierać znaków NUL ani nowego wiersza
applet-sysmon-set = Ustawiono polecenie monitora systemu: { $command }
applet-exported-config = Wyeksportowano pełną konfigurację v1 w formacie RON
applet-export-config-failed = Nie udało się wyeksportować konfiguracji: { $error }
applet-copied-config = Skopiowano pełną konfigurację RON do schowka
applet-reset-defaults-done = Przywrócono domyślne wartości wszystkich ustawień Pulse

### Desktop Alerts & Notifications
alerts-backend-portal = Portal XDG (org.freedesktop.portal.Notification)
alerts-backend-fdo = Powiadomienia pulpitu (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse: wysokie użycie CPU
alerts-cpu-usage-warn-body = Użycie CPU osiągnęło { $usage }% (ostrzeżenie ≥ { $threshold }%)
alerts-cpu-usage-critical-title = Pulse: krytyczne użycie CPU
alerts-cpu-usage-critical-body = Użycie CPU osiągnęło { $usage }% (krytyczne ≥ { $threshold }%)
alerts-cpu-temp-warn-title = Pulse: wysoka temperatura CPU
alerts-cpu-temp-critical-title = Pulse: krytyczna temperatura CPU
alerts-cpu-temp-body = Temperatura pakietu CPU wynosi { $current } (próg ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse: wysokie użycie GPU
alerts-gpu-usage-warn-body = Użycie GPU osiągnęło { $usage }% (ostrzeżenie ≥ { $threshold }%)
alerts-gpu-usage-critical-title = Pulse: krytyczne użycie GPU
alerts-gpu-usage-critical-body = Użycie GPU osiągnęło { $usage }% (krytyczne ≥ { $threshold }%)
alerts-gpu-temp-warn-title = Pulse: wysoka temperatura GPU
alerts-gpu-temp-critical-title = Pulse: krytyczna temperatura GPU
alerts-gpu-temp-body = Temperatura GPU wynosi { $current } (próg ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse: wysokie użycie pamięci
alerts-memory-usage-warn-body = Użycie RAM osiągnęło { $usage }% (ostrzeżenie ≥ { $threshold }%)
alerts-memory-usage-critical-title = Pulse: krytyczne użycie pamięci
alerts-memory-usage-critical-body = Użycie RAM osiągnęło { $usage }% (krytyczne ≥ { $threshold }%)
alerts-swap-usage-warn-title = Pulse: wysokie użycie przestrzeni wymiany
alerts-swap-usage-warn-body = Użycie przestrzeni wymiany osiągnęło { $usage }% (ostrzeżenie ≥ { $threshold }%)
alerts-swap-usage-critical-title = Pulse: krytyczne użycie przestrzeni wymiany
alerts-swap-usage-critical-body = Użycie przestrzeni wymiany osiągnęło { $usage }% (krytyczne ≥ { $threshold }%)
alerts-disk-usage-warn-title = Pulse: wysokie zapełnienie dysku
alerts-disk-usage-warn-body = System plików { $mount } jest zapełniony w { $usage }% (ostrzeżenie ≥ { $threshold }%)
alerts-disk-usage-critical-title = Pulse: krytyczne zapełnienie dysku
alerts-disk-usage-critical-body = System plików { $mount } jest zapełniony w { $usage }% (krytyczne ≥ { $threshold }%)
alerts-battery-low-warn-title = Pulse: niski poziom baterii
alerts-battery-low-warn-body = Bateria { $battery }: pozostało { $percent }% (ostrzeżenie ≤ { $threshold }%)
alerts-battery-low-critical-title = Pulse: krytyczny poziom baterii
alerts-battery-low-critical-body = Bateria { $battery }: pozostało { $percent }% (krytyczne ≤ { $threshold }%)
alerts-sensor-warn-title = Pulse: wysoki odczyt czujnika — { $label }
alerts-sensor-critical-title = Pulse: krytyczny odczyt czujnika — { $label }
alerts-sensor-default-title = Pulse: alert czujnika — { $label }
alerts-sensor-body = { $label } osiągnął { $current } (próg ≥ { $threshold })
alerts-test-title = Alert testowy Pulse
alerts-test-mode-enabled = włączone
alerts-test-mode-preview = podgląd
alerts-test-body = Alerty pulpitu: { $mode } · aktywne reguły: { $count } · odstęp { $cooldown } s
alerts-err-both-failed = Błąd portalu ({ $portal }); błąd powiadomień pulpitu ({ $fdo })
alerts-err-dbus-timeout = Przekroczono czas połączenia z sesyjną magistralą D-Bus
alerts-err-dbus-connect = Błąd połączenia z sesyjną magistralą D-Bus: { $error }
alerts-err-portal-timeout = Przekroczono czas wywołania powiadomienia portalu
alerts-err-fdo-timeout = Przekroczono czas wywołania powiadomienia pulpitu

# === Overview Cards ===
overview-severity-warn = ostrzeżenie
overview-severity-critical = krytyczne

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Odpytywanie rdzeni…
overview-cpu-fallback-model = Procesor
overview-cpu-avg-freq = śr. { $freq }
overview-cpu-load-avg = obc. { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = odpytywanie…
overview-cpu-cores-compact = { $total } rdz.
overview-cpu-cores-online-compact = { $online }/{ $total } rdz.
overview-cpu-a11y-name = Karta podsumowania CPU
overview-cpu-a11y-utilization = { $model }, użycie { $usage }
overview-cpu-a11y-package-temp = pakiet { $temp }
overview-cpu-a11y-peak-freq = szczyt { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } rdzeń
        [few] { $count } rdzenie
        [many] { $count } rdzeni
       *[other] { $count } rdzenia
    }
overview-cpu-a11y-cores-online = Aktywne rdzenie: { $online } z { $total }
overview-cpu-a11y-desc = { $summary }. Otwórz szczegółową kartę CPU.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Wybudzanie…
overview-gpu-status-sleeping-d3 = Uśpiony (D3)
overview-gpu-software-display = Ekran programowy
overview-gpu-wakes-on-demand = Wybudza się na żądanie
overview-gpu-clock-bar-label = Zegar GT
overview-gpu-status-standby = Czuwanie
overview-gpu-status-resuming = Wznawianie…
overview-gpu-runtime-pm = Runtime PM
overview-gpu-no-supported = Brak obsługiwanego GPU
overview-gpu-none-detected = Nie wykryto
overview-gpu-unavailable = Niedostępne
overview-gpu-drm-title = GPU { $vendor }
overview-gpu-drm-title-driver = GPU { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = maks. { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Taktowanie
overview-gpu-footer-clock-range = Zakres taktowania
overview-gpu-footer-max-clock = Maks. taktowanie
overview-gpu-footer-driver = Sterownik
overview-gpu-a11y-name = Karta podsumowania GPU
overview-gpu-a11y-name-named = Podsumowanie GPU: { $name }
overview-gpu-a11y-none = Nie wykryto obsługiwanych GPU. Otwórz kartę GPU.
overview-gpu-a11y-active-nvidia = { $name } aktywny: użycie { $usage }, { $temp }, { $power }, VRAM { $vram }. Otwórz kartę GPU.
overview-gpu-a11y-active-nvidia-hybrid = { $name } aktywny: użycie { $usage }, { $temp }, { $power }, VRAM { $vram }; { $companion }: { $companion_status }. Otwórz kartę GPU.
overview-gpu-a11y-state-waking-d3 = wybudza się z D3
overview-gpu-a11y-state-sleeping-d3 = uśpiony w D3
overview-gpu-a11y-dormant = { $name } { $state }. Otwórz kartę GPU.
overview-gpu-a11y-dormant-hybrid = { $name } { $state }; { $igpu }: { $value }. Otwórz kartę GPU.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state }; { $igpu }: { $value }, { $detail }. Otwórz kartę GPU.
overview-gpu-a11y-active-drm = { $name } aktywny: { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Otwórz kartę GPU.

## Overview: Memory Card
overview-memory-title = Pamięć
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Wymiana
overview-memory-swapfile = Plik wymiany
overview-memory-swap-partition = Partycja wym.
overview-memory-disk-swap = Wymiana na dysku
overview-memory-legend-active = Używana
overview-memory-legend-cache = Cache
overview-memory-legend-free = Wolna
overview-memory-status-off = Wył.
overview-memory-status-idle = Bezczynny
overview-memory-status-no-swap = Brak wymiany
overview-memory-status-zram-only = Tylko ZRAM
overview-memory-status-high = Wysokie
overview-memory-status-crit = Kryt.
overview-memory-a11y-name = Karta podsumowania pamięci
overview-memory-a11y-sampling = Zbieranie danych o pamięci. Otwórz szczegółową kartę Pamięć.
overview-memory-a11y-ram = RAM { $percent }, aktywna { $used_of_total }, podręczna { $cache }, wolna { $free }.
overview-memory-a11y-zram-compressed = ZRAM { $orig } (skompresowane { $compr }, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM bezczynny.
overview-memory-a11y-no-swap = Nie skonfigurowano przestrzeni wymiany.
overview-memory-a11y-zram-only = Tylko ZRAM, bez przestrzeni wymiany na dysku.
overview-memory-a11y-disk-swap-idle = { $label } bezczynny ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Otwórz szczegółową kartę Pamięć.

## Overview: Storage Card
overview-storage-title = Pamięć masowa
overview-storage-flatpak-sandbox-note = Pojemność punktów montowania hosta ukryta w piaskownicy Flatpak
overview-storage-mounts-unavailable-note = Pojemność zamontowanych systemów plików niedostępna
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = SMART UWAGA
overview-storage-read-only-badge = RO
overview-storage-wear = Zużycie { $percent }%
overview-storage-fallback-drive = Dysk
overview-storage-empty = Nie wykryto urządzeń pamięci masowej ani punktów montowania
overview-storage-empty-flatpak = Nie wykryto dysków UDisks2 ani urządzeń blokowych
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } punkt montowania na karcie Dyski
        [few] +{ $count } punkty montowania na karcie Dyski
        [many] +{ $count } punktów montowania na karcie Dyski
       *[other] +{ $count } punktu montowania na karcie Dyski
    }
overview-storage-a11y-name = Pamięć masowa
overview-storage-a11y-io = Łączne we/wy { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } zamontowany system plików, najwyżej { $percent } na { $mount }.
        [few] { $count } zamontowane systemy plików, najwyżej { $percent } na { $mount }.
        [many] { $count } zamontowanych systemów plików, najwyżej { $percent } na { $mount }.
       *[other] { $count } zamontowanego systemu plików, najwyżej { $percent } na { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } dysk przez UDisks2.
        [few] { $count } dyski przez UDisks2.
        [many] { $count } dysków przez UDisks2.
       *[other] { $count } dysku przez UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Aktywny próg ostrzeżenia.
overview-storage-a11y-critical = Aktywny krytyczny alert pamięci masowej.
overview-storage-a11y-open-tab = Otwórz kartę Dyski.

## Overview: Fans & Thermals Card
overview-fans-title = Went. i temp.
overview-fans-badge-crit = Kryt.
overview-fans-badge-warn = Uwaga
overview-fans-unit-rpm = obr./min
overview-fans-passive-no-fans = Brak czujników wentylatorów
overview-fans-vm-empty-title = Brak czujników temperatur i wentylatorów
overview-fans-vm-empty-sub = Czujniki sprzętowe niedostępne
overview-fans-all-hidden = Wszystkie wentylatory ukryte
overview-fans-overflow = +{ $count } więcej · maks. { $max_rpm } obr./min
overview-fans-no-board-thermals = Brak czujników płyty
overview-fans-thermals-hidden = Temperatury ukryte
overview-fans-fallback-fan = Wentylator { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Płyta
overview-fans-thermal-battery = Bateria
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Karta podsumowania wentylatorów i temperatur
overview-fans-a11y-passive = Chłodzenie pasywne, nie wykryto wentylatorów
overview-fans-a11y-all-hidden = Wszystkie wykryte wentylatory ukryte
overview-fans-a11y-fan-item = { $label } { $rpm } obr./min
overview-fans-a11y-fan-overflow = +{ $count } więcej (maks. { $max_rpm } obr./min)
overview-fans-a11y-fans-list = Wentylatory: { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp }, ostrzeżenie
overview-fans-a11y-thermal-item-critical = { $label } { $temp }, krytyczne
overview-fans-a11y-thermals-list = Temperatury: { $items }
overview-fans-a11y-open-tab = Otwórz szczegółową kartę wentylatorów i czujników
overview-fans-a11y-open-tab-warn = Przekroczono próg ostrzeżenia temperatury; otwórz kartę wentylatorów i czujników
overview-fans-a11y-open-tab-critical = Przekroczono krytyczny próg temperatury; otwórz kartę wentylatorów i czujników

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Sieć
tab-net-empty-no-interfaces-title = Brak interfejsów sieciowych
tab-net-empty-no-interfaces-subtitle = Na tym hoście nie wykryto żadnych interfejsów sieciowych.
tab-net-empty-filtered-title = Wszystkie interfejsy ukryte
tab-net-empty-filtered-both = Ukryte interfejsy wirtualne: { $virtual_count }, VPN: { $vpn_count }. Użyj przycisków filtrów powyżej, aby je wyświetlić.
tab-net-empty-filtered-virtual =
    { $count ->
        [one] { $count } interfejs wirtualny/kontenerowy jest ukryty. Włącz filtr Wirtualne powyżej, aby go wyświetlić.
        [few] { $count } interfejsy wirtualne/kontenerowe są ukryte. Włącz filtr Wirtualne powyżej, aby je wyświetlić.
        [many] { $count } interfejsów wirtualnych/kontenerowych jest ukrytych. Włącz filtr Wirtualne powyżej, aby je wyświetlić.
       *[other] { $count } interfejsu wirtualnego/kontenerowego jest ukryte. Włącz filtr Wirtualne powyżej, aby je wyświetlić.
    }
tab-net-empty-filtered-vpn =
    { $count ->
        [one] { $count } interfejs VPN jest ukryty. Włącz filtr VPN powyżej, aby go wyświetlić.
        [few] { $count } interfejsy VPN są ukryte. Włącz filtr VPN powyżej, aby je wyświetlić.
        [many] { $count } interfejsów VPN jest ukrytych. Włącz filtr VPN powyżej, aby je wyświetlić.
       *[other] { $count } interfejsu VPN jest ukryte. Włącz filtr VPN powyżej, aby je wyświetlić.
    }
tab-net-empty-filtered-generic = Wszystkie interfejsy są obecnie ukryte przez aktywne filtry.
tab-net-link-up = Połączony
tab-net-link-lower-layer-down = Brak sygnału
tab-net-link-dormant = Uśpiony
tab-net-link-down = Rozłączony
tab-net-link-unknown = Nieznany
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Mostek
tab-net-kind-virtual = Wirtualny
tab-net-kind-loopback = Pętla zwrotna
tab-net-kind-other = Inny
tab-net-summary-primary = Główny: { $name }
tab-net-summary-physical-up = { $active }/{ $total } fiz. połączonych
tab-net-summary-no-physical = Brak fizycznych kart sieciowych
tab-net-summary-phys-count = { $count } fiz.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } wirt.
tab-net-filter-virtual-count = Wirtualne ({ $count })
tab-net-filter-virtual-hidden = Wirtualne (ukryte: { $count })
tab-net-filter-virtual-a11y-empty = Przełącz interfejsy wirtualne i kontenerowe (wykryto 0)
tab-net-filter-virtual-a11y-hide =
    { $count ->
        [one] Ukryj { $count } interfejs wirtualny lub kontenerowy (lo, docker, mostki, veth)
        [few] Ukryj { $count } interfejsy wirtualne i kontenerowe (lo, docker, mostki, veth)
        [many] Ukryj { $count } interfejsów wirtualnych i kontenerowych (lo, docker, mostki, veth)
       *[other] Ukryj { $count } interfejsu wirtualnego lub kontenerowego (lo, docker, mostki, veth)
    }
tab-net-filter-virtual-a11y-show =
    { $count ->
        [one] Pokaż { $count } ukryty interfejs wirtualny lub kontenerowy (lo, docker, mostki, veth)
        [few] Pokaż { $count } ukryte interfejsy wirtualne i kontenerowe (lo, docker, mostki, veth)
        [many] Pokaż { $count } ukrytych interfejsów wirtualnych i kontenerowych (lo, docker, mostki, veth)
       *[other] Pokaż { $count } ukrytego interfejsu wirtualnego lub kontenerowego (lo, docker, mostki, veth)
    }
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN (ukryte: { $count })
tab-net-filter-vpn-a11y-empty = Przełącz tunelowe interfejsy VPN i Tailscale (wykryto 0)
tab-net-filter-vpn-a11y-hide =
    { $count ->
        [one] Ukryj { $count } tunelowy interfejs VPN i Tailscale
        [few] Ukryj { $count } tunelowe interfejsy VPN i Tailscale
        [many] Ukryj { $count } tunelowych interfejsów VPN i Tailscale
       *[other] Ukryj { $count } tunelowego interfejsu VPN i Tailscale
    }
tab-net-filter-vpn-a11y-show =
    { $count ->
        [one] Pokaż { $count } ukryty tunelowy interfejs VPN i Tailscale
        [few] Pokaż { $count } ukryte tunelowe interfejsy VPN i Tailscale
        [many] Pokaż { $count } ukrytych tunelowych interfejsów VPN i Tailscale
       *[other] Pokaż { $count } ukrytego tunelowego interfejsu VPN i Tailscale
    }
tab-net-sparkline-max = maks. { $ceiling }
tab-net-label-session = Sesja
tab-net-label-since-boot = Od uruchomienia
tab-net-errors-and-drops = Błędy / odrzucone
tab-net-errors = Błędy
tab-net-drops = Odrzucone
tab-net-errors-drops-summary = Bł. ↓{ $rx_err } ↑{ $tx_err } · Odrz. ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Rozłączono
tab-net-wifi-hidden = Ukryta sieć

### Power Tab
tab-power-desktop-empty-title = Zasilanie komputera · nie wykryto baterii
tab-power-desktop-empty-online = Zasilanie sieciowe aktywne — praca z zewnętrznego zasilania. Profil zasilania systemu i stan grafiki pokazano poniżej.
tab-power-desktop-empty-on-battery = Zgłoszono brak zasilania sieciowego, ale nie wykryto baterii. Profil zasilania systemu i stan grafiki pokazano poniżej.
tab-power-desktop-empty-unknown = Stan zasilania sieciowego nieznany — nie wykryto baterii systemowej. Profil zasilania systemu i stan grafiki pokazano poniżej.
tab-power-ac-online = Zasilacz podłączony
tab-power-ac-on-battery = Na baterii
tab-power-ac-unknown = Zasilacz: nieznany
tab-power-battery-numbered = Bateria { $index }
tab-power-battery-named = Bateria · { $name }
tab-power-status-charging = Ładowanie
tab-power-status-discharging = Rozładowywanie
tab-power-status-full = Naładowana
tab-power-status-not-charging = Nie ładuje
tab-power-status-unknown = Nieznany
tab-power-alert-critical = Krytyczny poziom baterii (≤ { $percent }%)
tab-power-alert-critical-charging = Krytyczny poziom baterii (≤ { $percent }%) · Ładowanie
tab-power-alert-low = Ostrzeżenie: niski poziom baterii (≤ { $percent }%)
tab-power-alert-low-charging = Ostrzeżenie: niski poziom baterii (≤ { $percent }%) · Ładowanie
tab-power-duration-under-min = <1 min
tab-power-duration-over-99h = 99 h+
tab-power-duration-hours-mins = { $hours } h { $mins } min
tab-power-duration-mins = { $mins } min
tab-power-eta-remaining = Pozostało { $duration }
tab-power-eta-until-full = { $duration } do pełnego naładowania
tab-power-eta-fully-charged = W pełni naładowana
tab-power-eta-not-charging-ac = Nie ładuje (zasilacz)
tab-power-label-voltage-current = Napięcie / prąd
tab-power-label-stored-full = Zgromadzona / pełna
tab-power-label-design-capacity = Pojemność fabryczna
tab-power-label-battery-health = Kondycja baterii
tab-power-label-cycle-count = Liczba cykli
tab-power-label-charge-thresholds = Progi ładowania
tab-power-unavailable = Niedostępne
tab-power-cycles-not-reported = Nie zgłaszana
tab-power-cycles-not-reported-zero = Nie zgłaszana (0)
tab-power-cycles-count =
    { $count ->
        [one] { $count } cykl
        [few] { $count } cykle
        [many] { $count } cykli
       *[other] { $count } cyklu
    }
tab-power-thresholds-start-stop = Początek { $start }% · Koniec { $stop }%
tab-power-thresholds-start-only = Początek { $start }%
tab-power-thresholds-stop-only = Koniec { $stop }%
tab-power-thresholds-unsupported = Domyślne / nieobsługiwane
tab-power-section-system-power = Zasilanie systemu i grafika
tab-power-badge-read-only = Tylko odczyt
tab-power-label-power-profile = Profil zasilania
tab-power-label-cpu-governor = Regulator CPU
tab-power-label-cpu-epp = Preferencja energetyczna
tab-power-label-gpu-power = Pobór mocy GPU
tab-power-label-graphics-mode = Tryb grafiki
tab-power-label-discrete-gpu = Dedykowany GPU
tab-power-profile-performance = Wydajność
tab-power-profile-balanced = Zrównoważony
tab-power-profile-battery = Oszczędzanie energii
tab-power-profile-power-saver = Oszczędzanie energii
tab-power-gfx-integrated = Zintegrowana
tab-power-gfx-hybrid = Hybrydowa
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Obliczenia
tab-power-dgpu-powered-off = Wyłączony
tab-power-dgpu-active = Aktywny
tab-power-dgpu-suspended-d3cold = Uśpiony (D3cold)
tab-power-dgpu-transitioning = Przechodzenie
tab-power-dgpu-none-detected = Nie wykryto
tab-power-dgpu-nvidia-fallback = GPU NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = GPU { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Brak czujników sprzętowych
tab-sensors-empty-no-sensors-subtitle = W tym systemie nie wykryto czytelnych kanałów wentylatorów ani czujników Linux hwmon.
tab-sensors-empty-all-hidden-title = Wszystkie czujniki ukryte
tab-sensors-empty-all-hidden-subtitle =
    { $count ->
        [one] { $count } wykryty czujnik hwmon jest obecnie ukryty w konfiguracji.
        [few] Wszystkie { $count } wykryte czujniki hwmon są obecnie ukryte w konfiguracji.
        [many] Wszystkie { $count } wykrytych czujników hwmon jest obecnie ukrytych w konfiguracji.
       *[other] Wszystkie { $count } wykrytego czujnika hwmon są obecnie ukryte w konfiguracji.
    }
tab-sensors-hidden-count =
    { $count ->
        [one] { $count } czujnik ukryty w konfiguracji
        [few] { $count } czujniki ukryte w konfiguracji
        [many] { $count } czujników ukrytych w konfiguracji
       *[other] { $count } czujnika ukrytego w konfiguracji
    }
tab-sensors-section-fans = Wentylatory
tab-sensors-fans-count =
    { $count ->
        [one] { $count } wentylator
        [few] { $count } wentylatory
        [many] { $count } wentylatorów
       *[other] { $count } wentylatora
    }
tab-sensors-fan-numbered = Wentylator { $index }
tab-sensors-fan-pwm = PWM { $percent }%
tab-sensors-fan-max = maks. { $rpm }
tab-sensors-fan-target = cel { $rpm } RPM
tab-sensors-fan-tachometer = Tachometr
tab-sensors-chip-sensor-count =
    { $count ->
        [one] { $count } czujnik
        [few] { $count } czujniki
        [many] { $count } czujników
       *[other] { $count } czujnika
    }
tab-sensors-badge-crit = Kryt.
tab-sensors-badge-warn = Uwaga
tab-sensors-badge-fault = Usterka
tab-sensors-pin = Przypnij
tab-sensors-pinned = Przypięty
tab-sensors-pin-a11y = Przypnij { $label } do górnego paska
tab-sensors-unpin-a11y = Odepnij { $label } od górnego paska
tab-sensors-tag-fan = Went.
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Dysk
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = Sieć
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Płyta
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Zasilanie
tab-sensors-fault-reported = Zgłoszono usterkę czujnika
tab-sensors-bound-min = min. { $value }
tab-sensors-bound-max = maks. { $value }
tab-sensors-bound-crit = kryt. { $value }
tab-sensors-bound-range = zakres { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Punkty montowania systemów plików hosta są ukryte w piaskownicy Flatpak; wyświetlana jest diagnostyka dysków UDisks2.
tab-storage-empty-title = Brak urządzeń pamięci masowej
tab-storage-empty-subtitle = Nie wykryto urządzeń blokowych ani zamontowanych systemów plików.
tab-storage-section-smart = Diagnostyka SMART
tab-storage-smart-empty = Telemetria SMART z UDisks2 jest niedostępna lub oczekuje na pierwsze skanowanie
tab-storage-smart-virtual-note = Diagnostyka SMART jest niedostępna na dyskach wirtualnych.
tab-storage-smart-refreshing-msg = Odpytywanie diagnostyki SMART przez UDisks2…
tab-storage-refreshing = Odświeżanie…
tab-storage-refresh-a11y = Wymuś natychmiastowe odświeżenie diagnostyki SMART z UDisks2 (tylko odczyt)
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = SMART UWAGA
tab-storage-smart-badge-na = SMART b.d.
tab-storage-smart-warning = Ostrzeżenie: { $details }
tab-storage-smart-no-counters = Brak szczegółowych liczników SMART
tab-storage-drive-fallback = Dysk
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Wirt.
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Zużycie
tab-storage-metric-avail-spare = Rezerwa
tab-storage-metric-data-written = Zapisane dane
tab-storage-metric-power-on = Czas pracy
tab-storage-metric-media-errors = Błędy nośnika
tab-storage-metric-data-read = Odczytane dane
tab-storage-metric-unsafe-off = Niebezp. wył.
tab-storage-metric-power-cycles = Cykle zasilania
tab-storage-metric-bad-sectors = Uszkodzone sektory
tab-storage-smart-cache-ttl = bufor { $ttl } s
tab-storage-smart-cache-secs-ago = bufor { $ttl } s · { $age } s temu
tab-storage-smart-cache-mins-ago = bufor { $ttl } s · { $age } min temu
tab-storage-smart-cache-hours-ago = bufor { $ttl } s · { $age } h temu
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = Blokowe we/wy
tab-storage-io-read-rate = O: { $rate }
tab-storage-io-write-rate = Z: { $rate }
tab-storage-io-busy = zajęty { $percent }
tab-storage-section-mounts = Zamontowane systemy plików
tab-storage-mounts-count =
    { $count ->
        [one] { $count } wolumin
        [few] { $count } woluminy
        [many] { $count } woluminów
       *[other] { $count } woluminu
    }
tab-storage-mounts-empty = Brak lokalnych zamontowanych systemów plików.
tab-storage-badge-ro = RO
tab-storage-mount-free = wolne { $size }

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60 s
tabs-history-range-5m = 5 min
tabs-history-range-60s-desc = Pokaż historię telemetrii z 60 sekund
tabs-history-range-5m-desc = Pokaż próbkowaną historię telemetrii z 5 minut

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Procesor
tab-cpu-freq-max = Maks.
tab-cpu-freq-avg = Śr.
tab-cpu-core-count =
    { $count ->
        [one] { $count } rdzeń
        [few] { $count } rdzenie
        [many] { $count } rdzeni
       *[other] { $count } rdzenia
    }
tab-cpu-cores-online = aktywne { $online }/{ $total }
tab-cpu-history-sampling = Zbieranie historii…
tab-cpu-history-60s = Historia 60 s · 0–100%
tab-cpu-history-5m-downsampled = Historia 5 min (próbkowana) · 0–100%
tab-cpu-history-5m-warming-up = Historia 5 min (zbieranie) · 0–100%
tab-cpu-breakdown-user = Użytk.
tab-cpu-breakdown-sys = Syst.
tab-cpu-breakdown-iowait = Oczek. we/wy
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Kradzież
tab-cpu-section-scheduler = System i planista
tab-cpu-label-governor = Regulator
tab-cpu-label-scaling-driver = Sterownik skalowania
tab-cpu-label-epp = Preferencja EPP
tab-cpu-label-load-avg = Średnie obciążenie (1 / 5 / 15 min)
tab-cpu-label-scheduler-entities = Jednostki planisty
tab-cpu-scheduler-entities-value = gotowe { $runnable } / łącznie { $total }
tab-cpu-label-tasks = Zadania (uruch. / zablok.)
tab-cpu-tasks-value = uruchomione { $running } / zablokowane { $blocked }
tab-cpu-label-context-switches = Przełączenia kontekstu
tab-cpu-label-interrupts = Przerwania
tab-cpu-section-per-core = Użycie poszczególnych rdzeni
tab-cpu-sampling-per-core = Zbieranie telemetrii rdzeni…
tab-cpu-core-offline = nieaktywny
tab-cpu-core-temps-title = Temperatury rdzeni / układów
tab-cpu-core-temps-peak = Temperatury rdzeni / układów · szczyt { $peak }
tab-cpu-core-temps-unavailable = Czujniki temperatury rdzeni niedostępne (--)
tab-cpu-core-temps-unavailable-pkg = Czujniki temperatury rdzeni niedostępne · Pakiet { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } czujnik
        [few] { $cores } · { $count } czujniki
        [many] { $cores } · { $count } czujników
       *[other] { $cores } · { $count } czujnika
    }
tab-cpu-per-core-summary-pkg = { $cores } · Pak. { $temp }
tab-cpu-section-top-processes = Procesy najbardziej obciążające CPU
tab-cpu-sampling-processes = Zbieranie aktywnych procesów hosta…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Proces
tab-cpu-col-pid-threads-state = PID · Wąt. · Stan
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <nieznany>
tab-cpu-process-meta = PID { $pid } · { $threads } wąt. · { $state }
tab-cpu-flatpak-process-detail = Lista procesów hosta jest odizolowana w Flatpak.

### GPU Tab
tab-gpu-empty-title = Nie wykryto GPU
tab-gpu-empty-subtitle = W tym systemie nie wykryto kart graficznych NVIDIA NVML ani Linux DRM.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Wybudz.
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = aktywny
tab-gpu-state-sleeping-d3 = uśpiony w D3
tab-gpu-state-waking-d3 = wybudza się z D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), wybrany
tab-gpu-selector-select-desc = Wybierz { $name } ({ $state })
tab-gpu-hero-core = Rdzeń
tab-gpu-hero-busy = Obciążenie
tab-gpu-hero-clock = Taktowanie
tab-gpu-hero-state = Stan
tab-gpu-mem-util-inline = Pam. { $percent }
tab-gpu-badge-throttled = Dławiony
tab-gpu-subtitle-driver = Sterownik { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Używana
tab-gpu-vram-free = Wolna
tab-gpu-vram-total = Łącznie
tab-gpu-label-memory-controller = Kontroler pamięci
tab-gpu-label-gtt-memory = Pamięć GTT
tab-gpu-section-power-cooling = Zasilanie i chłodzenie
tab-gpu-power-pending-after-wake = Pobór mocy oczekuje lub jest filtrowany po wybudzeniu.
tab-gpu-label-power-draw = Pobór mocy
tab-gpu-label-power-limit = Limit mocy
tab-gpu-label-die-temp = Temperatura układu
tab-gpu-label-hotspot-temp = Temperatura hotspot
tab-gpu-label-memory-temp = Temperatura pamięci
tab-gpu-label-fan-speed = Prędkość wentylatora
tab-gpu-section-clocks-pcie-media = Taktowanie, PCIe i multimedia
tab-gpu-label-graphics-clock = Taktowanie grafiki
tab-gpu-label-memory-clock = Taktowanie pamięci
tab-gpu-label-sm-clock = Taktowanie SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Koder (NVENC)
tab-gpu-label-decoder-nvdec = Dekoder (NVDEC)
tab-gpu-section-clocks-device = Taktowanie i urządzenie
tab-gpu-label-actual-clock = Rzeczywiste taktowanie
tab-gpu-label-current-clock = Bieżące taktowanie
tab-gpu-label-min-max-clock = Min. / maks. taktowanie
tab-gpu-label-min-clock = Min. taktowanie
tab-gpu-label-max-clock = Maks. taktowanie
tab-gpu-gt0-render = GT0 (renderowanie)
tab-gpu-gt1-media = GT1 (multimedia)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Temperatura
tab-gpu-label-vendor = Producent
tab-gpu-label-driver = Sterownik
tab-gpu-label-drm-card = Karta DRM
tab-gpu-label-pci-address = Adres PCI
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = Pojemność VRAM
tab-gpu-label-rtd3-guard = Ochrona uśpienia RTD3
tab-gpu-label-runtime-pm = Runtime PM
tab-gpu-pm-transitioning = Przechodzenie
tab-gpu-pm-suspended-d3 = Uśpiony (D3)
tab-gpu-status-waking = Wybudzanie…
tab-gpu-status-sleeping-d3 = Uśpiony (D3)
tab-gpu-status-standby = Czuwanie
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = GPU przechodzi między stanami D0 i D3; do ustabilizowania stanu zasilania nie są wysyłane żadne zapytania NVML, co chroni baterię i zapobiega opóźnieniom wybudzania.
tab-gpu-nvidia-d3-note = Gdy GPU jest uśpiony w D3cold, nie są wysyłane żadne zapytania NVML — oszczędza to baterię bez wybudzania dedykowanego GPU.
tab-gpu-drm-waking-note = GPU zmienia stan zasilania; odczyty częstotliwości DRM i sysfs hwmon są wstrzymane do ustabilizowania urządzenia.
tab-gpu-drm-d3-note = W stanie uśpienia D3cold nie są wykonywane żadne odczyty częstotliwości DRM ani sysfs hwmon, aby oszczędzać baterię bez wybudzania GPU.
tab-gpu-section-fdinfo = Użycie silników (fdinfo)
tab-gpu-fdinfo-on = fdinfo: wł.
tab-gpu-fdinfo-off = fdinfo: wył.
tab-gpu-fdinfo-disable-desc = Wyłącz opcjonalne profilowanie silników GPU przez /proc/<pid>/fdinfo (ten sam UID)
tab-gpu-fdinfo-enable-desc = Włącz opcjonalne profilowanie silników GPU przez /proc/<pid>/fdinfo (ten sam UID), gdy karta GPU jest otwarta
tab-gpu-fdinfo-disabled-note = Funkcja opcjonalna jest wyłączona. Po włączeniu fdinfo skanuje /proc/<pid>/fdinfo procesów o tym samym UID TYLKO gdy karta GPU jest otwarta, pokazując użycie poszczególnych silników (renderowanie, wideo, obliczenia, kopiowanie).
tab-gpu-fdinfo-idle = Bezczynny / brak aktywnych klientów DRM
tab-gpu-flatpak-fdinfo-detail = Międzyprocesowa inspekcja fdinfo GPU jest odizolowana w Flatpak.
tab-gpu-throttle-hw-thermal = Sprzęt. termiczne
tab-gpu-throttle-power-brake = Hamulec zasilania
tab-gpu-throttle-hw-slowdown = Sprzęt. spowolnienie
tab-gpu-throttle-sw-thermal = Progr. termiczne
tab-gpu-throttle-power-cap = Limit mocy
tab-gpu-throttle-sync-boost = Synchr. boost
tab-gpu-throttle-app-clocks = Taktowanie aplik.
tab-gpu-throttle-display-clock = Taktowanie ekranu
tab-gpu-throttle-flags = Flagi 0x{ $hex }
tab-gpu-nvidia-default-title = GPU NVIDIA
tab-gpu-pill-nvidia-dgpu = NVIDIA dGPU
tab-gpu-drm-title-intel-igpu = Zintegrowany GPU Intel
tab-gpu-drm-title-intel = Grafika Intel
tab-gpu-drm-title-amd-dgpu = AMD Radeon dGPU
tab-gpu-drm-title-amd = Grafika AMD
tab-gpu-drm-title-amd-apu = Grafika AMD Radeon
tab-gpu-drm-title-nvidia = GPU NVIDIA DRM
tab-gpu-drm-title-generic = Grafika DRM
tab-gpu-drm-title-driver = GPU DRM ({ $driver })
tab-gpu-pill-intel-igpu = Intel iGPU
tab-gpu-pill-intel-dgpu = Intel dGPU
tab-gpu-pill-amd-dgpu = AMD dGPU
tab-gpu-pill-amd-igpu = AMD iGPU
tab-gpu-pill-amd = GPU AMD
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = GPU DRM
tab-gpu-engine-render = Renderowanie
tab-gpu-engine-graphics = Grafika
tab-gpu-engine-compute = Obliczenia
tab-gpu-engine-video = Wideo
tab-gpu-engine-video-enhance = Poprawa wideo
tab-gpu-engine-copy = Kopiowanie
tab-gpu-engine-dma-copy = Kopiowanie DMA
tab-gpu-engine-encode = Kodowanie
tab-gpu-engine-decode = Dekodowanie
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Wideo (VCN)
tab-gpu-engine-video-uvd = Wideo (UVD)
tab-gpu-engine-encode-vce = Kodowanie (VCE)
tab-gpu-engine-generic = Silnik

### Memory Tab
tab-memory-title = Pamięć
tab-memory-status-high = Wysokie
tab-memory-status-critical = Krytyczne
tab-memory-status-idle = Bezczynny
tab-memory-legend-used = Używana
tab-memory-legend-cache = Podręczna
tab-memory-legend-free = Wolna
tab-memory-label-active = Aktywna
tab-memory-label-inactive = Nieaktywna
tab-memory-label-cached = Buforowana
tab-memory-label-buffers = Bufory
tab-memory-label-available = Dostępna
tab-memory-label-usable-total = Dostępna / łącznie
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Współdzielona
tab-memory-label-dirty = Brudne strony
tab-memory-slab-with-recl = { $total } ({ $recl } do odzysk.)
tab-memory-slab-recl-only = { $recl } do odzysk.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } zapis)
tab-memory-section-history = Historia RAM
tab-memory-history-peak = Szczyt { $percent }
tab-memory-sampling-history = Zbieranie historii RAM…
tab-memory-section-zram = Kompresja ZRAM
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } urządzenie
        [few] { $count } urządzenia
        [many] { $count } urządzeń
       *[other] { $count } urządzenia
    }
tab-memory-zram-disksize = Rozmiar dysku
tab-memory-zram-priority = Priorytet
tab-memory-zram-uncompressed = Nieskompresowane
tab-memory-zram-compressed = Skompresowane
tab-memory-zram-allocator = Alokator
tab-memory-zram-ram-saved = Zaoszczędzona RAM
tab-memory-zram-not-configured = ZRAM: nie skonfigurowano
tab-memory-section-swap-and-zram = Wymiana i ZRAM
tab-memory-section-disk-swap = Wymiana na dysku
tab-memory-swap-total = Wymiana łącznie
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Dysk
tab-memory-swap-not-configured = Nie skonfigurowano
tab-memory-swap-zram-only = Tylko ZRAM
tab-memory-swap-empty-none = Na tym hoście nie skonfigurowano przestrzeni wymiany na dysku ani urządzeń ZRAM.
tab-memory-swap-empty-disk = Nie skonfigurowano pliku ani partycji wymiany na dysku.
tab-memory-swap-priority-value = prio. { $priority }
tab-memory-system-swap = Wymiana systemowa
tab-memory-swap-kind-file = Plik
tab-memory-swap-kind-partition = Partycja
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Wymiana
tab-memory-section-top-processes = Procesy najbardziej obciążające pamięć
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Zbieranie danych o pamięci procesów…
tab-memory-process-unknown = [nieznany]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = Lista pamięci procesów hosta jest odizolowana w Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Pasek
settings-tab-colors = Kolory
settings-tab-sensors = Czujniki
settings-tab-alerts = Alerty
settings-tab-general = Ogólne
settings-tab-top-bar-desc = Dostosuj wskaźniki górnego paska, układy i zachowanie po kliknięciu panelu
settings-tab-colors-desc = Dostosuj palety kolorów, kolory RGBA modułów i kontrast WCAG
settings-tab-sensors-desc = Skonfiguruj aliasy czujników hwmon, ukryte czujniki, karty sieciowe i odpytywanie GPU
settings-tab-alerts-desc = Skonfiguruj alerty progowe i powiadomienia pulpitu
settings-tab-general-desc = Skonfiguruj interwały odpytywania, jednostki, polecenie monitora systemu i kopię zapasową konfiguracji
settings-tab-selected-desc = Sekcja ustawień { $section }, wybrana
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Własny motyw Pulse
color-studio-element-icon = Ikona
color-studio-element-primary-text = Tekst główny
color-studio-element-secondary-text = Tekst dodatkowy
color-studio-element-graph-stroke = Linia wykresu / pierścienia
color-studio-element-graph-fill = Wypełnienie wykresu + krycie
color-studio-element-pill-bg = Tło wskaźnika
color-studio-element-pill-border = Obramowanie wskaźnika
color-studio-element-warn = Próg ostrzeżenia
color-studio-element-critical = Próg krytyczny
color-studio-element-short-icon = Ikona
color-studio-element-short-primary-text = Tekst gł.
color-studio-element-short-secondary-text = Tekst dod.
color-studio-element-short-graph-stroke = Linia wykresu
color-studio-element-short-graph-fill = Wypełn. wykresu
color-studio-element-short-pill-bg = Tło
color-studio-element-short-pill-border = Obramowanie
color-studio-element-short-warn = Uwaga
color-studio-element-short-critical = Krytyczny
color-studio-target-global = Globalnie · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Pamięć
color-studio-module-thermal = Temperatura
color-studio-module-fan = Wentylator
color-studio-module-storage = Pamięć masowa
color-studio-module-network = Sieć
color-studio-module-battery = Bateria
color-studio-stop-normal = Normalny
color-studio-stop-warn = Uwaga
color-studio-stop-critical = Krytyczny
color-studio-stop-sub = Punkt { $stop } · { $hex }
color-studio-stop-name = Punkt progowy { $stop }
color-studio-stop-desc = Wybierz kolor punktu { $stop } do edycji HSVA i HEX
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Kontrast poniżej { $ratio }:1 na aktywnym panelu COSMIC
color-studio-fix-contrast = Popraw kontrast
color-studio-fix-contrast-desc = Dostosuj jasność lub krycie, aby osiągnąć docelowy kontrast WCAG
color-studio-fill-opacity-sub = Krycie wypełnienia { $percent }% (dziedziczy odcień linii)
color-studio-area-fill-opacity = Krycie wypełnienia obszaru
color-studio-graph-fill-opacity-a11y = Krycie wypełnienia wykresu
color-studio-graph-fill-opacity-desc = Dostosuj procent krycia wypełnienia minimalnego wykresu
color-studio-hex-placeholder = #RRGGBB lub #RRGGBBAA
color-studio-hex-hint = Wpisz #RGB, #RGBA, #RRGGBB lub #RRGGBBAA
color-studio-hex-err-empty = Ciąg koloru HEX jest pusty
color-studio-hex-err-prefix = Kolor HEX zawiera nieoczekiwane białe znaki lub zdublowany prefiks „#”
color-studio-hex-err-length = Nieprawidłowa długość koloru HEX: { $actual }; oczekiwano 3, 4, 6 lub 8 cyfr szesnastkowych
color-studio-hex-err-digit = Nieprawidłowa cyfra szesnastkowa „{ $ch }” na pozycji { $index }
color-studio-hex-apply-desc = Zastosuj wpisany kolor HEX
color-studio-hex-copy-desc = Skopiuj aktywny kolor HEX do schowka
color-studio-paste = Wklej
color-studio-hex-paste-desc = Wklej kolor HEX ze schowka
color-studio-channel-hue = Odcień
color-studio-channel-hue-desc = Kąt odcienia w stopniach
color-studio-channel-saturation = Nasycenie
color-studio-channel-saturation-desc = Nasycenie koloru w procentach
color-studio-channel-value = Jasność
color-studio-channel-value-desc = Jasność koloru w procentach
color-studio-channel-alpha = Alfa
color-studio-channel-alpha-desc = Krycie alfa koloru od 0 do 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Tryb koloru
color-studio-mode-solid = Jednolity
color-studio-mode-solid-desc = Edytuj jeden jednolity kolor RGBA
color-studio-mode-threshold = Progowy
color-studio-mode-threshold-desc = Edytuj dynamiczne punkty kolorów progów Normalny / Uwaga / Krytyczny
color-studio-transition = Przejście
color-studio-transition-step = Skokowe
color-studio-transition-step-desc = Wyraźna zmiana na progach ostrzeżenia i krytycznym
color-studio-transition-smooth = Płynny gradient
color-studio-transition-smooth-desc = Płynna interpolacja między punktami Normalny, Uwaga i Krytyczny
color-studio-curated-swatches = Wybrane próbki
color-studio-recent-colors = Ostatnie własne kolory
color-studio-recent-empty = Tutaj pojawią się zatwierdzone kolory HEX lub próbki (maks. 8)
color-studio-recent-swatch-name = Ostatni { $index } ({ $hex })
color-studio-swatch-apply-desc = Zastosuj próbkę { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Cyjan COSMIC
color-studio-swatch-teal = Morski
color-studio-swatch-sapphire = Szafirowy
color-studio-swatch-indigo = Indygo
color-studio-swatch-amethyst = Ametystowy
color-studio-swatch-rose = Różany
color-studio-swatch-coral = Koralowy
color-studio-swatch-amber = Bursztynowy
color-studio-swatch-emerald = Szmaragdowy
color-studio-swatch-mint = Miętowy
color-studio-swatch-sky = Błękitny
color-studio-swatch-lavender = Lawendowy
color-studio-swatch-crimson = Karmazynowy
color-studio-swatch-gold = Złoty
color-studio-swatch-lime = Limonkowy
color-studio-swatch-cobalt = Kobaltowy
color-studio-swatch-slate = Łupkowy
color-studio-swatch-graphite = Grafitowy
color-studio-swatch-charcoal = Węglowy
color-studio-swatch-ink = Atramentowy
color-studio-swatch-frost = Mroźny
color-studio-swatch-cloud = Obłoczny
color-studio-swatch-glass-dark = Ciemne szkło
color-studio-swatch-glass-light = Jasne szkło

### Settings: Colors Sub-Tab
settings-colors-palette-title = Paleta kolorów
settings-colors-live-dark-sync = Synchr. z ciemnym motywem
settings-colors-live-light-sync = Synchr. z jasnym motywem
settings-colors-palette-apply-desc = Zastosuj paletę kolorów { $palette }
settings-colors-contrast-title = Czytelność i ochrona kontrastu
settings-colors-contrast-auto-adjust = Automatycznie dostosuj czytelność dla jasnego/ciemnego motywu
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Min. kontrast { $ratio }:1
settings-colors-min-contrast-preset-desc = Ustaw minimalny docelowy kontrast WCAG na { $ratio }:1
settings-colors-min-contrast-slider-name = Minimalny współczynnik kontrastu WCAG
settings-colors-min-contrast-slider-desc = Dostosuj minimalny docelowy współczynnik kontrastu od 1.0 do 10.0
settings-colors-overrides-active = Aktywne własne nadpisania globalne lub modułów
settings-colors-overrides-clean = Wszystkie moduły używają domyślnych kolorów palety
settings-colors-reset-all = Resetuj wszystko do palety
settings-colors-reset-all-desc = Usuń wszystkie globalne i modułowe nadpisania kolorów
settings-colors-global-overrides-title = Nadpisania globalne
settings-colors-custom-count = własne: { $count }
settings-colors-module-overrides-title = Nadpisania modułów
settings-colors-modules-count =
    { $count ->
        [one] { $count } moduł
        [few] { $count } moduły
        [many] { $count } modułów
       *[other] { $count } modułu
    }
settings-colors-module-overrides-name = Nadpisania kolorów: { $module }
settings-colors-module-overrides-desc = Rozwiń lub zwiń nadpisania kolorów elementów: { $module }
settings-colors-select-target-desc = Wybierz { $target } do edycji w Studiu kolorów
settings-colors-graph-fill-opacity = Krycie wypełnienia wykresu
settings-colors-reset-global = Resetuj globalne
settings-colors-reset-global-desc = Usuń wszystkie globalne nadpisania elementów
settings-colors-reset-module = Resetuj do palety
settings-colors-reset-module-desc = Usuń nadpisania kolorów modułu { $module }
settings-colors-apply-all = Zastosuj { $element } do wszystkich
settings-colors-apply-all-desc = Zastosuj kolor aktywnego elementu globalnie do wszystkich 8 modułów
settings-colors-theme-share-title = Udostępnianie motywu (RON / JSON)
settings-colors-theme-name-placeholder = Nazwa motywu
settings-colors-bundle-format-desc = Wybierz format pakietu motywu { $format }
settings-colors-bundle-export = Eksportuj
settings-colors-bundle-export-desc = Wygeneruj pakiet motywu RON lub JSON do udostępnienia
settings-colors-bundle-copy-desc = Skopiuj tekst pakietu motywu do schowka
settings-colors-bundle-paste-desc = Wklej pakiet motywu ze schowka
settings-colors-bundle-import = Importuj
settings-colors-bundle-import-desc = Sprawdź i zastosuj wklejony pakiet motywu
settings-colors-bundle-payload-placeholder = Wklej pakiet motywu RON lub JSON…
settings-colors-bundle-hint = Eksport tworzy przenośne pakiety RON lub kompaktowe pakiety JSON

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = usterka
settings-top-bar-val-rpm = { $value } obr./min
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = wł. { $enabled }/{ $total }
settings-top-bar-preview-title = Podgląd paska na żywo
settings-top-bar-preview-hint = Nieaktywny podgląd na żywo w bieżącym motywie panelu COSMIC (przewijany, jeśli szeroki)
settings-top-bar-budget-title = Miejsce na panelu
settings-top-bar-budget-fits = { $used } / { $budget } px · Mieści się
settings-top-bar-budget-shed = { $requested } / { $budget } px · ukryte z braku miejsca: { $count }
settings-top-bar-budget-icon-fallback = Zastępcza ikona
settings-top-bar-budget-fallback-notice = Dostępne miejsce na panelu ({ $budget } px) jest węższe niż pierwszy wskaźnik — Pulse wyświetla kompaktowy przycisk z ikoną.
settings-top-bar-budget-compact-tip = Panel jest pełny — przesuń ważniejsze moduły na górę, użyj kompaktowej czcionki lub usuń dodatkowe wartości.
settings-top-bar-presets-title = Gotowe układy jednym kliknięciem
settings-top-bar-preset-apply-desc = Zastosuj układ paska { $preset }
settings-top-bar-modules-title = Kolejność modułów paska
settings-top-bar-priority-hint = Kolejność określa priorytet: przy zwężeniu panelu miejsce zachowują elementy z góry listy.
settings-top-bar-hidden-no-space = Ukryty — brak miejsca
settings-top-bar-items-count =
    { $count ->
        [one] { $count } element
        [few] { $count } elementy
        [many] { $count } elementów
       *[other] { $count } elementu
    }
settings-top-bar-close-module-picker = − Zamknij wybór modułów
settings-top-bar-add-module = + Dodaj moduł
settings-top-bar-add-module-desc = Przełącz wbudowany wybór modułu telemetrii do górnego paska
settings-top-bar-close-sensor-picker = − Zamknij wybór czujników
settings-top-bar-add-sensor = + Własny czujnik hwmon
settings-top-bar-add-sensor-desc = Przełącz wybór czujników hwmon, aby przypiąć własny wskaźnik
settings-top-bar-add-separator = Dodaj separator:
settings-top-bar-sep-pipe = | Kreska
settings-top-bar-sep-dot = · Kropka
settings-top-bar-sep-gap = Odstęp
settings-top-bar-sep-pipe-append-desc = Dodaj pionową kreskę jako separator
settings-top-bar-sep-dot-append-desc = Dodaj wyśrodkowaną kropkę jako separator
settings-top-bar-sep-gap-append-desc = Dodaj odstęp jako separator
settings-top-bar-modules-empty = Nie skonfigurowano modułów ani separatorów. Wybierz układ lub kliknij „+ Dodaj moduł” powyżej.
settings-top-bar-pick-module-hint = Kliknij moduł lub separator, aby go dodać:
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Dodaj wskaźnik telemetrii CPU
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Dodaj wskaźnik telemetrii GPU
settings-top-bar-pick-memory = + Pamięć
settings-top-bar-pick-memory-desc = Dodaj wskaźnik telemetrii pamięci
settings-top-bar-pick-fan = + Wentylator
settings-top-bar-pick-fan-desc = Dodaj wskaźnik wentylatora / czujnika
settings-top-bar-pick-storage = + Pamięć masowa
settings-top-bar-pick-storage-desc = Dodaj wskaźnik we/wy pamięci masowej
settings-top-bar-pick-network = + Sieć
settings-top-bar-pick-network-desc = Dodaj wskaźnik przepustowości sieci
settings-top-bar-pick-battery = + Bateria
settings-top-bar-pick-battery-desc = Dodaj wskaźnik baterii / zasilania
settings-top-bar-pick-pipe = + | Kreska
settings-top-bar-pick-pipe-desc = Dodaj pionową kreskę jako separator
settings-top-bar-pick-dot = + · Kropka
settings-top-bar-pick-dot-desc = Dodaj wyśrodkowaną kropkę jako separator
settings-top-bar-pick-gap = + Odstęp
settings-top-bar-pick-gap-desc = Dodaj przezroczysty odstęp
settings-top-bar-sensor-picker-title = Dostępne czujniki hwmon
settings-top-bar-sensor-picker-sampling = Odpytywanie układów hwmon… czujniki wolnych magistral (NVMe, SPD5118 DDR5, wentylatory) pojawią się za chwilę.
settings-common-not-detected = Nie wykryto
settings-top-bar-sensor-picker-empty = Nie wykryto czujników hwmon w tym systemie.
settings-top-bar-sensor-picker-hint = Wybierz dowolny wykryty kanał hwmon, aby dodać go jako własny wskaźnik:
settings-top-bar-sensor-pinned = Przypięty
settings-top-bar-sensor-add = + Dodaj
settings-top-bar-sensor-pin-desc = Przypnij { $sensor } do górnego paska
settings-top-bar-move-up-desc = Przesuń element w lewo / w górę na pasku
settings-top-bar-move-down-desc = Przesuń element w prawo / w dół na pasku
settings-top-bar-item-done = Gotowe
settings-top-bar-item-edit = Edytuj
settings-top-bar-item-edit-desc = Rozwiń lub zwiń szczegółowe opcje
settings-top-bar-item-remove-desc = Usuń ten element z górnego paska
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pak.°
settings-top-bar-sub-max-temp = Maks.°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Obc.
settings-top-bar-sub-icon-only = Tylko ikona
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:ukryj
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Wizualizacja
settings-top-bar-sub-avail = Dostępna
settings-top-bar-sub-fastest-fan-pwm = Najszybszy wentylator · PWM %
settings-top-bar-sub-fastest-fan-rpm = Najszybszy wentylator, obr./min
settings-top-bar-sub-all-fans = Wszystkie wentylatory
settings-top-bar-sub-two-line = 2 wiersze
settings-top-bar-sub-hide-below = { $parts } · Ukryj <{ $kbs }K
settings-top-bar-sub-hide-below-only = Ukryj <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Autoukrywanie na zasilaczu
settings-top-bar-sep-pipe-sub = Pionowa kreska (|)
settings-top-bar-sep-dot-sub = Wyśrodkowana kropka (·)
settings-top-bar-sep-gap-sub = Przezroczysty odstęp
settings-top-bar-title-sensor-named = Czujnik · { $label }
settings-top-bar-title-fan-max = Wentylator · maks. obr./min
settings-top-bar-title-fan-all = Wentylator · wszystkie wentylatory
settings-top-bar-title-sep-pipe = Separator · kreska
settings-top-bar-title-sep-dot = Separator · kropka
settings-top-bar-title-sep-gap = Separator · odstęp
settings-top-bar-visual-area = Obszar
settings-top-bar-visual-line = Linia
settings-top-bar-visual-ring = Pierścień
settings-top-bar-visual-bar = Pasek
settings-top-bar-visual-cores = Rdzenie
settings-top-bar-visual-style = Styl wizualizacji:
settings-top-bar-visual-set-desc = Ustaw wizualizację { $style }
settings-top-bar-decimals = Miejsca po przecinku:
settings-top-bar-decimals-desc =
    { $count ->
        [one] Wyświetlaj { $count } miejsce po przecinku
        [few] Wyświetlaj { $count } miejsca po przecinku
        [many] Wyświetlaj { $count } miejsc po przecinku
       *[other] Wyświetlaj { $count } miejsca po przecinku
    }
settings-top-bar-field-label = Etykieta
settings-top-bar-field-prefix = { $label }:
settings-top-bar-clear = Wyczyść
settings-top-bar-clear-field-desc = Wyczyść: { $label }
settings-top-bar-toggle-icon = Ikona
settings-top-bar-toggle-usage = Użycie %
settings-top-bar-toggle-percent = Procent %
settings-top-bar-toggle-power = Moc W
settings-top-bar-toggle-two-line = 2 wiersze
settings-top-bar-toggle-two-line-stack = Układ w 2 wierszach
settings-top-bar-quick-combos = Szybkie zestawy:
settings-top-bar-cpu-usage-only = Tylko użycie
settings-top-bar-cpu-usage-only-desc = Pokazuj użycie CPU w % bez temperatury i wykresu
settings-top-bar-cpu-usage-temp = Użycie + °C
settings-top-bar-cpu-usage-temp-desc = Pokazuj użycie CPU w % i temperaturę pakietu
settings-top-bar-cpu-ghz-spark = GHz + wykres
settings-top-bar-cpu-ghz-spark-desc = Pokazuj użycie CPU w %, częstotliwość w GHz i minimalny wykres obszaru
settings-top-bar-cpu-icon-desc = Przełącz ikonę CPU
settings-top-bar-cpu-usage-desc = Przełącz użycie CPU w %
settings-top-bar-cpu-clock = Taktowanie GHz
settings-top-bar-cpu-clock-desc = Przełącz częstotliwość taktowania CPU
settings-top-bar-cpu-load = Śr. obciążenie
settings-top-bar-cpu-load-desc = Przełącz 1-minutowe obciążenie jądra
settings-top-bar-cpu-stack-desc = Wyświetlaj dodatkowe odczyty CPU w 2 wierszach
settings-top-bar-cpu-temp-source = Źródło temperatury:
settings-top-bar-cpu-temp-off = Temp.: wył.
settings-top-bar-cpu-temp-off-desc = Ukryj temperaturę CPU
settings-top-bar-cpu-temp-pkg = Pakiet
settings-top-bar-cpu-temp-pkg-desc = Pokazuj temperaturę pakietu CPU (FD warstwy gorącej)
settings-top-bar-cpu-temp-max = Maks. rdzeń
settings-top-bar-cpu-temp-max-desc = Pokazuj temperaturę najgorętszego rdzenia
settings-top-bar-cpu-label-placeholder = Opcjonalny prefiks (np. CPU)
settings-top-bar-gpu-icon-desc = Przełącz ikonę GPU
settings-top-bar-gpu-usage-desc = Przełącz użycie GPU w %
settings-top-bar-gpu-temp = Temp.
settings-top-bar-gpu-temp-desc = Przełącz temperaturę GPU
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Przełącz użycie VRAM
settings-top-bar-gpu-power-desc = Przełącz moc GPU w watach
settings-top-bar-gpu-clock = Taktowanie
settings-top-bar-gpu-clock-desc = Przełącz taktowanie grafiki GPU
settings-top-bar-gpu-stack-desc = Wyświetlaj dodatkowe odczyty GPU w 2 wierszach
settings-top-bar-gpu-selector = Wybór GPU:
settings-top-bar-gpu-auto = Autom.
settings-top-bar-gpu-auto-desc = Preferuj aktywny dGPU, w przeciwnym razie iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Przypnij dedykowany GPU
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Przypnij zintegrowany GPU
settings-top-bar-gpu-both = Oba
settings-top-bar-gpu-both-desc = Wyświetlaj zarówno dGPU, jak i iGPU
settings-top-bar-gpu-d3-label = Zachowanie w uśpieniu D3cold:
settings-top-bar-gpu-d3-zzz = Przyciemnione Zzz
settings-top-bar-gpu-d3-zzz-desc = Pokazuj przyciemnione Zzz, gdy dGPU śpi w D3cold
settings-top-bar-gpu-d3-hide = Ukryj wskaźnik
settings-top-bar-gpu-d3-hide-desc = Ukrywaj wskaźnik GPU, gdy dGPU śpi w D3cold
settings-top-bar-gpu-d3-igpu = Pokaż iGPU
settings-top-bar-gpu-d3-igpu-desc = Przełączaj na telemetrię iGPU, gdy dGPU śpi w D3cold
settings-top-bar-gpu-label-placeholder = Opcjonalny prefiks (np. GPU)
settings-top-bar-mem-format = Format wyświetlania RAM:
settings-top-bar-mem-percent-desc = Pokazuj procent używanej RAM
settings-top-bar-mem-used = Używana
settings-top-bar-mem-used-desc = Pokazuj ilość używanej RAM
settings-top-bar-mem-used-total = Używana/łącznie
settings-top-bar-mem-used-total-desc = Pokazuj używaną/całkowitą RAM
settings-top-bar-mem-available = Dostępna
settings-top-bar-mem-available-desc = Pokazuj dostępną RAM
settings-top-bar-mem-text-off = Bez tekstu
settings-top-bar-mem-text-off-desc = Wyświetlaj tylko ikonę/wizualizację bez tekstu RAM
settings-top-bar-mem-icon-desc = Przełącz ikonę pamięci
settings-top-bar-mem-swap = Wymiana
settings-top-bar-mem-swap-desc = Pokazuj użycie przestrzeni wymiany
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Pokazuj współczynnik kompresji ZRAM
settings-top-bar-mem-stack-desc = Wyświetlaj dodatkowe wartości pamięci w 2 wierszach
settings-top-bar-mem-label-placeholder = Opcjonalny prefiks (np. RAM)
settings-top-bar-fan-target = Docelowy czujnik:
settings-top-bar-fan-fastest = Najszybszy
settings-top-bar-fan-fastest-desc = Pokazuj obr./min najszybszego wykrytego wentylatora
settings-top-bar-fan-all = Wszystkie wentylatory
settings-top-bar-fan-all-desc = Pokazuj wszystkie wykryte tachometry wentylatorów
settings-top-bar-fan-pick-sensor = Wybierz czujnik
settings-top-bar-fan-pick-sensor-desc = Otwórz wybór czujników hwmon, aby dodać wskaźnik konkretnego czujnika
settings-top-bar-fan-bound-key = Powiązany klucz: { $key } ({ $label })
settings-top-bar-fan-icon-desc = Przełącz ikonę wentylatora/czujnika
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Pokazuj wypełnienie PWM w procentach
settings-top-bar-fan-hide-zero = Ukryj 0 obr./min
settings-top-bar-fan-hide-zero-desc = Ukrywaj wskaźnik, gdy wentylator stoi (0 obr./min)
settings-top-bar-fan-stack-desc = Wyświetlaj dodatkowy odczyt w 2. wierszu
settings-top-bar-fan-label-placeholder = Własna etykieta wskaźnika (np. DIMM)
settings-top-bar-storage-icon-desc = Przełącz ikonę pamięci masowej
settings-top-bar-storage-read = Odczyt
settings-top-bar-storage-read-desc = Pokazuj prędkość odczytu dysku
settings-top-bar-storage-write = Zapis
settings-top-bar-storage-write-desc = Pokazuj prędkość zapisu dysku
settings-top-bar-storage-mount-pct = Punkt mont. %
settings-top-bar-storage-mount-pct-desc = Pokazuj zapełnienie systemu plików w %
settings-top-bar-storage-stack = O/Z w 2 wierszach
settings-top-bar-storage-stack-desc = Wyświetlaj prędkości odczytu i zapisu jedna pod drugą
settings-top-bar-storage-mount = Punkt montowania
settings-top-bar-storage-mount-placeholder = Ścieżka montowania (np. / lub /home)
settings-top-bar-storage-device = Urządzenie
settings-top-bar-storage-device-placeholder = Filtr dysków (puste = wszystkie fizyczne)
settings-top-bar-storage-all-disks = Wszystkie dyski
settings-top-bar-storage-all-disks-desc = Sumuj wszystkie dyski fizyczne
settings-top-bar-storage-filter-disk-desc = Ogranicz wskaźnik pamięci masowej do { $disk }
settings-top-bar-storage-label-placeholder = Opcjonalny prefiks (np. SSD)
settings-top-bar-net-layout = Układ kierunków:
settings-top-bar-net-two-line = ↓/↑ w 2 wierszach
settings-top-bar-net-two-line-desc = Pokazuj prędkości pobierania i wysyłania w 2 wierszach
settings-top-bar-net-down-only = Tylko pobieranie
settings-top-bar-net-down-only-desc = Pokazuj tylko prędkość pobierania (RX)
settings-top-bar-net-up-only = Tylko wysyłanie
settings-top-bar-net-up-only-desc = Pokazuj tylko prędkość wysyłania (TX)
settings-top-bar-net-icon-desc = Przełącz ikonę sieci
settings-top-bar-net-down = Pobieranie ↓
settings-top-bar-net-down-desc = Pokazuj prędkość pobierania
settings-top-bar-net-up = Wysyłanie ↑
settings-top-bar-net-up-desc = Pokazuj prędkość wysyłania
settings-top-bar-net-stack-desc = Wyświetlaj prędkości ↓ i ↑ jedna pod drugą
settings-top-bar-net-wifi = Sygnał Wi-Fi %
settings-top-bar-net-wifi-desc = Pokazuj siłę sygnału Wi-Fi w procentach (włącza odpytywanie Wi-Fi przez D-Bus)
settings-top-bar-net-auto-hide = Ukrywaj przy bezczynności
settings-top-bar-net-auto-hide-threshold = < { $kbs } KB/s
settings-top-bar-net-interface = Interfejs
settings-top-bar-net-interface-placeholder = Filtr interfejsów (puste = suma fizycznych)
settings-top-bar-net-all-phys = Wszystkie fiz.
settings-top-bar-net-all-phys-desc = Sumuj wszystkie fizyczne karty sieciowe
settings-top-bar-net-pin-nic-desc = Przypnij interfejs { $nic }
settings-top-bar-net-label-placeholder = Opcjonalny prefiks (np. NET)
settings-top-bar-battery-icon-desc = Przełącz ikonę baterii
settings-top-bar-battery-percent-desc = Pokazuj procent naładowania
settings-top-bar-battery-power-desc = Pokazuj moc ładowania/rozładowywania w watach
settings-top-bar-battery-eta = Czas
settings-top-bar-battery-eta-desc = Pokazuj czas do pełnego naładowania/rozładowania
settings-top-bar-battery-hide-full = Ukryj, gdy pełna na zasilaczu
settings-top-bar-battery-hide-full-desc = Ukrywaj wskaźnik baterii, gdy jest naładowana i podłączona do zasilacza
settings-top-bar-battery-stack-desc = Wyświetlaj dodatkową wartość baterii w 2. wierszu
settings-top-bar-battery-label-placeholder = Opcjonalny prefiks (np. BAT)
settings-top-bar-sep-style = Styl separatora:
settings-top-bar-sep-pipe-desc = Wyświetlaj subtelną pionową linię
settings-top-bar-sep-dot-desc = Wyświetlaj subtelną wyśrodkowaną kropkę
settings-top-bar-sep-gap-desc = Wyświetlaj przezroczysty odstęp
settings-top-bar-global-title = Globalne ustawienia panelu
settings-top-bar-container-style = Styl kontenera:
settings-top-bar-container-unified = Wspólny
settings-top-bar-container-unified-desc = Jedna wspólna kapsuła pod wszystkimi elementami paska
settings-top-bar-container-individual = Osobny
settings-top-bar-container-individual-desc = Osobna kapsuła wokół każdego wskaźnika paska
settings-top-bar-container-borderless = Bez ramki
settings-top-bar-container-borderless-desc = Przezroczyste odczyty bezpośrednio na panelu COSMIC
settings-top-bar-corner-radius = Promień narożników
settings-top-bar-pill-padding = Wewnętrzny margines wskaźnika
settings-top-bar-font-scale = Skala czcionki:
settings-top-bar-font-compact = Mała (0.88×)
settings-top-bar-font-compact-desc = Kompaktowa czcionka paska
settings-top-bar-font-default = Normalna (1.0×)
settings-top-bar-font-default-desc = Domyślna czcionka panelu COSMIC
settings-top-bar-font-large = Duża (1.15×)
settings-top-bar-font-large-desc = Powiększona czcionka dla lepszej czytelności
settings-top-bar-click-behavior = Zachowanie po kliknięciu panelu:
settings-top-bar-click-overview = Otwórz przegląd
settings-top-bar-click-overview-desc = Kliknięcie dowolnego wskaźnika otwiera pulpit Przegląd
settings-top-bar-click-jump = Przejdź do karty
settings-top-bar-click-jump-desc = Kliknięcie wskaźnika otwiera kartę telemetrii danego modułu
settings-top-bar-click-jump-hint = Kliknięcie wskaźnika przechodzi od razu do odpowiedniej karty (CPU, GPU, Pamięć itd.)
settings-top-bar-click-overview-hint = Kliknięcie dowolnego wskaźnika paska otwiera wspólny pulpit Przegląd

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filtruj czujniki lub interfejsy…
settings-sensors-clear = Wyczyść
settings-sensors-clear-search-desc = Wyczyść filtr wyszukiwania czujników
settings-sensors-search-summary =
    Wyświetlono { $matching } z { $total } { $total ->
        [one] czujnika hwmon
        [few] czujników hwmon
        [many] czujników hwmon
       *[other] czujnika hwmon
    } · { $nics } { $nics ->
        [one] interfejs sieciowy
        [few] interfejsy sieciowe
        [many] interfejsów sieciowych
       *[other] interfejsu sieciowego
    }
settings-sensors-probes-title = Telemetria sprzętu i GPU
settings-sensors-rtd3-title = Ochrona uśpienia NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Sprawdza PCI runtime_status przed wywołaniami NVML i ogranicza kontrole bezczynnego, wybudzonego GPU do co 15 s po 3 próbkach 0%.
settings-sensors-fdinfo-title = Użycie silników GPU DRM (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Opcjonalne profilowanie silników przez /proc/<pid>/fdinfo (ten sam UID), gdy karta GPU jest otwarta.
settings-sensors-fdinfo-desc-native = Opcjonalny podział silników Intel/DRM przez /proc/<pid>/fdinfo (ten sam UID); działa tylko przy otwartej karcie GPU, a piaskownice Flatpak izolują PID hosta.
settings-sensors-flatpak-fdinfo-warning = Wykryto piaskownicę Flatpak: przestrzenie nazw PID hosta są odizolowane, więc fdinfo sprawdza tylko procesy wewnątrz tej piaskownicy.
settings-sensors-nics-title = Interfejsy sieciowe
settings-sensors-nics-empty = Nie wykryto interfejsów sieciowych.
settings-sensors-nics-detected = wykryto: { $count }
settings-sensors-show-virtual-nics = Pokazuj wirtualne i kontenerowe interfejsy (lo, docker, veth)
settings-sensors-show-vpn-nics = Pokazuj tunele VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = Oczekiwanie na pierwszą migawkę telemetrii, aby wyświetlić interfejsy…
settings-sensors-nics-no-match = Żaden interfejs sieciowy nie pasuje do bieżącego filtra.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Wirtualny
settings-sensors-nic-cat-physical = Fizyczny
settings-sensors-nic-cat-saved = Zapisany
settings-sensors-link-up = Połączony
settings-sensors-link-down = Rozłączony
settings-sensors-link-dormant = Uśpiony
settings-sensors-link-offline = Niedostępny
settings-sensors-hidden = Ukryty
settings-sensors-visible = Widoczny
settings-sensors-nic-show-desc = Pokazuj { $nic } w diagnostyce sieci
settings-sensors-nic-hide-desc = Ukryj { $nic } w diagnostyce sieci
settings-sensors-hwmon-title = Czujniki sprzętowe (hwmon)
settings-sensors-hwmon-sampling = Odpytywanie drzewa czujników hwmon… Czujniki pojawią się tu za chwilę.
settings-sensors-hwmon-empty = Na tym hoście nie wykryto kanałów czujników hwmon.
settings-sensors-hwmon-no-match = Żaden czujnik hwmon nie pasuje do bieżącego filtra wyszukiwania.
settings-sensors-channel-count = { $count } kan.
settings-sensors-fault = Usterka
settings-sensors-badge-aliased = Alias
settings-sensors-val-rpm = { $value } obr./min
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Własny alias…
settings-sensors-alias-save-desc = Zapisz własny alias czujnika
settings-sensors-alias-clear-desc = Przywróć sprzętową etykietę czujnika
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = Zmień nazwę { $sensor }
settings-sensors-action-reset-alias = Resetuj alias
settings-sensors-action-reset-alias-desc = Usuń własny alias dla { $sensor }
settings-sensors-action-show = Pokaż
settings-sensors-action-hide = Ukryj
settings-sensors-action-show-desc = Przywróć { $sensor } na karcie Czujniki
settings-sensors-action-hide-desc = Ukryj { $sensor } na karcie Czujniki
settings-sensors-action-pinned = Przypięty
settings-sensors-action-pin = Przypnij do paska
settings-sensors-action-unpin-desc = Odepnij { $sensor } od górnego paska COSMIC
settings-sensors-action-pin-desc = Przypnij { $sensor } do górnego paska COSMIC
settings-sensors-offline-title = Zapisane niedostępne czujniki
settings-sensors-action-unhide = Przywróć
settings-sensors-action-unhide-key-desc = Przywróć widoczność { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Alerty pulpitu
settings-alerts-status-off = Wył.
settings-alerts-enable-title = Włącz powiadomienia o alertach na pulpicie
settings-alerts-enable-desc = Dostarczane przez portal XDG niewymagający uprawnień (org.freedesktop.portal.Notification) z łagodnym przejściem na org.freedesktop.Notifications.
settings-alerts-test-prompt = Sprawdź dostarczanie przez portal / powiadomienia COSMIC:
settings-alerts-send-test = Wyślij alert testowy
settings-alerts-send-test-desc = Wyślij teraz testowe powiadomienie pulpitu
settings-alerts-cooldown = Odstęp między powiadomieniami
settings-alerts-builtin-title = Reguły progowe dla wskaźników
settings-alerts-rule-cpu-usage = Użycie CPU
settings-alerts-rule-cpu-temp = Temperatura pakietu CPU
settings-alerts-rule-gpu-usage = Użycie GPU
settings-alerts-rule-gpu-temp = Temperatura GPU
settings-alerts-rule-memory-usage = Użycie pamięci
settings-alerts-rule-swap-usage = Użycie przestrzeni wymiany
settings-alerts-rule-disk-usage = Zapełnienie dysków
settings-alerts-rule-battery-low = Niski poziom baterii (rozładowywanie)
settings-alerts-custom-title = Własne progi czujników (NVMe / DIMM / hwmon)
settings-alerts-rule-count =
    { $count ->
        [one] { $count } reguła
        [few] { $count } reguły
        [many] { $count } reguł
       *[other] { $count } reguły
    }
settings-alerts-waiting-snapshot = Oczekiwanie na migawkę hwmon, aby wykryć czujniki NVMe, DIMM i wentylatory…
settings-alerts-no-hwmon-detected = Nie wykryto czujników hwmon w tym systemie.
settings-alerts-all-configured = Wszystkie wykryte widoczne czujniki hwmon mają już własne reguły alertów.
settings-alerts-no-custom-rules = Nie skonfigurowano jeszcze własnych reguł dla czujników hwmon.
settings-alerts-quick-select-label = Szybki wybór czujników temperatury NVMe i DIMM:
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Wybierz { $sensor } dla własnej reguły alertu
settings-alerts-add-sensor-rule = Dodaj regułę czujnika
settings-alerts-add-sensor-rule-desc = Dodaj regułę progową alertu dla { $sensor }
settings-alerts-remove = Usuń
settings-alerts-remove-desc = Usuń regułę alertu dla { $rule }
settings-alerts-bound-warn = Uwaga
settings-alerts-bound-crit = Kryt.
settings-alerts-decrease-desc = Zmniejsz próg { $bound }
settings-alerts-increase-desc = Zwiększ próg { $bound }
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } obr./min
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Interwały odpytywania i bufora
settings-general-closed-poll = Odpytywanie przy zamkniętym oknie (pasek)
settings-general-open-poll = Odpytywanie przy otwartym oknie (pulpit)
settings-general-smart-ttl = Czas życia bufora SMART
settings-general-polling-hint = Dłuższe interwały przy zamkniętym oknie ograniczają wybudzenia; zapytania SMART przez UDisks2 są wykonywane tylko przy otwartym Przeglądzie lub karcie Dyski.
settings-general-units-title = Jednostki wyświetlania
settings-general-units-temp = Temperatura
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Używaj stopni Celsjusza
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Używaj stopni Fahrenheita
settings-general-units-size = Pamięć masowa i operacyjna
settings-general-unit-iec = IEC GiB
settings-general-unit-iec-desc = Używaj binarnych przedrostków IEC (KiB, MiB, GiB)
settings-general-unit-si = SI GB
settings-general-unit-si-desc = Używaj dziesiętnych przedrostków SI (kB, MB, GB)
settings-general-units-net = Przepustowość sieci
settings-general-unit-bytes-per-sec = B/s (MB/s)
settings-general-unit-bytes-per-sec-desc = Wyświetlaj przepustowość sieci w bajtach na sekundę
settings-general-unit-bits-per-sec = b/s (Mb/s)
settings-general-unit-bits-per-sec-desc = Wyświetlaj przepustowość sieci w bitach na sekundę
settings-general-unit-compact = Kompaktowy
settings-general-unit-compact-desc = Wyświetlaj bardzo krótki przyrostek prędkości sieci
settings-general-sysmon-title = Zewnętrzny monitor systemu
settings-general-sysmon-apply-desc = Zapisz własne polecenie monitora systemu
settings-general-sysmon-default-desc = Wyczyść szkic, aby przywrócić polecenie cosmic-monitor
settings-general-sysmon-active = Aktywne polecenie: { $command }
settings-general-sysmon-draft = Aktywne: { $command } (niezapisany szkic — kliknij Zastosuj)
settings-general-sysmon-hint-flatpak = Uruchamiane przez flatpak-spawn --host po kliknięciu w stopce. Pozostaw puste i kliknij Zastosuj, aby przywrócić cosmic-monitor.
settings-general-sysmon-hint-native = Uruchamiane po kliknięciu w stopce (argumenty dzielone spacjami, bez powłoki). Pozostaw puste i kliknij Zastosuj, aby przywrócić cosmic-monitor.
settings-general-backup-title = Kopia zapasowa i reset konfiguracji
settings-general-schema-badge = v1 RON
settings-general-export-config = Eksportuj pełną konfigurację (RON)
settings-general-export-config-desc = Serializuj pełną PulseConfig do czytelnego tekstu RON
settings-general-copy-config-desc = Skopiuj wyeksportowaną konfigurację RON do schowka
settings-general-reset-confirm-prompt = Zresetować wszystkie ustawienia, palety i alerty Pulse?
settings-general-reset-confirm = Potwierdź reset
settings-general-reset-confirm-desc = Potwierdź przywrócenie fabrycznych ustawień Pulse
settings-general-reset-cancel-desc = Anuluj przywracanie ustawień domyślnych
settings-general-reset-hint = Przywróć ustawienia fabryczne (najpierw pyta o potwierdzenie).
settings-general-reset-defaults = Przywróć domyślne
settings-general-reset-defaults-desc = Przygotuj potwierdzenie przywrócenia domyślnych ustawień Pulse

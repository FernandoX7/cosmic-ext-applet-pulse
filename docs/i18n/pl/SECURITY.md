# Polityka bezpieczeństwa

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <strong>Polski</strong> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Obsługiwane wersje

| Wersja | Wsparcie |
| :--- | :--- |
| `0.1.x` | Tak |

Poprawki bezpieczeństwa są przenoszone do bieżącej gałęzi wydania mniejszego i publikowane przez GitHub Releases (`.deb`) oraz `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Architektura bezpieczeństwa i model zagrożeń

Pulse zaprojektowano od podstaw jako aplet telemetrii sprzętu działający **z najmniejszymi uprawnieniami i wyłącznie w trybie odczytu** dla pulpitu Pop!_OS COSMIC™.

### Główne niezmienniki bezpieczeństwa

1. **Telemetria sprzętu wyłącznie do odczytu (zero zapisów, zero eskalacji):**
   - Pulse odczytuje standardowe, niewymagające uprawnień pseudosystemy plików jądra Linux (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), dynamiczną bibliotekę `libnvidia-ml.so.1` (tylko wtedy, gdy GPU jest już aktywny w stanie PCI D0, nigdy nie wybudzając GPU w D3cold) oraz właściwości i sygnały D-Bus w trybie tylko do odczytu.
   - Pulse **nigdy** nie żąda uprawnień `root`, `sudo`, uwierzytelnienia Polkit, `CAP_SYS_RAWIO` ani prawa zapisu do `/sys` czy węzłów sterujących sprzętem (bez krzywych wentylatorów, regulacji napięć, podkręcania czy zapisywania profili zasilania).

2. **Zero podprocesów telemetrycznych:**
   - Pulse **nigdy** nie uruchamia powłok ani zewnętrznych narzędzi CLI (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) do zbierania telemetrii. Całe parsowanie zaimplementowano w bezpiecznym pamięciowo kodzie Rust bezpośrednio na plikach jądra, deskryptorach plików (`pread64`), powiązaniach C biblioteki NVML oraz wywołaniach D-Bus przez `zbus 6` działający wyłącznie na Tokio.

3. **Ograniczone i oczyszczane uruchamianie Monitora systemu z inicjatywy użytkownika:**
   - Jedynym uruchamianym procesem zewnętrznym w Pulse jest kliknięty przez użytkownika przycisk **Otwórz Monitor systemu** w stopce wyskakującego okna (domyślnie: `cosmic-monitor`, konfigurowalne przez `system_monitor_command`).
   - Ciągi poleceń zawierające znak NUL lub znak nowego wiersza są odrzucane, a polecenie jest uruchamiane bezpośrednio przez `execve` (z podziałem na argumenty `argv` według białych znaków ASCII, bez uruchamiania powłoki).
   - W środowisku Flatpak uruchamianie odbywa się przez `flatpak-spawn --host` z przekazaniem tokenu aktywacji XDG Wayland (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), a procesy potomne są sprzątane asynchronicznie za pomocą linuksowego `pidfd_open` + Tokio `AsyncFd` (`epoll`) bez procesów zombie i bez dodatkowych wątków systemowych.

4. **Plik `.desktop` o najmniejszych uprawnieniach (zero `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` całkowicie pomija `X-HostWaylandDisplay`, zapobiegając uprzywilejowanej ucieczce z wyświetlacza kompozytora Wayland.

5. **Minimalne uprawnienia piaskownicy Flatpak (egzekwowane w CI):**
   - Manifest Flatpak (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) buduje się całkowicie offline (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), instaluje informacje licencyjne w `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` i jest kontrolowany przy każdym commicie przez `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - Pulse jawnie zakazuje używania `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` oraz nieużywanego `--system-talk-name=org.freedesktop.UPower`.
   - Powiadomienia pulpitu o alertach korzystają w pierwszej kolejności z niewymagającego uprawnień interfejsu XDG Portal (`org.freedesktop.portal.Notification`), przechodząc na `org.freedesktop.Notifications` wyłącznie w instalacjach natywnych bez portalu.

   **Pełny wykaz flag Flatpak `finish-args` (100% zgodności z manifestem):**

   | Flaga | Zakres | Uzasadnienie ściśle w trybie tylko do odczytu |
   | :--- | :--- | :--- |
   | `--share=ipc` | IPC piaskownicy | Transport powierzchni pamięci współdzielonej Wayland (`softbuffer` / SHM) z kompozytorem. |
   | `--share=network` | Przestrzeń sieciowa hosta | Wymagana wyłącznie do widoczności przestrzeni nazw sieciowej hosta Linux, aby `/proc/net/dev` udostępniał liczniki bajtów i pakietów fizycznych, wirtualnych i VPN kart sieciowych hosta (bez niej bubblewrap izoluje proces do przestrzeni zawierającej wyłącznie pętlę zwrotną). **Pulse nie otwiera żadnych gniazd wychodzących i nie wykonuje żadnych żądań sieciowych, analityki ani sprawdzania aktualizacji.** |
   | `--socket=wayland` | Wyświetlanie | Natywne renderowanie panelu Wayland COSMIC i wyskakującego okna w stylu Frosted Glass (zero wersji zapasowej X11). |
   | `--device=dri` | Węzeł GPU | Telemetria DRM sysfs/GPU w trybie tylko do odczytu i dostęp do buforów Wayland (nigdy `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | Konfiguracja COSMIC | Śledzenie w trybie tylko do odczytu jasnego/ciemnego/wysokokontrastowego motywu, koloru akcentu i układu panelu pulpitu COSMIC. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Konfiguracja Pulse | Ograniczony zapis wyłącznie dla własnych ustawień `cosmic-config` v1 RON aplikacji Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | Sesyjna magistrala D-Bus | Integracja na żywo z ustawieniami i motywem pulpitu COSMIC. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | Sesyjna magistrala D-Bus | Podusługi demona ustawień COSMIC działające na żywo. |
   | `--talk-name=org.freedesktop.Flatpak` | Sesyjna magistrala D-Bus | Uruchamianie Monitora systemu COSMIC (`cosmic-monitor`) przez `flatpak-spawn --host` po kliknięciu przez użytkownika. |
   | `--system-talk-name=org.freedesktop.UDisks2` | Systemowa magistrala D-Bus | Odczyt kondycji SMART NVMe/ATA i zapasowy odczyt pojemności dysków wyłącznie do odczytu (bufor TTL 60 s). |
   | `--system-talk-name=com.system76.PowerDaemon` | Systemowa magistrala D-Bus | Odczyt aktywnego profilu zasilania Pop!_OS, trybu przełączanej grafiki i progów ładowania wyłącznie do odczytu. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | Systemowa magistrala D-Bus | Standardowe zapytania o profil zasilania i aktualizacje sygnału `ActiveProfile` wyłącznie do odczytu. |
   | `--system-talk-name=net.hadess.PowerProfiles` | Systemowa magistrala D-Bus | Zapasowy odczyt w trybie tylko do odczytu dla systemów korzystających ze starszego `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | Systemowa magistrala D-Bus | Odczyt metadanych aktywnego Wi-Fi (SSID, siła sygnału i wynegocjowana przepływność) wyłącznie do odczytu. |

6. **Utwardzanie wobec niezaufanych danych wejściowych:**
   - Importowane pakiety motywów RON/JSON egzekwują ścisły limit rozmiaru `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), jawną walidację wersji schematu i czyste, bezpieczne parsowanie bez wykonywania kodu.
   - Uszkodzone lub ucięte pliki `cosmic-config` v1 RON płynnie wracają do zweryfikowanych wartości domyślnych bez paniki.
   - Łańcuch dostaw zależności jest stale kontrolowany w CI za pomocą `cargo-deny` (`advisories`, `licenses`, `sources`).

### Poza zakresem i znane ograniczenia platformy

- W środowisku Flatpak izolacja przestrzeni nazw PID hosta ogranicza wgląd w `/proc/<pid>` oraz widoczność punktów montowania hosta do samej piaskownicy; Pulse wyświetla wyraźny baner informacyjny w interfejsie i kieruje użytkowników do Monitora systemu COSMIC lub natywnego pakietu `.deb`, zamiast żądać szerokich obejść w rodzaju `--filesystem=host` czy dodatkowych `--talk-name`.
- Lokalne wartości telemetrii sprzętu (obciążenie CPU, statystyki RAM, temperatury, liczniki bajtów kart sieciowych, SSID Wi-Fi po przyznaniu dostępu do odczytu w NetworkManager) są wyświetlane wyłącznie w lokalnej sesji pulpitu użytkownika; Pulse nie wysyła żadnej telemetrii sieciowej, nie zbiera analityki ani nie łączy się ze zdalnymi serwerami w celu sprawdzania aktualizacji.

---

## Zgłaszanie podatności

**Prosimy nie zgłaszać podatności bezpieczeństwa poprzez publiczne zgłoszenia GitHub Issues ani pull requesty.**

Podejrzewane podatności zgłaszaj prywatnie poprzez **GitHub Security Advisories** w kanonicznym repozytorium:

- **Adres prywatnego zgłoszenia:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Jeśli to możliwe, dołącz:

- Wersję, której dotyczy problem (np. `v0.1.0`), oraz metodę instalacji (Flatpak, `.deb` lub kompilacja ze źródeł).
- Czytelny opis podatności i jej wpływu na bezpieczeństwo (np. obejście granicy uprawnień, ucieczka z piaskownicy, wstrzyknięcie poleceń, awaria parsera/DoS, ostrzeżenie dotyczące zależności).
- Minimalne kroki reprodukcji lub dane dowodowe proof-of-concept (na przykład zniekształcony pakiet RON/JSON lub przykładowe dane sysfs).

### SLA odpowiedzi

- **Potwierdzenie odbioru:** W ciągu **72 godzin** od otrzymania zgłoszenia.
- **Wstępna analiza i ocena wagi:** W ciągu **7 dni**.
- **Poprawka i skoordynowane ujawnienie:** Problemy krytyczne i wysokie mają priorytet w celu wydania poprawki w ciągu **14–30 dni**, w uzgodnieniu ze zgłaszającym przed publikacją publicznego biuletynu bezpieczeństwa. W biuletynie i w `CHANGELOG.md` zostanie umieszczone podziękowanie, chyba że zgłaszający poprosi o anonimowość.

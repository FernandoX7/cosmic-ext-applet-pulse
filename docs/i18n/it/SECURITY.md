# Politica di sicurezza

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <strong>Italiano</strong> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Versioni supportate

| Versione | Supportata |
| :--- | :--- |
| `0.1.x` | Sì |

Le correzioni di sicurezza vengono riportate sulla linea di rilascio minore corrente e distribuite tramite GitHub Releases (`.deb`) e `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Architettura di sicurezza e modello delle minacce

Pulse è progettato da zero come applet di telemetria hardware **ai privilegi minimi e rigorosamente in sola lettura** per il desktop Pop!_OS COSMIC™.

### Invarianti di sicurezza fondamentali

1. **Telemetria hardware rigorosamente in sola lettura (zero scritture, zero escalation):**
   - Pulse legge gli pseudo-filesystem standard e non privilegiati del kernel Linux (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), la libreria dinamica `libnvidia-ml.so.1` (solo quando una GPU è già attiva in PCI D0, senza mai risvegliare GPU in D3cold) e proprietà/segnali D-Bus in sola lettura.
   - Pulse **non** richiede **mai** `root`, `sudo`, l'autenticazione Polkit, `CAP_SYS_RAWIO` o l'accesso in scrittura a `/sys` o ai nodi di controllo dell'hardware (nessuna curva delle ventole, regolazione della tensione, overclock o scrittura dei profili energetici).

2. **Zero sottoprocessi di telemetria:**
   - Pulse **non** avvia **mai** shell o utility CLI esterne (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) per raccogliere la telemetria. Tutto il parsing è implementato in Rust memory-safe direttamente su file del kernel, FD (`pread64`), binding C di NVML e chiamate D-Bus tramite `zbus 6` solo Tokio.

3. **Avvio del Monitor di sistema limitato, sanificato e su iniziativa dell'utente:**
   - L'unico avvio di un processo esterno in Pulse è il pulsante **Apri Monitor di sistema** nel piè di pagina del riquadro, cliccato dall'utente (predefinito: `cosmic-monitor`, configurabile dall'utente tramite `system_monitor_command`).
   - Le stringhe di comando vengono rifiutate se contengono caratteri NUL o di nuova riga e vengono eseguite direttamente tramite `execve` (suddividendo gli spazi ASCII in argv senza invocare una shell).
   - All'interno di Flatpak, l'avvio usa `flatpak-spawn --host` con propagazione del token di attivazione XDG di Wayland (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), e i processi figli vengono raccolti in modo asincrono tramite Linux `pidfd_open` + Tokio `AsyncFd` (`epoll`), con zero processi zombie e zero thread di sistema aggiuntivi.

4. **Desktop entry ai privilegi minimi (zero `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omette completamente `X-HostWaylandDisplay`, impedendo l'evasione privilegiata verso il display del compositor Wayland.

5. **Permessi minimi della sandbox Flatpak (imposti dalla CI):**
   - Il manifest Flatpak (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) compila rigorosamente offline (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), installa gli avvisi di licenza in `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` e viene verificato a ogni commit da `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - Pulse vieta esplicitamente `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` e il non utilizzato `--system-talk-name=org.freedesktop.UPower`.
   - Le notifiche di avviso sul desktop usano per prima l'interfaccia del portale XDG senza permessi (`org.freedesktop.portal.Notification`), ripiegando su `org.freedesktop.Notifications` solo nelle installazioni native prive di portale.

   **Inventario completo dei `finish-args` di Flatpak (parità al 100% con il manifest):**

   | Flag | Ambito | Giustificazione in sola lettura |
   | :--- | :--- | :--- |
   | `--share=ipc` | IPC della sandbox | Trasporto delle superfici Wayland in memoria condivisa (`softbuffer` / SHM) con il compositor. |
   | `--share=network` | Namespace di rete dell'host | Necessario esclusivamente per la visibilità del namespace di rete Linux dell'host, così che `/proc/net/dev` esponga i contatori di byte/pacchetti delle NIC fisiche, virtuali e VPN dell'host (senza di esso, bubblewrap isola il processo in un namespace con solo loopback). **Pulse non apre alcun socket in uscita e non effettua richieste di rete, analisi o controlli degli aggiornamenti.** |
   | `--socket=wayland` | Display | Rendering nativo del pannello COSMIC Wayland e del riquadro in vetro satinato (nessun ripiego su X11). |
   | `--device=dri` | Nodo GPU | Telemetria DRM sysfs/GPU in sola lettura e accesso ai buffer Wayland (mai `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | Configurazione COSMIC | Monitoraggio in sola lettura del tema chiaro/scuro/alto contrasto, dell'accento e del layout del pannello del desktop COSMIC. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Configurazione di Pulse | Persistenza circoscritta esclusivamente alle impostazioni RON `cosmic-config` v1 di Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | D-Bus di sessione | Integrazione live delle impostazioni e del tema del desktop COSMIC. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | D-Bus di sessione | Sottoservizi live del demone delle impostazioni COSMIC. |
   | `--talk-name=org.freedesktop.Flatpak` | D-Bus di sessione | Avvio, su clic dell'utente, del Monitor di sistema COSMIC (`cosmic-monitor`) tramite `flatpak-spawn --host`. |
   | `--system-talk-name=org.freedesktop.UDisks2` | D-Bus di sistema | Stato SMART NVMe/ATA in sola lettura e ripiego per la capacità delle unità (cache TTL di 60 s). |
   | `--system-talk-name=com.system76.PowerDaemon` | D-Bus di sistema | Profilo energetico attivo di Pop!_OS, modalità grafica commutabile e soglie di carica in sola lettura. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | D-Bus di sistema | Interrogazioni in sola lettura dei profili energetici standard e aggiornamenti tramite il segnale `ActiveProfile`. |
   | `--system-talk-name=net.hadess.PowerProfiles` | D-Bus di sistema | Ripiego in sola lettura per i sistemi con il vecchio `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | D-Bus di sistema | Metadati in sola lettura su SSID Wi-Fi attivo, potenza del segnale e bitrate negoziato. |

6. **Protezione contro input non attendibili:**
   - I pacchetti tema RON/JSON importati impongono un limite rigoroso di dimensione di `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), una convalida esplicita della versione dello schema e un parsing puro e sicuro senza alcuna esecuzione di codice.
   - I file RON `cosmic-config` v1 corrotti o troncati ripiegano in modo pulito su valori predefiniti convalidati, senza panic.
   - La catena di fornitura delle dipendenze viene verificata continuamente in CI con `cargo-deny` (`advisories`, `licenses`, `sources`).

### Fuori ambito / limiti noti della piattaforma

- All'interno di Flatpak, l'isolamento del namespace PID dell'host limita l'ispezione di `/proc/<pid>` e la visibilità dei mount dell'host alla sandbox; Pulse mostra un esplicito banner di avviso integrato e indirizza gli utenti al Monitor di sistema COSMIC o al pacchetto nativo `.deb`, invece di richiedere evasioni ampie come `--filesystem=host` o `--talk-name`.
- I valori della telemetria hardware locale (carico della CPU, statistiche della RAM, temperature, contatori di byte delle NIC, SSID Wi-Fi quando è concesso l'accesso in lettura a NetworkManager) vengono mostrati solo nella sessione desktop dell'utente locale; Pulse non effettua alcuna telemetria di rete, analisi o richiesta di aggiornamento verso server remoti.

---

## Segnalare una vulnerabilità

**Non segnalare le vulnerabilità di sicurezza tramite le Issue pubbliche di GitHub o le pull request.**

Segnala privatamente le vulnerabilità sospette usando i **GitHub Security Advisories** sul repository canonico:

- **URL per la segnalazione privata:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Includi, se possibile:

- La versione interessata (es. `v0.1.0`) e il metodo di installazione (Flatpak, `.deb` o compilazione dai sorgenti).
- Una descrizione chiara della vulnerabilità e del suo impatto sulla sicurezza (es. aggiramento dei confini dei privilegi, evasione dalla sandbox, iniezione di comandi, crash/DoS del parser, advisory su una dipendenza).
- I passaggi minimi di riproduzione o un input proof-of-concept (come un pacchetto RON/JSON malformato o una fixture sysfs).

### SLA di risposta

- **Presa in carico:** entro **72 ore** dalla ricezione della segnalazione.
- **Triage e valutazione della gravità:** entro **7 giorni**.
- **Correzione e divulgazione coordinata:** i problemi critici/gravi hanno la priorità per un rilascio correttivo entro **14–30 giorni**, coordinato con chi ha effettuato la segnalazione prima della pubblicazione dell'advisory pubblico. Verrà dato credito nell'advisory e in `CHANGELOG.md`, salvo richiesta di anonimato.

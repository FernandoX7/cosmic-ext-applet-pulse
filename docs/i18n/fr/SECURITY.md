# Politique de sécurité

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <strong>Français</strong> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <a href="../pt-BR/SECURITY.md">Português (Brasil)</a> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Versions prises en charge

| Version | Prise en charge |
| :--- | :--- |
| `0.1.x` | Oui |

Les correctifs de sécurité sont rétroportés sur la branche mineure actuelle et distribués via les GitHub Releases (`.deb`) et `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Architecture de sécurité & modèle de menace

Pulse est conçue dès l’origine comme une applet de télémétrie matérielle **à moindre privilège et strictement en lecture seule** pour le bureau Pop!_OS COSMIC™.

### Invariants de sécurité fondamentaux

1. **Télémétrie matérielle strictement en lecture seule (zéro écriture, zéro élévation) :**
   - Pulse lit les pseudo-systèmes de fichiers standard et non privilégiés du noyau Linux (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), la bibliothèque dynamique `libnvidia-ml.so.1` (uniquement lorsqu’un GPU est déjà actif en PCI D0, sans jamais réveiller les GPU en D3cold) et des propriétés/signaux D-Bus en lecture seule.
   - Pulse ne demande **jamais** `root`, `sudo`, d’authentification Polkit, `CAP_SYS_RAWIO` ni d’accès en écriture à `/sys` ou aux nœuds de contrôle du matériel (pas de courbes de ventilateur, de réglage de tension, d’overclocking ni d’écriture de profil d’énergie).

2. **Zéro sous-processus de télémétrie :**
   - Pulse ne lance **jamais** de shell ni d’utilitaire CLI externe (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) pour collecter la télémétrie. Toute l’analyse est implémentée en Rust à mémoire sûre, directement sur les fichiers du noyau, les FD (`pread64`), les liaisons C de NVML et des appels D-Bus `zbus 6` exclusivement Tokio.

3. **Lancement du Moniteur système borné, assaini et initié par l’utilisateur :**
   - Le seul lancement de processus externe dans Pulse est le bouton **Ouvrir le Moniteur système**, cliqué par l’utilisateur dans le pied de page de la fenêtre contextuelle (par défaut : `cosmic-monitor`, configurable via `system_monitor_command`).
   - Les chaînes de commande contenant des caractères NUL ou de saut de ligne sont refusées ; les autres sont exécutées directement via `execve` (en découpant sur les espaces ASCII pour former argv, sans invoquer de shell).
   - Sous Flatpak, le lancement passe par `flatpak-spawn --host` avec propagation du jeton d’activation XDG Wayland (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), et les processus enfants sont récupérés de manière asynchrone via `pidfd_open` de Linux + `AsyncFd` de Tokio (`epoll`), sans aucun processus zombie ni thread OS supplémentaire.

4. **Entrée de bureau à moindre privilège (zéro `X-HostWaylandDisplay`) :**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omet entièrement `X-HostWaylandDisplay`, empêchant toute évasion privilégiée vers l’affichage du compositeur Wayland.

5. **Permissions minimales du bac à sable Flatpak (imposées par la CI) :**
   - Le manifeste Flatpak (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) compile strictement hors ligne (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), installe les avis de licence dans `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` et est audité à chaque commit par `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - Pulse interdit explicitement `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` et le `--system-talk-name=org.freedesktop.UPower` inutilisé.
   - Les alertes de bureau utilisent en priorité l’interface du portail XDG sans permission (`org.freedesktop.portal.Notification`), avec repli sur `org.freedesktop.Notifications` uniquement pour les installations natives dépourvues de portail.

   **Inventaire complet des `finish-args` Flatpak (parité de 100 % avec le manifeste) :**

   | Option | Portée | Justification (strictement en lecture seule) |
   | :--- | :--- | :--- |
   | `--share=ipc` | IPC du bac à sable | Transport des surfaces en mémoire partagée Wayland (`softbuffer` / SHM) avec le compositeur. |
   | `--share=network` | Espace de noms réseau de l’hôte | Requis uniquement pour la visibilité de l’espace de noms réseau de l’hôte Linux, afin que `/proc/net/dev` expose les compteurs d’octets/paquets des NIC physiques, virtuelles et VPN de l’hôte (sans cela, bubblewrap isole le processus dans un espace de noms limité au bouclage). **Pulse n’ouvre aucun socket sortant et n’effectue aucune requête réseau, aucune analyse statistique ni aucune vérification de mise à jour.** |
   | `--socket=wayland` | Affichage | Rendu natif du panneau Wayland COSMIC et de la fenêtre contextuelle en verre dépoli (zéro repli X11). |
   | `--device=dri` | Nœud GPU | Télémétrie GPU/sysfs DRM en lecture seule et accès aux tampons Wayland (jamais `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | Configuration COSMIC | Suivi en lecture seule du thème clair/sombre/contraste élevé du bureau COSMIC, de l’accent et de la disposition du panneau. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Configuration de Pulse | Persistance limitée strictement aux propres paramètres RON `cosmic-config` v1 de Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | D-Bus de session | Intégration en direct des paramètres et du thème du bureau COSMIC. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | D-Bus de session | Sous-services en direct du démon de paramètres COSMIC. |
   | `--talk-name=org.freedesktop.Flatpak` | D-Bus de session | Lancement du Moniteur système COSMIC (`cosmic-monitor`) via `flatpak-spawn --host` sur clic de l’utilisateur. |
   | `--system-talk-name=org.freedesktop.UDisks2` | D-Bus système | Santé SMART NVMe/ATA et repli de capacité des disques en lecture seule (cache TTL de 60 s). |
   | `--system-talk-name=com.system76.PowerDaemon` | D-Bus système | Profil d’énergie actif de Pop!_OS, mode graphique commutable et seuils de charge en lecture seule. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | D-Bus système | Requêtes standard de profil d’énergie et mises à jour du signal `ActiveProfile` en lecture seule. |
   | `--system-talk-name=net.hadess.PowerProfiles` | D-Bus système | Repli en lecture seule pour les systèmes utilisant l’ancien `power-profiles-daemon`. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | D-Bus système | Métadonnées Wi-Fi actives en lecture seule (SSID, force du signal et débit négocié). |

6. **Durcissement face aux entrées non fiables :**
   - Les packs de thème RON/JSON importés sont soumis à une limite stricte de taille de `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), à une validation explicite de la version du schéma et à une analyse purement sûre, sans aucune exécution de code.
   - Les fichiers RON `cosmic-config` v1 corrompus ou tronqués se replient proprement sur des valeurs par défaut validées, sans panique.
   - La chaîne d’approvisionnement des dépendances est auditée en continu dans la CI avec `cargo-deny` (`advisories`, `licenses`, `sources`).

### Hors périmètre / limites connues de la plateforme

- Sous Flatpak, l’isolation de l’espace de noms PID de l’hôte limite l’inspection de `/proc/<pid>` et la visibilité des montages de l’hôte au bac à sable ; Pulse affiche un bandeau d’avis explicite intégré et oriente les utilisateurs vers le Moniteur système COSMIC ou le paquet `.deb` natif plutôt que de demander des échappatoires larges comme `--filesystem=host` ou `--talk-name`.
- Les valeurs de télémétrie matérielle locales (charge CPU, statistiques RAM, températures, compteurs d’octets des NIC, SSID Wi-Fi lorsque l’accès en lecture à NetworkManager est accordé) ne sont affichées que dans la session de bureau de l’utilisateur local ; Pulse n’effectue aucune télémétrie réseau, aucune analyse statistique ni aucune requête de mise à jour vers un serveur distant.

---

## Signaler une vulnérabilité

**Merci de ne pas signaler de vulnérabilités de sécurité via les GitHub Issues publiques ou les pull requests.**

Signalez les vulnérabilités présumées de manière privée à l’aide des **GitHub Security Advisories** sur le dépôt canonique :

- **URL de signalement privé :** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Dans la mesure du possible, veuillez inclure :

- La version concernée (p. ex. `v0.1.0`) et la méthode d’installation (Flatpak, `.deb` ou compilation depuis les sources).
- Une description claire de la vulnérabilité et de son impact sur la sécurité (p. ex. contournement d’une frontière de privilèges, évasion du bac à sable, injection de commande, plantage/DoS d’un analyseur, avis de sécurité sur une dépendance).
- Des étapes de reproduction minimales ou une entrée de preuve de concept (comme un pack RON/JSON malformé ou une fixture sysfs).

### Délais de réponse (SLA)

- **Accusé de réception :** sous **72 heures** après réception du signalement.
- **Tri & évaluation de la gravité :** sous **7 jours**.
- **Correctif & divulgation coordonnée :** les problèmes critiques/élevés sont traités en priorité pour une version corrective sous **14 à 30 jours**, en coordination avec la personne ayant signalé le problème avant la publication de l’avis public. Le crédit sera attribué dans l’avis et dans `CHANGELOG.md`, sauf demande d’anonymat.

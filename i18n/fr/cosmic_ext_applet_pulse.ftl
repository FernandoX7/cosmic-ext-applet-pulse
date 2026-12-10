# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 Fernando Ramirez

### Application & Shared
app-name = Pulse

common-unknown = Inconnu
common-none = Aucun
common-enabled = Activé
common-disabled = Désactivé
common-active = Actif
common-paused = En pause
common-pause = Pause
common-reset = Réinitialiser
common-apply = Appliquer
common-cancel = Annuler
common-save = Enregistrer
common-refresh = Actualiser
common-copy = Copier
common-default = Par défaut
common-custom = Personnalisé

### WCAG Contrast Ratings
contrast-aaa = AAA
contrast-aa = AA
contrast-aa-large = AA Grand
contrast-low = Faible

### Color Palettes
palette-system-native = Natif du système (accent dynamique)
palette-teal-amber = Sarcelle et ambre
palette-catppuccin-mocha = Catppuccin Mocha
palette-catppuccin-latte = Catppuccin Latte
palette-nord-frost = Nord Frost
palette-tokyo-night = Tokyo Night
palette-dracula = Dracula
palette-gruvbox = Gruvbox
palette-rose-pine = Rosé Pine
palette-solarized = Solarized
palette-thermal-heatmap = Carte thermique
palette-monochrome = Monochrome
palette-cyberpunk-neon = Néon Cyberpunk

### Top-Bar Item Categories
item-category-cpu = CPU
item-category-gpu = GPU
item-category-memory = Mémoire
item-category-fan-sensor = Ventilateur / Capteur
item-category-storage = Stockage
item-category-network = Réseau
item-category-battery = Batterie
item-category-separator = Séparateur

### Top-Bar Layout Presets
preset-minimalist = Minimaliste
preset-performance-pro = Performance Pro
preset-thermal-watcher = Suivi thermique
preset-power-bar = Barre d’énergie
preset-micro-rings-only = Micro-anneaux seuls

### Flatpak Sandbox Notice
sandbox-flatpak-headline = Isolé dans Flatpak — utilisez le Moniteur système ou le paquet `.deb` natif pour l’inspection complète des processus et montages de l’hôte
sandbox-open-system-monitor = Ouvrir le Moniteur système
sandbox-open-system-monitor-desc = Lancer le Moniteur système COSMIC sur l’hôte pour l’inspection complète des processus et montages

### Popover Shell, Header & Footer
popup-sampling-telemetry = Collecte de la télémétrie…

header-tab-overview = Aperçu
header-tab-cpu = CPU
header-tab-gpu = GPU
header-tab-fans = Capteurs
header-tab-storage = Stockage
header-tab-memory = Mémoire
header-tab-net = Rés.
header-tab-power = Énergie
header-tab-desc-selected = Onglet { $label }, sélectionné
header-tab-desc-switch = Basculer vers l’onglet { $label }

header-power-profile-performance = Performance
header-power-profile-balanced = Équilibré
header-power-profile-battery = Batterie
header-power-profile-power-saver = Économie

header-pause-name = Mettre la télémétrie en pause
header-pause-desc = Figer les mises à jour de télémétrie en direct et les graphiques dans la fenêtre
header-pause-tooltip = Mettre la télémétrie en pause
header-pause-resume-name = Reprendre la télémétrie en direct
header-pause-resume-desc = Les mises à jour de télémétrie sont figées ; activez pour reprendre le relevé en direct
header-pause-resume-tooltip = En pause — cliquer pour reprendre

header-settings-name = Paramètres
header-settings-desc = Ouvrir les paramètres de Pulse
header-settings-desc-active = Paramètres de Pulse, sélectionnés
header-settings-tooltip = Paramètres de Pulse
header-settings-tooltip-active = Paramètres (actifs)

header-close-name = Fermer Pulse
header-close-desc = Fermer la fenêtre Pulse
header-close-tooltip = Fermer la fenêtre

footer-customize-top-bar = Régler la barre
footer-customize-top-bar-desc = Ouvrir les paramètres de Pulse pour personnaliser les pastilles et préréglages de la barre supérieure
footer-system-monitor = Moniteur sys.
footer-system-monitor-desc = Lancer le Moniteur système COSMIC
footer-system-monitor-custom-desc = Lancer { $cmd }
footer-back-overview-desc = Revenir au tableau de bord Aperçu
footer-net-offline = Hors ligne
footer-net-strip-desc = Ouvrir l’onglet de détails réseau

### Top Bar & Panel Accessibility
panel-all-pills-hidden = Pulse (toutes les pastilles masquées)
panel-fallback-name = Moniteur matériel Pulse
panel-pill-desc-selected = Sélectionnée ; appuyez pour fermer la fenêtre Pulse
panel-pill-desc-open-close = Fenêtre Pulse ouverte ; appuyez pour fermer
panel-pill-desc-switch-tab = Changer d’onglet dans la fenêtre Pulse
panel-pill-desc-open = Ouvrir la fenêtre Pulse
panel-a11y-telemetry = Télémétrie { $prefix }
panel-a11y-disabled = { $prefix } désactivé
panel-pill-cpu = CPU
panel-pill-gpu = GPU
panel-pill-memory = Mémoire
panel-pill-sensor = Capteur
panel-pill-fan = Ventilateur
panel-pill-storage = Stockage
panel-pill-network = Réseau
panel-pill-battery = Batterie
panel-gpu-sleeping = Zzz

### Applet Actions & Status Notices
applet-pasted-theme-bundle = Pack de thème collé — cliquez sur Importer pour l’appliquer
applet-clipboard-empty = Le presse-papiers est vide ou indisponible
applet-copied-hex = { $hex } copié dans le presse-papiers
applet-custom-theme-name = Thème Pulse personnalisé
applet-exported-theme-bundle = Pack de thème exporté
applet-copied-theme-bundle = Pack de thème copié dans le presse-papiers
applet-imported-theme-bundle = Pack de thème importé et appliqué
applet-theme-bundle-err-too-large = La taille du pack de thème ({ $bytes } octets) dépasse le maximum de { $max } octets
applet-theme-bundle-err-schema = Version de schéma { $version } du pack de thème non prise en charge (prise en charge : { $supported })
applet-theme-bundle-err-invalid-name = Nom de pack de thème invalide : { $reason }
applet-theme-bundle-err-invalid-author = Auteur de pack de thème invalide : { $reason }
applet-theme-bundle-err-invalid-contrast = Rapport de contraste minimal invalide { $value } ; valeur finie attendue dans [1.0, 21.0]
applet-theme-bundle-err-invalid-alpha = Opacité alpha invalide pour '{ $field }' : { $value } ; valeur finie attendue dans [0.0, 1.0]
applet-theme-bundle-err-ron-encode = Échec de l’encodage du pack de thème RON : { $error }
applet-theme-bundle-err-ron-decode = Échec du décodage du pack de thème RON : { $error }
applet-theme-bundle-err-json-encode = Échec de l’encodage du pack de thème JSON : { $error }
applet-theme-bundle-err-json-decode = Échec du décodage du pack de thème JSON : { $error }
applet-sent-test-alert = Alerte de test envoyée via { $backend }
applet-sysmon-invalid-chars = La commande du moniteur système ne peut pas contenir de caractère NUL ni de saut de ligne
applet-sysmon-set = Commande du moniteur système définie sur { $command }
applet-exported-config = Configuration RON v1 complète exportée
applet-export-config-failed = Échec de l’exportation de la configuration : { $error }
applet-copied-config = Configuration RON complète copiée dans le presse-papiers
applet-reset-defaults-done = Tous les paramètres de Pulse ont été réinitialisés

### Desktop Alerts & Notifications
alerts-backend-portal = Portail XDG (org.freedesktop.portal.Notification)
alerts-backend-fdo = Notifications du bureau (org.freedesktop.Notifications)
alerts-cpu-usage-warn-title = Pulse : utilisation CPU élevée
alerts-cpu-usage-warn-body = L’utilisation du CPU a atteint { $usage } % (avertissement ≥ { $threshold } %)
alerts-cpu-usage-critical-title = Pulse : utilisation CPU critique
alerts-cpu-usage-critical-body = L’utilisation du CPU a atteint { $usage } % (critique ≥ { $threshold } %)
alerts-cpu-temp-warn-title = Pulse : température CPU élevée
alerts-cpu-temp-critical-title = Pulse : température CPU critique
alerts-cpu-temp-body = La température du boîtier CPU est de { $current } (seuil ≥ { $threshold })
alerts-gpu-usage-warn-title = Pulse : utilisation GPU élevée
alerts-gpu-usage-warn-body = L’utilisation du GPU a atteint { $usage } % (avertissement ≥ { $threshold } %)
alerts-gpu-usage-critical-title = Pulse : utilisation GPU critique
alerts-gpu-usage-critical-body = L’utilisation du GPU a atteint { $usage } % (critique ≥ { $threshold } %)
alerts-gpu-temp-warn-title = Pulse : température GPU élevée
alerts-gpu-temp-critical-title = Pulse : température GPU critique
alerts-gpu-temp-body = La température du GPU est de { $current } (seuil ≥ { $threshold })
alerts-memory-usage-warn-title = Pulse : utilisation mémoire élevée
alerts-memory-usage-warn-body = L’utilisation de la RAM a atteint { $usage } % (avertissement ≥ { $threshold } %)
alerts-memory-usage-critical-title = Pulse : utilisation mémoire critique
alerts-memory-usage-critical-body = L’utilisation de la RAM a atteint { $usage } % (critique ≥ { $threshold } %)
alerts-swap-usage-warn-title = Pulse : utilisation Swap élevée
alerts-swap-usage-warn-body = L’utilisation du Swap a atteint { $usage } % (avertissement ≥ { $threshold } %)
alerts-swap-usage-critical-title = Pulse : utilisation Swap critique
alerts-swap-usage-critical-body = L’utilisation du Swap a atteint { $usage } % (critique ≥ { $threshold } %)
alerts-disk-usage-warn-title = Pulse : occupation disque élevée
alerts-disk-usage-warn-body = Le système de fichiers { $mount } est rempli à { $usage } % (avertissement ≥ { $threshold } %)
alerts-disk-usage-critical-title = Pulse : occupation disque critique
alerts-disk-usage-critical-body = Le système de fichiers { $mount } est rempli à { $usage } % (critique ≥ { $threshold } %)
alerts-battery-low-warn-title = Pulse : batterie faible
alerts-battery-low-warn-body = Batterie { $battery } à { $percent } % restants (avertissement ≤ { $threshold } %)
alerts-battery-low-critical-title = Pulse : niveau de batterie critique
alerts-battery-low-critical-body = Batterie { $battery } à { $percent } % restants (critique ≤ { $threshold } %)
alerts-sensor-warn-title = Pulse : alerte capteur élevé — { $label }
alerts-sensor-critical-title = Pulse : alerte capteur critique — { $label }
alerts-sensor-default-title = Pulse : alerte capteur — { $label }
alerts-sensor-body = { $label } a atteint { $current } (seuil ≥ { $threshold })
alerts-test-title = Alerte de test Pulse
alerts-test-mode-enabled = activées
alerts-test-mode-preview = en aperçu
alerts-test-body = Alertes de bureau { $mode } · { $count } règle(s) active(s) · Délai { $cooldown } s
alerts-err-both-failed = Échec du portail ({ $portal }) ; échec des notifications du bureau ({ $fdo })
alerts-err-dbus-timeout = Délai dépassé lors de la connexion au D-Bus de session
alerts-err-dbus-connect = Erreur de connexion au D-Bus de session : { $error }
alerts-err-portal-timeout = Délai dépassé pour l’appel de notification du portail
alerts-err-fdo-timeout = Délai dépassé pour l’appel de notification du bureau

# === Overview Cards ===
overview-severity-warn = avertissement
overview-severity-critical = critique

## Overview: CPU Card
overview-cpu-title = CPU
overview-cpu-sampling-cores = Collecte des cœurs…
overview-cpu-fallback-model = Processeur
overview-cpu-avg-freq = moy. { $freq }
overview-cpu-load-avg = charge { $load }
overview-cpu-load-5m = 5m { $load }
overview-cpu-sampling = collecte…
overview-cpu-cores-compact = { $total } c.
overview-cpu-cores-online-compact = { $online }/{ $total } c.
overview-cpu-a11y-name = Carte de résumé CPU
overview-cpu-a11y-utilization = { $model }, utilisation { $usage }
overview-cpu-a11y-package-temp = { $temp } boîtier
overview-cpu-a11y-peak-freq = pic { $freq }
overview-cpu-a11y-cores =
    { $count ->
        [one] { $count } cœur
       *[other] { $count } cœurs
    }
overview-cpu-a11y-cores-online = { $online } sur { $total } cœurs en ligne
overview-cpu-a11y-desc = { $summary }. Ouvrir l’onglet CPU détaillé.

## Overview: GPU Card
overview-gpu-title = GPU
overview-gpu-vram = VRAM
overview-gpu-gtt = GTT
overview-gpu-tag-dgpu = dGPU
overview-gpu-status-waking = Réveil…
overview-gpu-status-sleeping-d3 = En veille (D3)
overview-gpu-software-display = Affichage logiciel
overview-gpu-wakes-on-demand = Réveil à la demande
overview-gpu-clock-bar-label = Fréquence GT
overview-gpu-status-standby = Veille
overview-gpu-status-resuming = Reprise…
overview-gpu-runtime-pm = Gestion PM
overview-gpu-no-supported = Aucun GPU pris en charge
overview-gpu-none-detected = Aucun détecté
overview-gpu-unavailable = Indisponible
overview-gpu-drm-title = GPU { $vendor }
overview-gpu-drm-title-driver = GPU { $vendor } · { $driver }
overview-gpu-igpu-card = iGPU { $card }
overview-gpu-vendor-igpu = iGPU { $vendor }
overview-gpu-companion-igpu = iGPU · { $name }
overview-gpu-max-clock-inline = max { $clock }
overview-gpu-vram-inline = VRAM { $usage }
overview-gpu-gtt-inline = GTT { $usage }
overview-gpu-footer-clocks = Fréquences
overview-gpu-footer-clock-range = Plage fréq.
overview-gpu-footer-max-clock = Fréq. max
overview-gpu-footer-driver = Pilote
overview-gpu-a11y-name = Carte de résumé GPU
overview-gpu-a11y-name-named = Résumé GPU : { $name }
overview-gpu-a11y-none = Aucun GPU pris en charge détecté. Ouvrir l’onglet GPU.
overview-gpu-a11y-active-nvidia = { $name } actif à { $usage }, { $temp }, { $power }, VRAM { $vram }. Ouvrir l’onglet GPU.
overview-gpu-a11y-active-nvidia-hybrid = { $name } actif à { $usage }, { $temp }, { $power }, VRAM { $vram } ; { $companion } { $companion_status }. Ouvrir l’onglet GPU.
overview-gpu-a11y-state-waking-d3 = en réveil depuis D3
overview-gpu-a11y-state-sleeping-d3 = en veille dans D3
overview-gpu-a11y-dormant = { $name } { $state }. Ouvrir l’onglet GPU.
overview-gpu-a11y-dormant-hybrid = { $name } { $state } ; { $igpu } à { $value }. Ouvrir l’onglet GPU.
overview-gpu-a11y-dormant-hybrid-detail = { $name } { $state } ; { $igpu } à { $value }, { $detail }. Ouvrir l’onglet GPU.
overview-gpu-a11y-active-drm = { $name } actif à { $value }
overview-gpu-a11y-memory = { $label } { $usage }
overview-gpu-a11y-open-tab = { $summary }. Ouvrir l’onglet GPU.

## Overview: Memory Card
overview-memory-title = Mémoire
overview-memory-zram = ZRAM
overview-memory-zswap = Zswap
overview-memory-swap = Swap
overview-memory-swapfile = Fich. Swap
overview-memory-swap-partition = Part. Swap
overview-memory-disk-swap = Swap disque
overview-memory-legend-active = Utilisée
overview-memory-legend-cache = Cache
overview-memory-legend-free = Libre
overview-memory-status-off = Inactif
overview-memory-status-idle = Au repos
overview-memory-status-no-swap = Sans Swap
overview-memory-status-zram-only = ZRAM seul
overview-memory-status-high = Élevée
overview-memory-status-crit = Crit.
overview-memory-a11y-name = Carte de résumé Mémoire
overview-memory-a11y-sampling = Collecte de la télémétrie mémoire. Ouvrir l’onglet Mémoire détaillé.
overview-memory-a11y-ram = RAM { $percent }, { $used_of_total } active, { $cache } en cache, { $free } libre.
overview-memory-a11y-zram-compressed = ZRAM { $orig } ({ $compr } compressé, { $ratio }).
overview-memory-a11y-zram = ZRAM { $orig } ({ $ratio }).
overview-memory-a11y-zram-idle = ZRAM au repos.
overview-memory-a11y-no-swap = Aucun Swap configuré.
overview-memory-a11y-zram-only = ZRAM seul, aucun Swap disque.
overview-memory-a11y-disk-swap-idle = { $label } au repos ({ $total }).
overview-memory-a11y-disk-swap-used = { $label } { $usage }.
overview-memory-a11y-open-tab = Ouvrir l’onglet Mémoire détaillé.

## Overview: Storage Card
overview-storage-title = Stockage
overview-storage-flatpak-sandbox-note = Capacité des montages hôtes masquée dans le bac à sable Flatpak
overview-storage-mounts-unavailable-note = Capacités des systèmes de fichiers montés indisponibles
overview-storage-smart-ok = SMART OK
overview-storage-smart-warn = SMART AVERT.
overview-storage-read-only-badge = LS
overview-storage-wear = Usure { $percent } %
overview-storage-fallback-drive = Disque
overview-storage-empty = Aucun périphérique de stockage ou montage détecté
overview-storage-empty-flatpak = Aucun lecteur UDisks2 ou périphérique bloc détecté
overview-storage-more-mounts =
    { $count ->
        [one] +{ $count } autre montage dans l’onglet Stockage
       *[other] +{ $count } autres montages dans l’onglet Stockage
    }
overview-storage-a11y-name = Stockage
overview-storage-a11y-io = E/S cumulées { $read } { $write }.
overview-storage-a11y-mounts-peak =
    { $count ->
        [one] { $count } système de fichiers monté, maximum { $percent } sur { $mount }.
       *[other] { $count } systèmes de fichiers montés, maximum { $percent } sur { $mount }.
    }
overview-storage-a11y-udisks-drives =
    { $count ->
        [one] { $count } disque via UDisks2.
       *[other] { $count } disques via UDisks2.
    }
overview-storage-a11y-note = { $note }.
overview-storage-a11y-warn = Seuil d’avertissement actif.
overview-storage-a11y-critical = Alerte de stockage critique active.
overview-storage-a11y-open-tab = Ouvrir l’onglet Stockage.

## Overview: Fans & Thermals Card
overview-fans-title = Ventil. & temp.
overview-fans-badge-crit = Crit.
overview-fans-badge-warn = Avert.
overview-fans-unit-rpm = RPM
overview-fans-passive-no-fans = Aucun capteur de ventilateur
overview-fans-vm-empty-title = Aucun capteur thermique ou ventilateur
overview-fans-vm-empty-sub = Capteurs matériels indisponibles
overview-fans-all-hidden = Tous les ventilateurs masqués
overview-fans-overflow = +{ $count } autre(s) · max { $max_rpm } RPM
overview-fans-no-board-thermals = Aucune sonde de carte mère
overview-fans-thermals-hidden = Températures masquées
overview-fans-fallback-fan = Ventilateur { $number }
overview-fans-thermal-ddr5 = DDR5
overview-fans-thermal-dimm = DIMM
overview-fans-thermal-nvme = NVMe
overview-fans-thermal-nvme-indexed = NVMe { $index }
overview-fans-thermal-wifi = Wi-Fi
overview-fans-thermal-pch = PCH
overview-fans-thermal-acpi = ACPI
overview-fans-thermal-ec = EC
overview-fans-thermal-board = Carte mère
overview-fans-thermal-battery = Batterie
overview-fans-thermal-group-count = { $label } ×{ $count }
overview-fans-a11y-name = Carte de résumé Ventilateurs et températures
overview-fans-a11y-passive = Refroidissement passif, aucun ventilateur détecté
overview-fans-a11y-all-hidden = Tous les ventilateurs détectés sont masqués
overview-fans-a11y-fan-item = { $label } { $rpm } RPM
overview-fans-a11y-fan-overflow = +{ $count } autre(s) (max { $max_rpm } RPM)
overview-fans-a11y-fans-list = Ventilateurs : { $items }
overview-fans-a11y-thermal-item = { $label } { $temp }
overview-fans-a11y-thermal-item-warn = { $label } { $temp } avertissement
overview-fans-a11y-thermal-item-critical = { $label } { $temp } critique
overview-fans-a11y-thermals-list = Températures : { $items }
overview-fans-a11y-open-tab = Ouvrir l’onglet détaillé Ventilateurs et capteurs
overview-fans-a11y-open-tab-warn = Seuil thermique d’avertissement dépassé ; ouvrir l’onglet Ventilateurs et capteurs
overview-fans-a11y-open-tab-critical = Seuil thermique critique dépassé ; ouvrir l’onglet Ventilateurs et capteurs

# === Diagnostic Tabs (Network, Power, Sensors, Storage) ===

### Network Tab
tab-net-section-network = Réseau
tab-net-empty-no-interfaces-title = Aucune interface réseau
tab-net-empty-no-interfaces-subtitle = Aucune interface réseau n’a été détectée sur cet hôte.
tab-net-empty-filtered-title = Toutes les interfaces sont masquées
tab-net-empty-filtered-both = { $virtual_count } virtuelle(s) et { $vpn_count } VPN masquées. Utilisez les boutons de filtre ci-dessus pour les afficher.
tab-net-empty-filtered-virtual = { $count ->
    [one] { $count } interface virtuelle/conteneur est masquée. Activez le filtre Virtuel ci-dessus pour l’afficher.
   *[other] { $count } interfaces virtuelles/conteneurs sont masquées. Activez le filtre Virtuel ci-dessus pour les afficher.
}
tab-net-empty-filtered-vpn = { $count ->
    [one] { $count } interface VPN est masquée. Activez le filtre VPN ci-dessus pour l’afficher.
   *[other] { $count } interfaces VPN sont masquées. Activez le filtre VPN ci-dessus pour les afficher.
}
tab-net-empty-filtered-generic = Toutes les interfaces sont actuellement masquées par les filtres actifs.
tab-net-link-up = Actif
tab-net-link-lower-layer-down = Sans porteuse
tab-net-link-dormant = En veille
tab-net-link-down = Inactif
tab-net-link-unknown = Inconnu
tab-net-kind-ethernet = Ethernet
tab-net-kind-wifi = Wi-Fi
tab-net-kind-vpn = VPN
tab-net-kind-bridge = Pont
tab-net-kind-virtual = Virtuel
tab-net-kind-loopback = Bouclage
tab-net-kind-other = Autre
tab-net-summary-primary = Principale : { $name }
tab-net-summary-physical-up = { $active }/{ $total } phys. actives
tab-net-summary-no-physical = Aucune interface physique
tab-net-summary-phys-count = { $count } phys.
tab-net-summary-vpn-count = { $count } VPN
tab-net-summary-virtual-count = { $count } virt.
tab-net-filter-virtual-count = Virtuel ({ $count })
tab-net-filter-virtual-hidden = Virtuel ({ $count } masq.)
tab-net-filter-virtual-a11y-empty = Afficher ou masquer les interfaces virtuelles et de conteneurs (0 détectée)
tab-net-filter-virtual-a11y-hide = { $count ->
    [one] Masquer { $count } interface virtuelle ou de conteneur (lo, docker, ponts, veth)
   *[other] Masquer { $count } interfaces virtuelles et de conteneurs (lo, docker, ponts, veth)
}
tab-net-filter-virtual-a11y-show = { $count ->
    [one] Afficher { $count } interface virtuelle ou de conteneur masquée (lo, docker, ponts, veth)
   *[other] Afficher { $count } interfaces virtuelles et de conteneurs masquées (lo, docker, ponts, veth)
}
tab-net-filter-vpn-count = VPN ({ $count })
tab-net-filter-vpn-hidden = VPN ({ $count } masq.)
tab-net-filter-vpn-a11y-empty = Afficher ou masquer les interfaces VPN et tunnels Tailscale (0 détectée)
tab-net-filter-vpn-a11y-hide = { $count ->
    [one] Masquer { $count } interface VPN et tunnel Tailscale
   *[other] Masquer { $count } interfaces VPN et tunnels Tailscale
}
tab-net-filter-vpn-a11y-show = { $count ->
    [one] Afficher { $count } interface VPN et tunnel Tailscale masquée
   *[other] Afficher { $count } interfaces VPN et tunnels Tailscale masquées
}
tab-net-sparkline-max = max { $ceiling }
tab-net-label-session = Session
tab-net-label-since-boot = Depuis le démarrage
tab-net-errors-and-drops = Erreurs / Pertes
tab-net-errors = Erreurs
tab-net-drops = Pertes
tab-net-errors-drops-summary = Err. ↓{ $rx_err } ↑{ $tx_err } · Pert. ↓{ $rx_drop } ↑{ $tx_drop }
tab-net-wifi-disconnected = Déconnecté
tab-net-wifi-hidden = Réseau masqué

### Power Tab
tab-power-desktop-empty-title = Alimentation fixe · Aucune batterie détectée
tab-power-desktop-empty-online = Sur secteur — alimentation externe active. Le profil d’énergie et l’état graphique s’affichent ci-dessous.
tab-power-desktop-empty-on-battery = Secteur débranché signalé sans batterie présente détectée. Le profil d’énergie et l’état graphique s’affichent ci-dessous.
tab-power-desktop-empty-unknown = Secteur inconnu — aucune batterie système détectée. Le profil d’énergie et l’état graphique s’affichent ci-dessous.
tab-power-ac-online = Sur secteur
tab-power-ac-on-battery = Sur batterie
tab-power-ac-unknown = Secteur inconnu
tab-power-battery-numbered = Batterie { $index }
tab-power-battery-named = Batterie · { $name }
tab-power-status-charging = En charge
tab-power-status-discharging = En décharge
tab-power-status-full = Pleine
tab-power-status-not-charging = Ne charge pas
tab-power-status-unknown = Inconnu
tab-power-alert-critical = Niveau de batterie critique (≤ { $percent } %)
tab-power-alert-critical-charging = Niveau de batterie critique (≤ { $percent } %) · En charge
tab-power-alert-low = Avertissement batterie faible (≤ { $percent } %)
tab-power-alert-low-charging = Avertissement batterie faible (≤ { $percent } %) · En charge
tab-power-duration-under-min = <1 min
tab-power-duration-over-99h = 99 h+
tab-power-duration-hours-mins = { $hours } h { $mins } min
tab-power-duration-mins = { $mins } min
tab-power-eta-remaining = Reste { $duration }
tab-power-eta-until-full = { $duration } avant charge complète
tab-power-eta-fully-charged = Complètement chargée
tab-power-eta-not-charging-ac = Ne charge pas (sur secteur)
tab-power-label-voltage-current = Tension / Courant
tab-power-label-stored-full = Stocké / Plein
tab-power-label-design-capacity = Capacité nominale
tab-power-label-battery-health = Santé de la batterie
tab-power-label-cycle-count = Nombre de cycles
tab-power-label-charge-thresholds = Seuils de charge
tab-power-unavailable = Indisponible
tab-power-cycles-not-reported = Non signalé
tab-power-cycles-not-reported-zero = Non signalé (0)
tab-power-cycles-count = { $count ->
    [one] { $count } cycle
   *[other] { $count } cycles
}
tab-power-thresholds-start-stop = Début { $start } % · Arrêt { $stop } %
tab-power-thresholds-start-only = Début { $start } %
tab-power-thresholds-stop-only = Arrêt { $stop } %
tab-power-thresholds-unsupported = Par défaut / Non pris en charge
tab-power-section-system-power = Énergie système et graphismes
tab-power-badge-read-only = Lecture seule
tab-power-label-power-profile = Profil d’énergie
tab-power-label-cpu-governor = Gouverneur CPU
tab-power-label-cpu-epp = Préférence énergétique
tab-power-label-gpu-power = Consommation GPU
tab-power-label-graphics-mode = Mode graphique
tab-power-label-discrete-gpu = GPU dédié
tab-power-profile-performance = Performance
tab-power-profile-balanced = Équilibré
tab-power-profile-battery = Batterie
tab-power-profile-power-saver = Économie d’énergie
tab-power-gfx-integrated = Intégré
tab-power-gfx-hybrid = Hybride
tab-power-gfx-nvidia = NVIDIA
tab-power-gfx-compute = Calcul
tab-power-dgpu-powered-off = Éteint
tab-power-dgpu-active = Actif
tab-power-dgpu-suspended-d3cold = Suspendu (D3cold)
tab-power-dgpu-transitioning = En transition
tab-power-dgpu-none-detected = Aucun détecté
tab-power-dgpu-nvidia-fallback = GPU NVIDIA · { $bdf }
tab-power-dgpu-vendor-fallback = GPU { $vendor } · { $id }

### Sensors Tab
tab-sensors-empty-no-sensors-title = Aucun capteur matériel
tab-sensors-empty-no-sensors-subtitle = Aucun canal lisible de ventilateur ou de capteur Linux hwmon n’a été détecté sur ce système.
tab-sensors-empty-all-hidden-title = Tous les capteurs sont masqués
tab-sensors-empty-all-hidden-subtitle = { $count ->
    [one] { $count } capteur hwmon détecté est actuellement masqué dans votre configuration.
   *[other] Les { $count } capteurs hwmon détectés sont actuellement masqués dans votre configuration.
}
tab-sensors-hidden-count = { $count ->
    [one] { $count } capteur masqué par la configuration
   *[other] { $count } capteurs masqués par la configuration
}
tab-sensors-section-fans = Ventilateurs
tab-sensors-fans-count = { $count ->
    [one] { $count } ventilateur
   *[other] { $count } ventilateurs
}
tab-sensors-fan-numbered = Ventilateur { $index }
tab-sensors-fan-pwm = PWM { $percent } %
tab-sensors-fan-max = max { $rpm }
tab-sensors-fan-target = cible { $rpm } RPM
tab-sensors-fan-tachometer = Tachymètre
tab-sensors-chip-sensor-count = { $count ->
    [one] { $count } capteur
   *[other] { $count } capteurs
}
tab-sensors-badge-crit = Crit.
tab-sensors-badge-warn = Avert.
tab-sensors-badge-fault = Défaut
tab-sensors-pin = Épingler
tab-sensors-pinned = Épinglé
tab-sensors-pin-a11y = Épingler { $label } à la barre supérieure
tab-sensors-unpin-a11y = Désépingler { $label } de la barre supérieure
tab-sensors-tag-fan = Ventil.
tab-sensors-tag-cpu = CPU
tab-sensors-tag-gpu = GPU
tab-sensors-tag-ddr5 = DDR5
tab-sensors-tag-ram = RAM
tab-sensors-tag-nvme = NVMe
tab-sensors-tag-drive = Disque
tab-sensors-tag-wifi = Wi-Fi
tab-sensors-tag-nic = NIC
tab-sensors-tag-acpi = ACPI
tab-sensors-tag-board = Carte mère
tab-sensors-tag-usbc = USB-C
tab-sensors-tag-power = Énergie
tab-sensors-fault-reported = Défaut de capteur signalé
tab-sensors-bound-min = min { $value }
tab-sensors-bound-max = max { $value }
tab-sensors-bound-crit = crit. { $value }
tab-sensors-bound-range = plage { $min }–{ $max }

### Storage Tab
tab-storage-flatpak-mounts-detail = Les montages de systèmes de fichiers de l’hôte sont masqués dans le bac à sable Flatpak ; affichage des diagnostics UDisks2.
tab-storage-empty-title = Aucun périphérique de stockage
tab-storage-empty-subtitle = Aucun périphérique bloc ni système de fichiers monté détecté.
tab-storage-section-smart = Diagnostics SMART
tab-storage-smart-empty = Télémétrie SMART UDisks2 indisponible ou en attente de la première analyse
tab-storage-smart-virtual-note = Les diagnostics SMART ne sont pas disponibles sur les disques virtuels.
tab-storage-smart-refreshing-msg = Interrogation des diagnostics SMART UDisks2…
tab-storage-refreshing = Actualisation…
tab-storage-refresh-a11y = Forcer une actualisation immédiate en lecture seule des diagnostics SMART UDisks2
tab-storage-smart-badge-ok = SMART OK
tab-storage-smart-badge-warn = SMART AVERT.
tab-storage-smart-badge-na = SMART N/D
tab-storage-smart-warning = Avertissement : { $details }
tab-storage-smart-no-counters = Aucun compteur SMART détaillé signalé
tab-storage-drive-fallback = Disque
tab-storage-tag-nvme = NVMe
tab-storage-tag-ata = ATA
tab-storage-tag-ssd = SSD
tab-storage-tag-hdd = HDD
tab-storage-tag-dm = DM
tab-storage-tag-virt = Virt
tab-storage-metric-temp = Temp.
tab-storage-metric-wear = Usure
tab-storage-metric-avail-spare = Réserve disp.
tab-storage-metric-data-written = Données écrites
tab-storage-metric-power-on = Heures sous tension
tab-storage-metric-media-errors = Erreurs média
tab-storage-metric-data-read = Données lues
tab-storage-metric-unsafe-off = Arrêts brusques
tab-storage-metric-power-cycles = Cycles d’alim.
tab-storage-metric-bad-sectors = Secteurs défect.
tab-storage-smart-cache-ttl = Cache { $ttl } s
tab-storage-smart-cache-secs-ago = Cache { $ttl } s · il y a { $age } s
tab-storage-smart-cache-mins-ago = Cache { $ttl } s · il y a { $age } min
tab-storage-smart-cache-hours-ago = Cache { $ttl } s · il y a { $age } h
tab-storage-power-on-hours = { $hours } h
tab-storage-section-block-io = E/S de bloc
tab-storage-io-read-rate = L: { $rate }
tab-storage-io-write-rate = É: { $rate }
tab-storage-io-busy = { $percent } occupé
tab-storage-section-mounts = Systèmes de fichiers montés
tab-storage-mounts-count = { $count ->
    [one] { $count } volume
   *[other] { $count } volumes
}
tab-storage-mounts-empty = Aucun système de fichiers local monté signalé.
tab-storage-badge-ro = LS
tab-storage-mount-free = { $size } libre

# === Diagnostic Tabs (Common, CPU, GPU, Memory) ===

### Tabs Shared Controls
tabs-history-range-60s = 60 s
tabs-history-range-5m = 5 m
tabs-history-range-60s-desc = Afficher l’historique de télémétrie sur 60 secondes
tabs-history-range-5m-desc = Afficher l’historique de télémétrie sous-échantillonné sur 5 minutes

### CPU Tab
tab-cpu-title = CPU
tab-cpu-default-model = Processeur
tab-cpu-freq-max = Max
tab-cpu-freq-avg = Moy.
tab-cpu-core-count =
    { $count ->
        [one] { $count } cœur
       *[other] { $count } cœurs
    }
tab-cpu-cores-online = { $online }/{ $total } en ligne
tab-cpu-history-sampling = Collecte de l’historique…
tab-cpu-history-60s = Historique 60 s · 0–100 %
tab-cpu-history-5m-downsampled = Historique 5 m (sous-échantillonné) · 0–100 %
tab-cpu-history-5m-warming-up = Historique 5 m (initialisation) · 0–100 %
tab-cpu-breakdown-user = Util.
tab-cpu-breakdown-sys = Syst.
tab-cpu-breakdown-iowait = Att. E/S
tab-cpu-breakdown-irq = IRQ
tab-cpu-breakdown-steal = Steal
tab-cpu-section-scheduler = Système et ordonnanceur
tab-cpu-label-governor = Gouverneur
tab-cpu-label-scaling-driver = Pilote de fréquence
tab-cpu-label-epp = Préf. énergie/perf.
tab-cpu-label-load-avg = Charge moy. (1m / 5m / 15m)
tab-cpu-label-scheduler-entities = Entités d’ordonnancement
tab-cpu-scheduler-entities-value = { $runnable } exécutable(s) / { $total } total
tab-cpu-label-tasks = Tâches (Actives / Bloquées)
tab-cpu-tasks-value = { $running } active(s) / { $blocked } bloquée(s)
tab-cpu-label-context-switches = Changements de contexte
tab-cpu-label-interrupts = Interruptions
tab-cpu-section-per-core = Utilisation par cœur
tab-cpu-sampling-per-core = Collecte de la télémétrie par cœur…
tab-cpu-core-offline = hors ligne
tab-cpu-core-temps-title = Températures des cœurs / puce
tab-cpu-core-temps-peak = Températures des cœurs / puce · pic { $peak }
tab-cpu-core-temps-unavailable = Capteurs thermiques par cœur indisponibles (--)
tab-cpu-core-temps-unavailable-pkg = Capteurs thermiques par cœur indisponibles · Boîtier { $temp }
tab-cpu-per-core-summary-sensors =
    { $count ->
        [one] { $cores } · { $count } capteur
       *[other] { $cores } · { $count } capteurs
    }
tab-cpu-per-core-summary-pkg = { $cores } · Boîtier { $temp }
tab-cpu-section-top-processes = Principaux processus CPU
tab-cpu-sampling-processes = Collecte des processus hôtes actifs…
tab-cpu-top-count = Top { $count }
tab-cpu-col-process = Processus
tab-cpu-col-pid-threads-state = PID · Thr. · État
tab-cpu-col-cpu = CPU
tab-cpu-process-unknown = <inconnu>
tab-cpu-process-meta = PID { $pid } · { $threads } thr. · { $state }
tab-cpu-flatpak-process-detail = La liste des processus de l’hôte est isolée dans Flatpak.

### GPU Tab
tab-gpu-empty-title = Aucun GPU détecté
tab-gpu-empty-subtitle = Aucun adaptateur graphique NVIDIA NVML ou Linux DRM n’a été détecté sur ce système.
tab-gpu-pill-state-d3 = D3
tab-gpu-pill-state-waking = Réveil
tab-gpu-pill-with-state = { $name } · { $state }
tab-gpu-state-active = actif
tab-gpu-state-sleeping-d3 = en veille dans D3
tab-gpu-state-waking-d3 = en réveil depuis D3
tab-gpu-selector-selected-desc = { $name } ({ $state }), sélectionné
tab-gpu-selector-select-desc = Sélectionner { $name } ({ $state })
tab-gpu-hero-core = Cœur
tab-gpu-hero-busy = Charge
tab-gpu-hero-clock = Fréq.
tab-gpu-hero-state = État
tab-gpu-mem-util-inline = Mém. { $percent }
tab-gpu-badge-throttled = Bridé
tab-gpu-subtitle-driver = Pilote { $version }
tab-gpu-subtitle-pci = PCI { $bdf }
tab-gpu-section-vram = VRAM
tab-gpu-vram-used = Utilisée
tab-gpu-vram-free = Libre
tab-gpu-vram-total = Totale
tab-gpu-label-memory-controller = Contrôleur mémoire
tab-gpu-label-gtt-memory = Mémoire GTT
tab-gpu-section-power-cooling = Énergie et refroidissement
tab-gpu-power-pending-after-wake = Consommation en attente ou filtrée après le réveil.
tab-gpu-label-power-draw = Consommation
tab-gpu-label-power-limit = Limite de puissance
tab-gpu-label-die-temp = Température de puce
tab-gpu-label-hotspot-temp = Température point chaud
tab-gpu-label-memory-temp = Température mémoire
tab-gpu-label-fan-speed = Vitesse du ventilateur
tab-gpu-section-clocks-pcie-media = Fréquences, PCIe et média
tab-gpu-label-graphics-clock = Fréquence graphique
tab-gpu-label-memory-clock = Fréquence mémoire
tab-gpu-label-sm-clock = Fréquence SM
tab-gpu-label-pcie-tx = PCIe TX
tab-gpu-label-pcie-rx = PCIe RX
tab-gpu-label-encoder-nvenc = Encodeur (NVENC)
tab-gpu-label-decoder-nvdec = Décodeur (NVDEC)
tab-gpu-section-clocks-device = Fréquences et périphérique
tab-gpu-label-actual-clock = Fréquence réelle
tab-gpu-label-current-clock = Fréquence actuelle
tab-gpu-label-min-max-clock = Fréquence min / max
tab-gpu-label-min-clock = Fréquence min
tab-gpu-label-max-clock = Fréquence max
tab-gpu-gt0-render = GT0 (Rendu)
tab-gpu-gt1-media = GT1 (Média)
tab-gpu-gt-generic = GT{ $index }
tab-gpu-label-temperature = Température
tab-gpu-label-vendor = Fabricant
tab-gpu-label-driver = Pilote
tab-gpu-label-drm-card = Carte DRM
tab-gpu-label-pci-address = Adresse PCI
tab-gpu-label-gpu = GPU
tab-gpu-label-vram-capacity = Capacité VRAM
tab-gpu-label-rtd3-guard = Protection veille RTD3
tab-gpu-label-runtime-pm = Gestion PM
tab-gpu-pm-transitioning = En transition
tab-gpu-pm-suspended-d3 = Suspendu (D3)
tab-gpu-status-waking = Réveil…
tab-gpu-status-sleeping-d3 = En veille (D3)
tab-gpu-status-standby = Veille
tab-gpu-status-code-transitioning = D3 → D0
tab-gpu-status-code-d3cold = D3cold
tab-gpu-nvidia-waking-note = Le GPU est en transition entre D0 et D3 ; aucune requête NVML n’est émise tant que l’état d’alimentation ne s’est pas stabilisé afin de préserver la batterie et éviter les blocages au réveil.
tab-gpu-nvidia-d3-note = Aucune requête NVML n’est effectuée lorsque ce GPU est suspendu en D3cold, préservant ainsi la batterie sans réveiller le GPU dédié.
tab-gpu-drm-waking-note = Le GPU change d’état d’alimentation ; les lectures DRM de fréquence et sysfs hwmon sont suspendues jusqu’à stabilisation du périphérique.
tab-gpu-drm-d3-note = Aucune lecture DRM de fréquence ni sysfs hwmon n’est effectuée pendant la veille D3cold afin de préserver la batterie sans réveiller le GPU.
tab-gpu-section-fdinfo = Utilisation des moteurs (fdinfo)
tab-gpu-fdinfo-on = fdinfo : Activé
tab-gpu-fdinfo-off = fdinfo : Désactivé
tab-gpu-fdinfo-disable-desc = Désactiver le profilage optionnel des moteurs GPU via /proc/<pid>/fdinfo du même UID
tab-gpu-fdinfo-enable-desc = Activer le profilage optionnel des moteurs GPU via /proc/<pid>/fdinfo du même UID lorsque l’onglet GPU est ouvert
tab-gpu-fdinfo-disabled-note = Option désactivée. L’activation de fdinfo analyse /proc/<pid>/fdinfo du même UID UNIQUEMENT lorsque l’onglet GPU est ouvert afin d’afficher l’utilisation par moteur (Rendu, Vidéo, Calcul, Copie).
tab-gpu-fdinfo-idle = Au repos / aucun client DRM actif
tab-gpu-flatpak-fdinfo-detail = L’inspection fdinfo inter-processus du GPU est isolée dans Flatpak.
tab-gpu-throttle-hw-thermal = Thermique mat.
tab-gpu-throttle-power-brake = Frein puissance
tab-gpu-throttle-hw-slowdown = Ralentiss. mat.
tab-gpu-throttle-sw-thermal = Thermique log.
tab-gpu-throttle-power-cap = Limite puiss.
tab-gpu-throttle-sync-boost = Sync Boost
tab-gpu-throttle-app-clocks = Fréq. appli.
tab-gpu-throttle-display-clock = Fréq. affich.
tab-gpu-throttle-flags = Drapeaux 0x{ $hex }
tab-gpu-nvidia-default-title = GPU NVIDIA
tab-gpu-pill-nvidia-dgpu = dGPU NVIDIA
tab-gpu-drm-title-intel-igpu = GPU intégré Intel
tab-gpu-drm-title-intel = Graphiques Intel
tab-gpu-drm-title-amd-dgpu = dGPU AMD Radeon
tab-gpu-drm-title-amd = Graphiques AMD
tab-gpu-drm-title-amd-apu = Graphiques AMD Radeon
tab-gpu-drm-title-nvidia = GPU DRM NVIDIA
tab-gpu-drm-title-generic = Graphiques DRM
tab-gpu-drm-title-driver = GPU DRM ({ $driver })
tab-gpu-pill-intel-igpu = iGPU Intel
tab-gpu-pill-intel-dgpu = dGPU Intel
tab-gpu-pill-amd-dgpu = dGPU AMD
tab-gpu-pill-amd-igpu = iGPU AMD
tab-gpu-pill-amd = GPU AMD
tab-gpu-pill-nvidia-drm = NVIDIA DRM
tab-gpu-pill-drm-generic = GPU DRM
tab-gpu-engine-render = Rendu
tab-gpu-engine-graphics = Graphismes
tab-gpu-engine-compute = Calcul
tab-gpu-engine-video = Vidéo
tab-gpu-engine-video-enhance = Amélioration vidéo
tab-gpu-engine-copy = Copie
tab-gpu-engine-dma-copy = Copie DMA
tab-gpu-engine-encode = Encodage
tab-gpu-engine-decode = Décodage
tab-gpu-engine-jpeg = JPEG
tab-gpu-engine-video-vcn = Vidéo (VCN)
tab-gpu-engine-video-uvd = Vidéo (UVD)
tab-gpu-engine-encode-vce = Encodage (VCE)
tab-gpu-engine-generic = Moteur

### Memory Tab
tab-memory-title = Mémoire
tab-memory-status-high = Élevée
tab-memory-status-critical = Critique
tab-memory-status-idle = Au repos
tab-memory-legend-used = Utilisée
tab-memory-legend-cache = Cache
tab-memory-legend-free = Libre
tab-memory-label-active = Active
tab-memory-label-inactive = Inactive
tab-memory-label-cached = En cache
tab-memory-label-buffers = Tampons
tab-memory-label-available = Disponible
tab-memory-label-usable-total = Utilisable / Totale
tab-memory-label-slab = Slab
tab-memory-label-zswap = Zswap
tab-memory-label-shared = Partagée
tab-memory-label-dirty = Modifiée (Dirty)
tab-memory-slab-with-recl = { $total } ({ $recl } récup.)
tab-memory-slab-recl-only = { $recl } récup.
tab-memory-dirty-with-wb = { $dirty } ({ $wb } écrit.)
tab-memory-section-history = Historique RAM
tab-memory-history-peak = Pic { $percent }
tab-memory-sampling-history = Collecte de l’historique RAM…
tab-memory-section-zram = Compression ZRAM
tab-memory-zram-device-count =
    { $count ->
        [one] { $count } périphérique
       *[other] { $count } périphériques
    }
tab-memory-zram-disksize = Taille disque
tab-memory-zram-priority = Priorité
tab-memory-zram-uncompressed = Non compressé
tab-memory-zram-compressed = Compressé
tab-memory-zram-allocator = Allocateur
tab-memory-zram-ram-saved = RAM économisée
tab-memory-zram-not-configured = ZRAM : non configuré
tab-memory-section-swap-and-zram = Swap et ZRAM
tab-memory-section-disk-swap = Swap disque
tab-memory-swap-total = Swap total
tab-memory-swap-legend-zram = ZRAM
tab-memory-swap-legend-disk = Disque
tab-memory-swap-not-configured = Non configuré
tab-memory-swap-zram-only = ZRAM seul
tab-memory-swap-empty-none = Aucun périphérique de Swap disque ou ZRAM n’est configuré sur cet hôte.
tab-memory-swap-empty-disk = Aucun fichier ou partition de Swap disque configuré.
tab-memory-swap-priority-value = prio { $priority }
tab-memory-system-swap = Swap système
tab-memory-swap-kind-file = Fichier
tab-memory-swap-kind-partition = Partition
tab-memory-swap-kind-zram = ZRAM
tab-memory-swap-kind-other = Swap
tab-memory-section-top-processes = Principaux processus mémoire
tab-memory-processes-col-rss-ram = RSS / RAM
tab-memory-sampling-processes = Collecte de la mémoire des processus…
tab-memory-process-unknown = [inconnu]
tab-memory-process-meta-pid = PID { $pid }
tab-memory-process-meta-pss = PID { $pid } · PSS { $pss }
tab-memory-flatpak-process-detail = La liste mémoire des processus hôtes est isolée dans Flatpak.

# === Settings & Color Studio ===

### Settings Studio Shell
settings-tab-top-bar = Barre
settings-tab-colors = Couleurs
settings-tab-sensors = Capteurs
settings-tab-alerts = Alertes
settings-tab-general = Général
settings-tab-top-bar-desc = Personnaliser les pastilles de la barre supérieure, les préréglages et le comportement au clic
settings-tab-colors-desc = Personnaliser les palettes, les couleurs RGBA par module et le contraste WCAG
settings-tab-sensors-desc = Configurer les alias de capteurs hwmon, les capteurs masqués, les interfaces réseau et les sondes GPU
settings-tab-alerts-desc = Configurer les alertes de seuil et les notifications du bureau
settings-tab-general-desc = Configurer les intervalles de relevé, les unités, la commande du moniteur système et la sauvegarde
settings-tab-selected-desc = Section de paramètres { $section }, sélectionnée
settings-seconds-short = { $value } s

### Color & Hex Studio Widget
color-studio-default-theme-name = Thème Pulse personnalisé
color-studio-element-icon = Icône
color-studio-element-primary-text = Texte principal
color-studio-element-secondary-text = Texte secondaire
color-studio-element-graph-stroke = Trait du graphe / anneau
color-studio-element-graph-fill = Remplissage graphe + opacité
color-studio-element-pill-bg = Fond de pastille
color-studio-element-pill-border = Bordure de pastille
color-studio-element-warn = Seuil d’avertissement
color-studio-element-critical = Seuil critique
color-studio-element-short-icon = Icône
color-studio-element-short-primary-text = Texte princ.
color-studio-element-short-secondary-text = Texte sec.
color-studio-element-short-graph-stroke = Trait graphe
color-studio-element-short-graph-fill = Rempl. graphe
color-studio-element-short-pill-bg = Fond past.
color-studio-element-short-pill-border = Bord. past.
color-studio-element-short-warn = Avert.
color-studio-element-short-critical = Critique
color-studio-target-global = Global · { $element }
color-studio-target-module = { $module } · { $element }
color-studio-module-cpu = CPU
color-studio-module-gpu = GPU
color-studio-module-memory = Mémoire
color-studio-module-thermal = Thermique
color-studio-module-fan = Ventilateur
color-studio-module-storage = Stockage
color-studio-module-network = Réseau
color-studio-module-battery = Batterie
color-studio-stop-normal = Normal
color-studio-stop-warn = Avert.
color-studio-stop-critical = Critique
color-studio-stop-sub = Palier { $stop } · { $hex }
color-studio-stop-name = Palier de seuil { $stop }
color-studio-stop-desc = Sélectionner la couleur du palier { $stop } pour l’édition HSVA et HEX
color-studio-wcag-badge = { $rating } { $ratio }:1
color-studio-contrast-below = Contraste inférieur à { $ratio }:1 sur le panneau COSMIC actif
color-studio-fix-contrast = Corriger le contraste
color-studio-fix-contrast-desc = Ajuster la luminosité ou l’opacité pour atteindre le contraste WCAG cible
color-studio-fill-opacity-sub = Opacité de remplissage { $percent } % (hérite de la teinte du trait)
color-studio-area-fill-opacity = Opacité de remplissage
color-studio-graph-fill-opacity-a11y = Opacité de remplissage du graphe
color-studio-graph-fill-opacity-desc = Ajuster le pourcentage d’opacité de remplissage de la courbe
color-studio-hex-placeholder = #RRGGBB ou #RRGGBBAA
color-studio-hex-hint = Saisir #RGB, #RGBA, #RRGGBB ou #RRGGBBAA
color-studio-hex-err-empty = La chaîne de couleur HEX est vide
color-studio-hex-err-prefix = La couleur HEX contient des espaces inattendus ou un préfixe '#' en double
color-studio-hex-err-length = Longueur de couleur HEX invalide ({ $actual }) ; 3, 4, 6 ou 8 chiffres HEX attendus
color-studio-hex-err-digit = Chiffre HEX invalide '{ $ch }' à l’index { $index }
color-studio-hex-apply-desc = Appliquer la couleur HEX saisie
color-studio-hex-copy-desc = Copier la couleur HEX active dans le presse-papiers
color-studio-paste = Coller
color-studio-hex-paste-desc = Coller une couleur HEX depuis le presse-papiers
color-studio-channel-hue = Teinte
color-studio-channel-hue-desc = Angle de teinte en degrés
color-studio-channel-saturation = Saturation
color-studio-channel-saturation-desc = Pourcentage de saturation de la couleur
color-studio-channel-value = Luminosité
color-studio-channel-value-desc = Pourcentage de luminosité de la couleur
color-studio-channel-alpha = Alpha
color-studio-channel-alpha-desc = Opacité alpha de la couleur de 0 à 255
color-studio-degrees-value = { $value }°
color-studio-percent-value = { $value }%
color-studio-alpha-value = { $raw } ({ $percent }%)
color-studio-color-mode = Mode couleur
color-studio-mode-solid = Unie
color-studio-mode-solid-desc = Modifier une seule couleur RGBA unie
color-studio-mode-threshold = Par seuil
color-studio-mode-threshold-desc = Modifier les paliers dynamiques Normal / Avertissement / Critique
color-studio-transition = Transition
color-studio-transition-step = Par paliers
color-studio-transition-step-desc = Basculer nettement aux seuils d’avertissement et critique
color-studio-transition-smooth = Dégradé continu
color-studio-transition-smooth-desc = Interpoler progressivement entre les paliers Normal, Avertissement et Critique
color-studio-curated-swatches = Nuancier sélectionné
color-studio-recent-colors = Couleurs récentes
color-studio-recent-empty = Les couleurs HEX ou nuancier validées apparaissent ici (max 8)
color-studio-recent-swatch-name = Récente { $index } ({ $hex })
color-studio-swatch-apply-desc = Appliquer la nuance { $name } ({ $hex })
color-studio-swatch-tooltip = { $name } · { $hex }
color-studio-swatch-cosmic-cyan = Cyan COSMIC
color-studio-swatch-teal = Sarcelle
color-studio-swatch-sapphire = Saphir
color-studio-swatch-indigo = Indigo
color-studio-swatch-amethyst = Améthyste
color-studio-swatch-rose = Rose
color-studio-swatch-coral = Corail
color-studio-swatch-amber = Ambre
color-studio-swatch-emerald = Émeraude
color-studio-swatch-mint = Menthe
color-studio-swatch-sky = Ciel
color-studio-swatch-lavender = Lavande
color-studio-swatch-crimson = Cramoisi
color-studio-swatch-gold = Or
color-studio-swatch-lime = Citron vert
color-studio-swatch-cobalt = Cobalt
color-studio-swatch-slate = Ardoise
color-studio-swatch-graphite = Graphite
color-studio-swatch-charcoal = Anthracite
color-studio-swatch-ink = Encre
color-studio-swatch-frost = Givre
color-studio-swatch-cloud = Nuage
color-studio-swatch-glass-dark = Verre sombre
color-studio-swatch-glass-light = Verre clair

### Settings: Colors Sub-Tab
settings-colors-palette-title = Palette de couleurs
settings-colors-live-dark-sync = Sync sombre en direct
settings-colors-live-light-sync = Sync clair en direct
settings-colors-palette-apply-desc = Appliquer la palette de couleurs { $palette }
settings-colors-contrast-title = Lisibilité et garde de contraste
settings-colors-contrast-auto-adjust = Ajustement auto pour lisibilité clair/sombre
settings-colors-contrast-preset-aa-large = 3.0 AA+
settings-colors-contrast-preset-aa = 4.5 AA
settings-colors-contrast-preset-aaa = 7.0 AAA
settings-colors-min-contrast = Contraste min { $ratio }:1
settings-colors-min-contrast-preset-desc = Définir la cible de contraste WCAG minimale à { $ratio }:1
settings-colors-min-contrast-slider-name = Rapport de contraste WCAG minimal
settings-colors-min-contrast-slider-desc = Ajuster le rapport de contraste cible minimal de 1,0 à 10,0
settings-colors-overrides-active = Surcharges globales ou par module actives
settings-colors-overrides-clean = Tous les modules utilisent les valeurs par défaut de la palette
settings-colors-reset-all = Tout réinitialiser sur la palette
settings-colors-reset-all-desc = Effacer toutes les surcharges de couleur globales et par module
settings-colors-global-overrides-title = Surcharges globales
settings-colors-custom-count = { $count } perso.
settings-colors-module-overrides-title = Surcharges par module
settings-colors-modules-count = { $count ->
    [one] { $count } module
   *[other] { $count } modules
    }
settings-colors-module-overrides-name = Surcharges de couleur pour { $module }
settings-colors-module-overrides-desc = Déplier ou replier les surcharges de couleur par élément pour { $module }
settings-colors-select-target-desc = Sélectionner { $target } pour modification dans le studio couleur
settings-colors-graph-fill-opacity = Opacité de remplissage du graphe
settings-colors-reset-global = Réinitialiser le global
settings-colors-reset-global-desc = Effacer toutes les surcharges globales d’éléments
settings-colors-reset-module = Réinitialiser sur la palette
settings-colors-reset-module-desc = Effacer les surcharges de couleur du module { $module }
settings-colors-apply-all = Appliquer { $element } à tous
settings-colors-apply-all-desc = Appliquer la couleur de l’élément actif globalement aux 8 modules
settings-colors-theme-share-title = Partage de thème (RON / JSON)
settings-colors-theme-name-placeholder = Nom du thème
settings-colors-bundle-format-desc = Sélectionner le format de pack de thème { $format }
settings-colors-bundle-export = Exporter
settings-colors-bundle-export-desc = Générer un pack de thème RON ou JSON partageable
settings-colors-bundle-copy-desc = Copier le texte du pack de thème dans le presse-papiers
settings-colors-bundle-paste-desc = Coller un pack de thème depuis le presse-papiers
settings-colors-bundle-import = Importer
settings-colors-bundle-import-desc = Valider et appliquer le pack de thème collé
settings-colors-bundle-payload-placeholder = Coller un pack de thème RON ou JSON…
settings-colors-bundle-hint = L’export génère des packs RON portables ou JSON compacts

### Settings: Top Bar Sub-Tab
settings-top-bar-sensor-fault = défaut
settings-top-bar-val-rpm = { $value } RPM
settings-top-bar-val-volts = { $value } V
settings-top-bar-val-amps = { $value } A
settings-top-bar-val-watts = { $value } W
settings-top-bar-val-percent = { $value }%
settings-top-bar-px = { $value } px
settings-top-bar-pills-on = { $enabled }/{ $total } act.
settings-top-bar-preview-title = Aperçu en direct de la barre supérieure
settings-top-bar-preview-hint = Aperçu inerte en direct sur votre thème de panneau COSMIC actif (défilement si large)
settings-top-bar-budget-title = Espace du panneau
settings-top-bar-budget-fits = { $used } / { $budget } px · Adapté
settings-top-bar-budget-shed = { $requested } / { $budget } px · { $count } masquée(s) faute d’espace
settings-top-bar-budget-icon-fallback = Repli icône
settings-top-bar-budget-fallback-notice = L’espace disponible du panneau ({ $budget } px) est plus étroit que la première pastille — Pulse affiche un bouton icône compact.
settings-top-bar-budget-compact-tip = Espace plein — placez les modules prioritaires en haut, utilisez la police Petite ou retirez des mesures secondaires.
settings-top-bar-presets-title = Préréglages de disposition en un clic
settings-top-bar-preset-apply-desc = Appliquer le préréglage de barre supérieure { $preset }
settings-top-bar-modules-title = Modules ordonnés de la barre supérieure
settings-top-bar-priority-hint = L’ordre fixe la priorité : les premiers éléments gardent leur place en premier quand le panneau rétrécit.
settings-top-bar-hidden-no-space = Masqué — manque d’espace
settings-top-bar-items-count = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
    }
settings-top-bar-close-module-picker = − Fermer le sélecteur de module
settings-top-bar-add-module = + Ajouter un module
settings-top-bar-add-module-desc = Afficher ou masquer le sélecteur intégré pour ajouter un module de télémétrie
settings-top-bar-close-sensor-picker = − Fermer le sélecteur de capteur
settings-top-bar-add-sensor = + Capteur hwmon personnalisé
settings-top-bar-add-sensor-desc = Afficher ou masquer le sélecteur de capteurs hwmon en direct pour épingler une pastille personnalisée
settings-top-bar-add-separator = Ajouter un séparateur :
settings-top-bar-sep-pipe = | Barre
settings-top-bar-sep-dot = · Point
settings-top-bar-sep-gap = Espace
settings-top-bar-sep-pipe-append-desc = Ajouter une barre verticale de séparation
settings-top-bar-sep-dot-append-desc = Ajouter un point centré de séparation
settings-top-bar-sep-gap-append-desc = Ajouter un espacement séparateur
settings-top-bar-modules-empty = Aucun module ni séparateur configuré. Choisissez un préréglage ou cliquez sur « + Ajouter un module » ci-dessus.
settings-top-bar-pick-module-hint = Cliquez sur un module ou séparateur pour l’ajouter :
settings-top-bar-pick-cpu = + CPU
settings-top-bar-pick-cpu-desc = Ajouter la pastille de télémétrie CPU
settings-top-bar-pick-gpu = + GPU
settings-top-bar-pick-gpu-desc = Ajouter la pastille de télémétrie GPU
settings-top-bar-pick-memory = + Mémoire
settings-top-bar-pick-memory-desc = Ajouter la pastille de télémétrie Mémoire
settings-top-bar-pick-fan = + Ventil.
settings-top-bar-pick-fan-desc = Ajouter une pastille Ventilateur / Capteur
settings-top-bar-pick-storage = + Stockage
settings-top-bar-pick-storage-desc = Ajouter la pastille d’E/S Stockage
settings-top-bar-pick-network = + Réseau
settings-top-bar-pick-network-desc = Ajouter la pastille de débit Réseau
settings-top-bar-pick-battery = + Batterie
settings-top-bar-pick-battery-desc = Ajouter la pastille Batterie / Énergie
settings-top-bar-pick-pipe = + | Barre
settings-top-bar-pick-pipe-desc = Ajouter une barre verticale de séparation
settings-top-bar-pick-dot = + · Point
settings-top-bar-pick-dot-desc = Ajouter un point centré de séparation
settings-top-bar-pick-gap = + Espace
settings-top-bar-pick-gap-desc = Ajouter un espace transparent
settings-top-bar-sensor-picker-title = Capteurs hwmon disponibles
settings-top-bar-sensor-picker-sampling = Collecte des puces hwmon… Les capteurs sur bus lent (NVMe, SPD5118 DDR5, ventilateurs) apparaîtront sous peu.
settings-common-not-detected = Non détecté
settings-top-bar-sensor-picker-empty = Aucun capteur hwmon détecté sur ce système.
settings-top-bar-sensor-picker-hint = Choisissez n’importe quel canal hwmon détecté à ajouter en pastille personnalisée :
settings-top-bar-sensor-pinned = Épinglé
settings-top-bar-sensor-add = + Ajouter
settings-top-bar-sensor-pin-desc = Épingler { $sensor } à la barre supérieure
settings-top-bar-move-up-desc = Déplacer l’élément vers la gauche / le haut dans la barre supérieure
settings-top-bar-move-down-desc = Déplacer l’élément vers la droite / le bas dans la barre supérieure
settings-top-bar-item-done = Terminé
settings-top-bar-item-edit = Modifier
settings-top-bar-item-edit-desc = Déplier ou replier les options détaillées des sous-champs
settings-top-bar-item-remove-desc = Retirer cet élément de la barre supérieure
settings-top-bar-sub-percent = %
settings-top-bar-sub-pkg-temp = Pkg°
settings-top-bar-sub-max-temp = Max°
settings-top-bar-sub-ghz = GHz
settings-top-bar-sub-load = Charge
settings-top-bar-sub-icon-only = Icône seule
settings-top-bar-sub-temp = °
settings-top-bar-sub-vram = VRAM
settings-top-bar-sub-watts = W
settings-top-bar-sub-d3-zzz = D3:Zzz
settings-top-bar-sub-d3-hide = D3:Masq.
settings-top-bar-sub-d3-igpu = D3:iGPU
settings-top-bar-sub-visual = Visuel
settings-top-bar-sub-avail = Dispo.
settings-top-bar-sub-fastest-fan-pwm = Ventil. le plus rapide · PWM %
settings-top-bar-sub-fastest-fan-rpm = Ventil. le plus rapide RPM
settings-top-bar-sub-all-fans = Tous les ventilateurs
settings-top-bar-sub-two-line = 2 lignes
settings-top-bar-sub-hide-below = { $parts } · Masq. <{ $kbs }K
settings-top-bar-sub-hide-below-only = Masq. <{ $kbs }K
settings-top-bar-sub-auto-hide-ac = Auto-masq. secteur
settings-top-bar-sep-pipe-sub = Barre verticale (|)
settings-top-bar-sep-dot-sub = Point centré (·)
settings-top-bar-sep-gap-sub = Espace transparent
settings-top-bar-title-sensor-named = Capteur · { $label }
settings-top-bar-title-fan-max = Ventil. · RPM max
settings-top-bar-title-fan-all = Ventil. · Tous
settings-top-bar-title-sep-pipe = Séparateur · Barre
settings-top-bar-title-sep-dot = Séparateur · Point
settings-top-bar-title-sep-gap = Séparateur · Espace
settings-top-bar-visual-area = Aire
settings-top-bar-visual-line = Ligne
settings-top-bar-visual-ring = Anneau
settings-top-bar-visual-bar = Barre
settings-top-bar-visual-cores = Cœurs
settings-top-bar-visual-style = Style visuel intégré :
settings-top-bar-visual-set-desc = Définir le visuel intégré sur { $style }
settings-top-bar-decimals = Décimales :
settings-top-bar-decimals-desc = { $count ->
    [one] Afficher { $count } décimale
   *[other] Afficher { $count } décimales
    }
settings-top-bar-field-label = Libellé
settings-top-bar-field-prefix = { $label } :
settings-top-bar-clear = Effacer
settings-top-bar-clear-field-desc = Effacer { $label }
settings-top-bar-toggle-icon = Icône
settings-top-bar-toggle-usage = Utilisation %
settings-top-bar-toggle-percent = Pourcent %
settings-top-bar-toggle-power = Puissance W
settings-top-bar-toggle-two-line = 2 lignes
settings-top-bar-toggle-two-line-stack = Empilage 2 lignes
settings-top-bar-quick-combos = Combinaisons rapides :
settings-top-bar-cpu-usage-only = Utilisation seule
settings-top-bar-cpu-usage-only-desc = Afficher le % d’utilisation CPU sans température ni graphique
settings-top-bar-cpu-usage-temp = Utilisation + °C
settings-top-bar-cpu-usage-temp-desc = Afficher le % d’utilisation CPU et la température du boîtier
settings-top-bar-cpu-ghz-spark = GHz + Courbe
settings-top-bar-cpu-ghz-spark-desc = Afficher le % d’utilisation CPU, la fréquence en GHz et la courbe en aire
settings-top-bar-cpu-icon-desc = Afficher ou masquer l’icône CPU
settings-top-bar-cpu-usage-desc = Afficher ou masquer le % d’utilisation CPU
settings-top-bar-cpu-clock = Fréq. GHz
settings-top-bar-cpu-clock-desc = Afficher ou masquer la fréquence CPU
settings-top-bar-cpu-load = Charge moy.
settings-top-bar-cpu-load-desc = Afficher ou masquer la charge noyau sur 1 min
settings-top-bar-cpu-stack-desc = Empiler les mesures CPU secondaires sur 2 lignes
settings-top-bar-cpu-temp-source = Source de température :
settings-top-bar-cpu-temp-off = Temp. : Désact.
settings-top-bar-cpu-temp-off-desc = Masquer la température CPU
settings-top-bar-cpu-temp-pkg = Boîtier
settings-top-bar-cpu-temp-pkg-desc = Afficher la température du boîtier CPU (FD Hot-Tier)
settings-top-bar-cpu-temp-max = Cœur max
settings-top-bar-cpu-temp-max-desc = Afficher la température du cœur le plus chaud
settings-top-bar-cpu-label-placeholder = Préfixe optionnel (ex. CPU)
settings-top-bar-gpu-icon-desc = Afficher ou masquer l’icône GPU
settings-top-bar-gpu-usage-desc = Afficher ou masquer le % d’utilisation GPU
settings-top-bar-gpu-temp = Temp.
settings-top-bar-gpu-temp-desc = Afficher ou masquer la température GPU
settings-top-bar-gpu-vram = VRAM
settings-top-bar-gpu-vram-desc = Afficher ou masquer l’utilisation de la VRAM
settings-top-bar-gpu-power-desc = Afficher ou masquer la puissance GPU en watts
settings-top-bar-gpu-clock = Fréq.
settings-top-bar-gpu-clock-desc = Afficher ou masquer la fréquence graphique GPU
settings-top-bar-gpu-stack-desc = Empiler les mesures GPU secondaires
settings-top-bar-gpu-selector = Sélecteur GPU :
settings-top-bar-gpu-auto = Auto
settings-top-bar-gpu-auto-desc = Privilégier le dGPU actif, sinon basculer sur l’iGPU
settings-top-bar-gpu-dgpu = dGPU
settings-top-bar-gpu-dgpu-desc = Fixer le GPU dédié
settings-top-bar-gpu-igpu = iGPU
settings-top-bar-gpu-igpu-desc = Fixer le GPU intégré
settings-top-bar-gpu-both = Les deux
settings-top-bar-gpu-both-desc = Afficher à la fois le dGPU et l’iGPU
settings-top-bar-gpu-d3-label = Comportement en veille D3cold :
settings-top-bar-gpu-d3-zzz = Zzz atténué
settings-top-bar-gpu-d3-zzz-desc = Afficher un Zzz atténué lorsque le dGPU veille en D3cold
settings-top-bar-gpu-d3-hide = Masquer la pastille
settings-top-bar-gpu-d3-hide-desc = Masquer la pastille GPU lorsque le dGPU veille en D3cold
settings-top-bar-gpu-d3-igpu = Afficher l’iGPU
settings-top-bar-gpu-d3-igpu-desc = Basculer sur la télémétrie iGPU lorsque le dGPU veille en D3cold
settings-top-bar-gpu-label-placeholder = Préfixe optionnel (ex. GPU)
settings-top-bar-mem-format = Format d’affichage RAM :
settings-top-bar-mem-percent-desc = Afficher le pourcentage de RAM utilisée
settings-top-bar-mem-used = Utilisée
settings-top-bar-mem-used-desc = Afficher la quantité de RAM utilisée
settings-top-bar-mem-used-total = Util./Totale
settings-top-bar-mem-used-total-desc = Afficher la RAM utilisée/totale
settings-top-bar-mem-available = Disponible
settings-top-bar-mem-available-desc = Afficher la RAM disponible
settings-top-bar-mem-text-off = Sans texte
settings-top-bar-mem-text-off-desc = Afficher uniquement l’icône ou le visuel sans texte RAM
settings-top-bar-mem-icon-desc = Afficher ou masquer l’icône mémoire
settings-top-bar-mem-swap = Swap
settings-top-bar-mem-swap-desc = Afficher l’utilisation active du Swap
settings-top-bar-mem-zram = ZRAM
settings-top-bar-mem-zram-desc = Afficher le taux de compression ZRAM
settings-top-bar-mem-stack-desc = Empiler les mesures mémoire secondaires
settings-top-bar-mem-label-placeholder = Préfixe optionnel (ex. RAM)
settings-top-bar-fan-target = Capteur cible :
settings-top-bar-fan-fastest = Plus rapide
settings-top-bar-fan-fastest-desc = Afficher les RPM du ventilateur détecté le plus rapide
settings-top-bar-fan-all = Tous les ventil.
settings-top-bar-fan-all-desc = Afficher tous les tachymètres de ventilateurs détectés
settings-top-bar-fan-pick-sensor = Choisir capteur
settings-top-bar-fan-pick-sensor-desc = Ouvrir le sélecteur de capteurs hwmon pour ajouter une pastille spécifique
settings-top-bar-fan-bound-key = Clé liée : { $key } ({ $label })
settings-top-bar-fan-icon-desc = Afficher ou masquer l’icône ventilateur/capteur
settings-top-bar-fan-pwm = PWM %
settings-top-bar-fan-pwm-desc = Afficher le rapport cyclique PWM en pourcentage
settings-top-bar-fan-hide-zero = Masquer à 0 RPM
settings-top-bar-fan-hide-zero-desc = Masquer la pastille lorsque la vitesse est de 0 RPM
settings-top-bar-fan-stack-desc = Empiler la mesure secondaire
settings-top-bar-fan-label-placeholder = Libellé personnalisé (ex. DIMM)
settings-top-bar-storage-icon-desc = Afficher ou masquer l’icône stockage
settings-top-bar-storage-read = Lecture
settings-top-bar-storage-read-desc = Afficher le débit de lecture disque
settings-top-bar-storage-write = Écriture
settings-top-bar-storage-write-desc = Afficher le débit d’écriture disque
settings-top-bar-storage-mount-pct = Montage %
settings-top-bar-storage-mount-pct-desc = Afficher le % d’occupation du système de fichiers
settings-top-bar-storage-stack = Empilage L/É 2 lignes
settings-top-bar-storage-stack-desc = Empiler verticalement les débits de lecture et d’écriture
settings-top-bar-storage-mount = Montage
settings-top-bar-storage-mount-placeholder = Point de montage (ex. / ou /home)
settings-top-bar-storage-device = Périphérique
settings-top-bar-storage-device-placeholder = Filtre disque (vide = tous les physiques)
settings-top-bar-storage-all-disks = Tous les disques
settings-top-bar-storage-all-disks-desc = Agréger tous les disques physiques
settings-top-bar-storage-filter-disk-desc = Filtrer la pastille stockage sur { $disk }
settings-top-bar-storage-label-placeholder = Préfixe optionnel (ex. SSD)
settings-top-bar-net-layout = Disposition directionnelle :
settings-top-bar-net-two-line = ↓/↑ 2 lignes
settings-top-bar-net-two-line-desc = Afficher les débits descendant et montant empilés sur 2 lignes
settings-top-bar-net-down-only = Réception seule
settings-top-bar-net-down-only-desc = Afficher uniquement le débit descendant (RX)
settings-top-bar-net-up-only = Envoi seul
settings-top-bar-net-up-only-desc = Afficher uniquement le débit montant (TX)
settings-top-bar-net-icon-desc = Afficher ou masquer l’icône réseau
settings-top-bar-net-down = Desc. ↓
settings-top-bar-net-down-desc = Afficher le débit descendant
settings-top-bar-net-up = Mont. ↑
settings-top-bar-net-up-desc = Afficher le débit montant
settings-top-bar-net-stack-desc = Empiler verticalement les débits ↓ et ↑
settings-top-bar-net-wifi = Signal Wi-Fi %
settings-top-bar-net-wifi-desc = Afficher le pourcentage de signal Wi-Fi (active le relevé D-Bus Wi-Fi)
settings-top-bar-net-auto-hide = Masquer au repos
settings-top-bar-net-auto-hide-threshold = < { $kbs } Ko/s
settings-top-bar-net-interface = Interface
settings-top-bar-net-interface-placeholder = Filtre NIC (vide = agrégat physique)
settings-top-bar-net-all-phys = Toutes phys.
settings-top-bar-net-all-phys-desc = Agréger toutes les interfaces physiques
settings-top-bar-net-pin-nic-desc = Épingler l’interface { $nic }
settings-top-bar-net-label-placeholder = Préfixe optionnel (ex. NET)
settings-top-bar-battery-icon-desc = Afficher ou masquer l’icône batterie
settings-top-bar-battery-percent-desc = Afficher le pourcentage de charge
settings-top-bar-battery-power-desc = Afficher la puissance de charge/décharge en watts
settings-top-bar-battery-eta = Temps rest.
settings-top-bar-battery-eta-desc = Afficher le temps restant avant charge complète ou décharge
settings-top-bar-battery-hide-full = Masquer pleine sur secteur
settings-top-bar-battery-hide-full-desc = Masquer la pastille batterie lorsqu’elle est pleine sur secteur
settings-top-bar-battery-stack-desc = Empiler la mesure batterie secondaire
settings-top-bar-battery-label-placeholder = Préfixe optionnel (ex. BAT)
settings-top-bar-sep-style = Style de séparateur :
settings-top-bar-sep-pipe-desc = Afficher un trait vertical discret
settings-top-bar-sep-dot-desc = Afficher un point centré discret
settings-top-bar-sep-gap-desc = Afficher un espace transparent
settings-top-bar-global-title = Contrôles globaux du panneau
settings-top-bar-container-style = Style de conteneur :
settings-top-bar-container-unified = Unifié
settings-top-bar-container-unified-desc = Capsule unique partagée derrière tous les éléments de la barre
settings-top-bar-container-individual = Individuel
settings-top-bar-container-individual-desc = Capsule séparée autour de chaque pastille de la barre
settings-top-bar-container-borderless = Sans bordure
settings-top-bar-container-borderless-desc = Mesures transparentes directement sur le panneau COSMIC
settings-top-bar-corner-radius = Rayon d’angle
settings-top-bar-pill-padding = Marge interne des pastilles
settings-top-bar-font-scale = Taille de police :
settings-top-bar-font-compact = Petite (0,88×)
settings-top-bar-font-compact-desc = Typographie compacte pour la barre supérieure
settings-top-bar-font-default = Normale (1,0×)
settings-top-bar-font-default-desc = Typographie par défaut du panneau COSMIC
settings-top-bar-font-large = Grande (1,15×)
settings-top-bar-font-large-desc = Typographie agrandie à haute lisibilité
settings-top-bar-click-behavior = Comportement au clic sur le panneau :
settings-top-bar-click-overview = Ouvrir l’Aperçu
settings-top-bar-click-overview-desc = Cliquer sur n’importe quelle pastille ouvre le tableau de bord Bento Aperçu
settings-top-bar-click-jump = Ouvrir l’onglet
settings-top-bar-click-jump-desc = Cliquer sur une pastille ouvre l’onglet de télémétrie dédié à ce module
settings-top-bar-click-jump-hint = Cliquer sur une pastille ouvre directement son onglet correspondant (CPU, GPU, Mémoire, etc.)
settings-top-bar-click-overview-hint = Cliquer sur n’importe quelle pastille ouvre le tableau de bord Bento Aperçu unifié

### Settings: Sensors Sub-Tab
settings-sensors-search-placeholder = Filtrer les capteurs ou interfaces…
settings-sensors-clear = Effacer
settings-sensors-clear-search-desc = Effacer le filtre de recherche des capteurs
settings-sensors-search-summary = Affichage de { $matching } sur { $total } { $total ->
    [one] capteur hwmon
   *[other] capteurs hwmon
    } · { $nics } { $nics ->
    [one] interface réseau
   *[other] interfaces réseau
    }
settings-sensors-probes-title = Télémétrie matérielle et GPU
settings-sensors-rtd3-title = Protection veille NVIDIA RTD3 D3cold
settings-sensors-rtd3-desc = Vérifie le runtime_status PCI avant les appels NVML et espace les contrôles d’éveil au repos à 15 s après 3 mesures à 0 %.
settings-sensors-fdinfo-title = Utilisation des moteurs GPU DRM (Intel / AMD)
settings-sensors-fdinfo-desc-flatpak = Profilage optionnel des moteurs via /proc/<pid>/fdinfo du même UID lorsque l’onglet GPU est ouvert.
settings-sensors-fdinfo-desc-native = Détail optionnel des moteurs Intel/DRM via /proc/<pid>/fdinfo du même UID (actif uniquement onglet GPU ouvert ; Flatpak isole les PID hôtes).
settings-sensors-flatpak-fdinfo-warning = Bac à sable Flatpak détecté : les espaces de noms PID de l’hôte sont isolés, fdinfo n’inspecte donc que les processus dans ce bac à sable.
settings-sensors-nics-title = Interfaces réseau
settings-sensors-nics-empty = Aucune interface réseau détectée.
settings-sensors-nics-detected = { $count } détectée(s)
settings-sensors-show-virtual-nics = Afficher les interfaces virtuelles et conteneurs (lo, docker, veth)
settings-sensors-show-vpn-nics = Afficher les tunnels VPN (WireGuard, Tailscale, tun)
settings-sensors-nics-waiting = En attente de l’instantané de télémétrie initial pour lister les interfaces…
settings-sensors-nics-no-match = Aucune interface réseau ne correspond au filtre actuel.
settings-sensors-nic-cat-vpn = VPN
settings-sensors-nic-cat-virtual = Virtuel
settings-sensors-nic-cat-physical = Physique
settings-sensors-nic-cat-saved = Enregistrée
settings-sensors-link-up = Actif
settings-sensors-link-down = Inactif
settings-sensors-link-dormant = En veille
settings-sensors-link-offline = Hors ligne
settings-sensors-hidden = Masquée
settings-sensors-visible = Visible
settings-sensors-nic-show-desc = Afficher { $nic } dans les diagnostics réseau
settings-sensors-nic-hide-desc = Masquer { $nic } des diagnostics réseau
settings-sensors-hwmon-title = Capteurs matériels (hwmon)
settings-sensors-hwmon-sampling = Collecte de l’arborescence des capteurs hwmon… Les capteurs apparaîtront sous peu.
settings-sensors-hwmon-empty = Aucun canal de capteur hwmon n’a été détecté sur cet hôte.
settings-sensors-hwmon-no-match = Aucun capteur hwmon ne correspond au filtre de recherche actuel.
settings-sensors-channel-count = { $count } can.
settings-sensors-fault = Défaut
settings-sensors-badge-aliased = Alias
settings-sensors-val-rpm = { $value } RPM
settings-sensors-val-volts = { $value } V
settings-sensors-val-amps = { $value } A
settings-sensors-val-watts = { $value } W
settings-sensors-val-percent = { $value }%
settings-sensors-alias-placeholder = Alias personnalisé…
settings-sensors-alias-save-desc = Enregistrer l’alias personnalisé du capteur
settings-sensors-alias-clear-desc = Réinitialiser l’alias du capteur sur le libellé matériel
settings-sensors-action-alias = Alias
settings-sensors-action-alias-desc = Renommer { $sensor }
settings-sensors-action-reset-alias = Réinit. l’alias
settings-sensors-action-reset-alias-desc = Effacer l’alias personnalisé pour { $sensor }
settings-sensors-action-show = Afficher
settings-sensors-action-hide = Masquer
settings-sensors-action-show-desc = Afficher { $sensor } dans l’onglet Capteurs
settings-sensors-action-hide-desc = Masquer { $sensor } de l’onglet Capteurs
settings-sensors-action-pinned = Épinglé
settings-sensors-action-pin = Épingler à la barre
settings-sensors-action-unpin-desc = Désépingler { $sensor } de la barre supérieure COSMIC
settings-sensors-action-pin-desc = Épingler { $sensor } à la barre supérieure COSMIC
settings-sensors-offline-title = Capteurs hors ligne enregistrés
settings-sensors-action-unhide = Réafficher
settings-sensors-action-unhide-key-desc = Réafficher { $sensor }

### Settings: Alerts Sub-Tab
settings-alerts-desktop-title = Alertes de bureau
settings-alerts-status-off = Désactivé
settings-alerts-enable-title = Activer les notifications d’alerte sur le bureau
settings-alerts-enable-desc = Transmises via le portail XDG sans privilèges (org.freedesktop.portal.Notification) avec repli fluide sur org.freedesktop.Notifications.
settings-alerts-test-prompt = Vérifier la livraison en direct via le portail COSMIC / notifications :
settings-alerts-send-test = Envoyer une alerte de test
settings-alerts-send-test-desc = Envoyer immédiatement une notification de bureau de test
settings-alerts-cooldown = Délai entre notifications
settings-alerts-builtin-title = Règles de seuil par mesure
settings-alerts-rule-cpu-usage = Utilisation CPU
settings-alerts-rule-cpu-temp = Temp. boîtier CPU
settings-alerts-rule-gpu-usage = Utilisation GPU
settings-alerts-rule-gpu-temp = Temp. GPU
settings-alerts-rule-memory-usage = Utilisation mémoire
settings-alerts-rule-swap-usage = Utilisation Swap
settings-alerts-rule-disk-usage = Occupation des montages disque
settings-alerts-rule-battery-low = Batterie faible (en décharge)
settings-alerts-custom-title = Seuils de capteurs personnalisés (NVMe / DIMM / hwmon)
settings-alerts-rule-count = { $count ->
    [one] { $count } règle
   *[other] { $count } règles
    }
settings-alerts-waiting-snapshot = En attente de l’instantané hwmon pour découvrir les capteurs NVMe, DIMM et ventilateurs…
settings-alerts-no-hwmon-detected = Aucun capteur hwmon détecté sur ce système.
settings-alerts-all-configured = Tous les capteurs hwmon visibles détectés ont déjà des règles d’alerte personnalisées.
settings-alerts-no-custom-rules = Aucune règle personnalisée de capteur hwmon configurée pour l’instant.
settings-alerts-quick-select-label = Sélection rapide des capteurs thermiques NVMe et DIMM :
settings-alerts-quick-add-chip = + { $sensor }
settings-alerts-select-candidate-desc = Sélectionner { $sensor } pour une règle d’alerte personnalisée
settings-alerts-add-sensor-rule = Ajouter une règle
settings-alerts-add-sensor-rule-desc = Ajouter une règle de seuil d’alerte pour { $sensor }
settings-alerts-remove = Supprimer
settings-alerts-remove-desc = Supprimer la règle d’alerte pour { $rule }
settings-alerts-bound-warn = Avert.
settings-alerts-bound-crit = Crit.
settings-alerts-decrease-desc = Diminuer le seuil { $bound }
settings-alerts-increase-desc = Augmenter le seuil { $bound }
settings-alerts-val-percent = { $value }%
settings-alerts-val-celsius = { $value }°C
settings-alerts-val-fahrenheit = { $value }°F
settings-alerts-val-rpm = { $value } RPM
settings-alerts-val-watts = { $value } W

### Settings: General Sub-Tab
settings-general-polling-title = Intervalles de relevé et de cache
settings-general-closed-poll = Fenêtre fermée (Barre supérieure)
settings-general-open-poll = Fenêtre ouverte (Tableau de bord)
settings-general-smart-ttl = Durée de cache SMART (TTL)
settings-general-polling-hint = Des intervalles plus longs fenêtre fermée réduisent les réveils ; les requêtes SMART via UDisks2 ne s’exécutent que lorsque Aperçu ou l’onglet Stockage est ouvert.
settings-general-units-title = Unités d’affichage
settings-general-units-temp = Température
settings-general-unit-celsius = °C
settings-general-unit-celsius-desc = Utiliser les degrés Celsius
settings-general-unit-fahrenheit = °F
settings-general-unit-fahrenheit-desc = Utiliser les degrés Fahrenheit
settings-general-units-size = Stockage et mémoire
settings-general-unit-iec = IEC Gio
settings-general-unit-iec-desc = Utiliser les préfixes binaires IEC (Kio, Mio, Gio)
settings-general-unit-si = SI Go
settings-general-unit-si-desc = Utiliser les préfixes décimaux SI (ko, Mo, Go)
settings-general-units-net = Débit réseau
settings-general-unit-bytes-per-sec = o/s (Mo/s)
settings-general-unit-bytes-per-sec-desc = Afficher le débit réseau en octets par seconde
settings-general-unit-bits-per-sec = b/s (Mb/s)
settings-general-unit-bits-per-sec-desc = Afficher le débit réseau en bits par seconde
settings-general-unit-compact = Compact
settings-general-unit-compact-desc = Afficher un suffixe de débit réseau ultra-compact
settings-general-sysmon-title = Moniteur système externe
settings-general-sysmon-apply-desc = Enregistrer la commande personnalisée du moniteur système
settings-general-sysmon-default-desc = Effacer le brouillon pour réinitialiser la commande sur cosmic-monitor
settings-general-sysmon-active = Commande active : { $command }
settings-general-sysmon-draft = Active : { $command } (brouillon non enregistré — cliquez sur Appliquer)
settings-general-sysmon-hint-flatpak = Exécutée via flatpak-spawn --host au clic dans le pied de page. Laissez vide puis cliquez sur Appliquer pour restaurer cosmic-monitor.
settings-general-sysmon-hint-native = Lancée au clic dans le pied de page (arguments séparés par des espaces, sans shell). Laissez vide puis cliquez sur Appliquer pour restaurer cosmic-monitor.
settings-general-backup-title = Sauvegarde et réinitialisation de la configuration
settings-general-schema-badge = RON v1
settings-general-export-config = Exporter la config complète (RON)
settings-general-export-config-desc = Sérialiser la configuration PulseConfig complète en texte RON lisible
settings-general-copy-config-desc = Copier la configuration RON exportée dans le presse-papiers
settings-general-reset-confirm-prompt = Réinitialiser tous les paramètres, palettes et alertes de Pulse ?
settings-general-reset-confirm = Confirmer la réinitialisation
settings-general-reset-confirm-desc = Confirmer la réinitialisation de tous les paramètres de Pulse aux valeurs d’usine
settings-general-reset-cancel-desc = Annuler la réinitialisation par défaut
settings-general-reset-hint = Restaure les valeurs d’usine (demande confirmation au préalable).
settings-general-reset-defaults = Réinitialiser par défaut
settings-general-reset-defaults-desc = Armer la confirmation pour réinitialiser tous les paramètres de Pulse par défaut

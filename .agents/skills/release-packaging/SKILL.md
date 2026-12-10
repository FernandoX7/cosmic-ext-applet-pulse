---
name: release-packaging
description: >-
  Prepare, audit, and package Pulse for Pop!_OS COSMIC 26.04+ and COSMIC Store
  distribution, covering trademark compliance, SPDX licensing, cargo-deny,
  desktop entry validation, and release builds. Use before tagging a release or
  changing packaging/metadata files.
---

# Release Packaging, Licensing & COSMIC Store Compliance

Use this runbook whenever updating metadata, `.desktop` files, icons, dependencies, or release artifacts.

## 1. System76 `TRADEMARK.md` §5 Compliance

- **Display Name:** `Pulse` (never prefix with `COSMIC`).
- **Summary / Comment:** `Hardware telemetry and sensor monitor for the COSMIC™ desktop`.
- **Package & Binary:** `cosmic-ext-applet-pulse` (community `cosmic-ext-` namespace).
- **App ID:** `io.github.fernandox7.CosmicExtAppletPulse`.
- **Attribution:** Root `NOTICE` must retain:
  `"COSMIC™ is a trademark of System76, Inc. Pulse (cosmic-ext-applet-pulse) is an independent community project and is not affiliated with or endorsed by System76, Inc."`

## 2. Licensing & Dependency Audit

- `crates/cosmic-ext-applet-pulse`: `license = "GPL-3.0-only"` (root `LICENSE-GPL-3.0`).
- `crates/pulse-telemetry` and `crates/pulse-config`: `license = "MPL-2.0"` (root `LICENSE-MPL-2.0`).
- Every `.rs` source file must carry matching `// SPDX-License-Identifier:` and `// Copyright (C) 2026 Fernando Ramirez` headers.
- Run `cargo deny check` to enforce the GPL-3.0/MPL-2.0 compatible license allowlist in `deny.toml` (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `MPL-2.0`, `GPL-3.0-only`, `Unicode-3.0`).

## 3. Desktop Entry, AppStream, Packaging & Install Verification

- Validate `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`:
  - Must include `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `Icon=io.github.fernandox7.CosmicExtAppletPulse`, `Categories=COSMIC;System;Monitor;`, `Keywords=COSMIC;Pulse;Monitor;Sensors;Hardware;CPU;GPU;Temperature;`, localized `Comment[]`/`Keywords[]` across all 10 translated locales (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt_BR`, `ru`, `zh_CN`), `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`, `X-OverflowMinSize=1`.
  - Must **OMIT** `X-HostWaylandDisplay`.
  - Run `desktop-file-validate data/io.github.fernandox7.CosmicExtAppletPulse.desktop` (RC=0).
- Verify icon paths:
  - Full-color 128×128 COSMIC icon: `data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg`.
  - Symbolic panel/header icon: `data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`.
- Validate AppStream metainfo: `appstreamcli validate --pedantic --no-net data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` (`<provides><id>com.system76.CosmicApplet</id><binary>cosmic-ext-applet-pulse</binary></provides>`, no `<binaries>` wrapper; 11-locale `<summary>`/`<description>`, `<requires><display_length compare="ge">360</display_length></requires>`, `<supports>` controls).
- Keep `.cargo/config.toml` portable (no hardcoded `clang`/`mold`); `justfile` auto-enables `clang` + `mold` locally on `x86_64` when both exist. `just vendor` writes `vendor/config.toml` inside `vendor.tar` without touching `.cargo/config.toml`.
- Verify least-privilege Flatpak manifest (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json` + `cargo-sources.json`) and COSMIC Orbit JSON (`packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json`) via `just check-flatpak-sources`.

## 4. Release Build Checklist

1. `just verify-agents` (zero drift across agent adapters).
2. `just lint` (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny check`).
3. `just test` (workspace tests + `pulse-telemetry --all-features` + hook guardrail unit tests + strict 11-locale `just check-i18n`).
4. `just check-metainfo` (`desktop-file-validate` + `appstreamcli validate --pedantic --no-net`).
5. `just check-flatpak-sources` (100% `Cargo.lock` <-> `cargo-sources.json` parity, Flatpak hardening, and COSMIC Orbit schema).
6. `just build-release` (default `just` recipe; verifies `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, `opt-level = 3`), or `just vendor && just build-vendored` for offline distro packaging.
7. `just deb` and inspect archive via `dpkg-deb -c target/debian/cosmic-ext-applet-pulse_*.deb` (must include binary, `.desktop`, `metainfo.xml`, both SVGs, `LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, and `NOTICE`).
8. Smoke-test `just prefix=/tmp/pulse-stage install` and `just rootdir=/tmp/pulse-root prefix=/usr install` and inspect staged file layout (`bin/`, `share/applications/`, `share/icons/hicolor/scalable/apps/`, `share/metainfo/`).

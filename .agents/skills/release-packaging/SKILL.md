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
- Run `cargo deny check` to enforce the GPL-3.0/MPL-2.0 compatible license allowlist in `deny.toml` (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `MPL-2.0`, `GPL-3.0-only`, `Unicode-3.0`, `BSL-1.0`).

## 3. Desktop Entry & Install Verification

- Validate `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`:
  - Must include `Name=Pulse`, `Exec=cosmic-ext-applet-pulse`, `Icon=io.github.fernandox7.CosmicExtAppletPulse-symbolic`, `NoDisplay=true`, `X-CosmicApplet=true`, `X-CosmicShrinkable=true`, `X-CosmicHoverPopup=Auto`, `X-OverflowPriority=10`.
  - Must **OMIT** `X-HostWaylandDisplay`.
  - Run `desktop-file-validate data/io.github.fernandox7.CosmicExtAppletPulse.desktop` when installed.
- Verify icon path: `data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse-symbolic.svg`.

## 4. Release Build Checklist

1. `just verify-agents` (zero drift across agent adapters).
2. `just lint` (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny check`).
3. `just test` (workspace tests + hook guardrail unit tests).
4. `just build-release` (verifies `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, `opt-level = 3` with `clang` + `mold`).
5. Smoke-test `just install PREFIX=/tmp/pulse-stage` and inspect staged file layout (`bin/`, `share/applications/`, `share/icons/hicolor/scalable/apps/`).

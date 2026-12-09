# Pulse

Hardware telemetry and sensor monitor for the COSMIC™ desktop (Pop!_OS 26.04+ exclusively).

## Principles

- **Strictly read-only hardware monitoring**: reads Linux kernel interfaces (`/proc`, `/sys`, read-only D-Bus) with zero root privileges, zero Polkit prompts, and zero spawned subprocesses.
- **Pop!_OS COSMIC 26.04+ native**: built with `libcosmic` and `cosmic-config` (no legacy GNOME support, no `wgpu` bloat, no `X-HostWaylandDisplay`).
- **Clean-room original code & assets**: authored from scratch with clean crate boundaries.

## Workspace Layout

- `crates/pulse-telemetry` (`MPL-2.0`): Headless read-only Linux hardware telemetry library (zero GUI / `libcosmic` dependencies).
- `crates/pulse-config` (`MPL-2.0`): Configuration schema and `APP_ID` constant (`cosmic-config` + `serde` + `ron` only).
- `crates/cosmic-ext-applet-pulse` (`GPL-3.0-only`): COSMIC panel applet binary (`io.github.fernandox7.CosmicExtAppletPulse`).

## Development

```bash
just check          # Type-check entire workspace
just test           # Run workspace unit tests
just lint           # Clippy, rustfmt check, and cargo-deny
just build          # Build debug binary
just build-release  # Build LTO-optimized release binary
just install        # Install binary, desktop entry, and icon to ~/.local
just verify-agents  # Verify zero-drift agent adapters
```

## Licensing & Trademark Notice

Copyright © 2026 Fernando Ramirez.

- `crates/cosmic-ext-applet-pulse` is licensed under **GPL-3.0-only** ([LICENSE-GPL-3.0](LICENSE-GPL-3.0)).
- `crates/pulse-telemetry` and `crates/pulse-config` are licensed under **MPL-2.0** ([LICENSE-MPL-2.0](LICENSE-MPL-2.0)).

COSMIC™ is a trademark of System76, Inc. Pulse (`cosmic-ext-applet-pulse`) is an independent community project and is not affiliated with or endorsed by System76, Inc. See [NOTICE](NOTICE).

# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez

set shell := ["bash", "-euo", "pipefail", "-c"]

bin_name := "cosmic-ext-applet-pulse"
app_id := "io.github.fernandox7.CosmicExtAppletPulse"
prefix := env_var_or_default("PREFIX", env_var("HOME") + "/.local")
destdir := env_var_or_default("DESTDIR", "")

bin_dir := destdir + prefix + "/bin"
apps_dir := destdir + prefix + "/share/applications"
icons_dir := destdir + prefix + "/share/icons/hicolor/scalable/apps"

# List available recipes
default:
    @just --list

# Type-check all workspace crates and targets
check:
    cargo check --workspace --all-targets

# Run workspace Rust tests and polyglot guardrail unit tests
test:
    cargo test --workspace
    cargo test -p pulse-telemetry --all-features
    python3 scripts/test-guard.py

# Run formatting, Clippy (-D warnings), and cargo-deny checks
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo deny check

# Build debug binary
build:
    cargo build --workspace

# Build optimized release binary (fat LTO, stripped, panic=abort)
build-release:
    cargo build --release -p {{bin_name}}

# Install release binary, desktop entry, and symbolic icon into PREFIX (~/.local)
install: build-release
    install -Dm755 "target/release/{{bin_name}}" "{{bin_dir}}/{{bin_name}}"
    install -Dm644 "data/{{app_id}}.desktop" "{{apps_dir}}/{{app_id}}.desktop"
    install -Dm644 "data/icons/hicolor/scalable/apps/{{app_id}}-symbolic.svg" "{{icons_dir}}/{{app_id}}-symbolic.svg"

# Remove installed binary, desktop entry, and symbolic icon from PREFIX
uninstall:
    rm -f "{{bin_dir}}/{{bin_name}}"
    rm -f "{{apps_dir}}/{{app_id}}.desktop"
    rm -f "{{icons_dir}}/{{app_id}}-symbolic.svg"

# Regenerate .claude/, .codex/, .opencode/, and opencode.jsonc from canonical .agents/
sync-agents:
    ./scripts/sync-agents.sh

# Verify zero drift across generated agent adapters and forbidden shims
verify-agents:
    ./scripts/sync-agents.sh --check

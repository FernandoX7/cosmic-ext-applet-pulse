# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez

set shell := ["bash", "-euo", "pipefail", "-c"]

bin_name := "cosmic-ext-applet-pulse"
app_id := "io.github.fernandox7.CosmicExtAppletPulse"

default_prefix := if env_var_or_default("HOME", "") != "" { env_var_or_default("HOME", "") + "/.local" } else { "/usr/local" }
PREFIX := env_var_or_default("PREFIX", "")
prefix := if PREFIX != "" { PREFIX } else { default_prefix }
DESTDIR := env_var_or_default("DESTDIR", "")
destdir := DESTDIR

bin_dir := destdir + prefix + "/bin"
apps_dir := destdir + prefix + "/share/applications"
icons_dir := destdir + prefix + "/share/icons/hicolor/scalable/apps"
metainfo_dir := destdir + prefix + "/share/metainfo"

# Auto-enable clang + mold on x86_64 when both are installed locally and caller
# did not override target linker/rustflags. Keeps Flatpak/CI builds portable.
cargo_link_env := if arch() == "x86_64" {
    `if [ -z "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER:-}" ] && [ -z "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS:-}" ] && command -v clang >/dev/null 2>&1 && command -v mold >/dev/null 2>&1; then printf 'env CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-Clink-arg=-fuse-ld=mold'; fi`
} else {
    ""
}

# List available recipes
default:
    @just --list

# Type-check all workspace crates and targets
check:
    {{cargo_link_env}} cargo check --workspace --all-targets

# Run workspace Rust tests, polyglot guardrail unit tests, and i18n catalog audit
test:
    {{cargo_link_env}} cargo test --workspace
    {{cargo_link_env}} cargo test -p pulse-telemetry --all-features
    python3 scripts/test-guard.py
    {{just_executable()}} check-i18n

# Audit Fluent (.ftl) i18n catalogs for parity, plural syntax, byte limits, and UI width budgets
check-i18n:
    python3 scripts/check-i18n.py --require-all

# Run formatting, Clippy (-D warnings), and cargo-deny checks
lint:
    cargo fmt --all -- --check
    {{cargo_link_env}} cargo clippy --workspace --all-targets -- -D warnings
    cargo deny check

# Build debug binary
build:
    {{cargo_link_env}} cargo build --workspace

# Build optimized release binary (fat LTO, stripped, panic=abort)
build-release:
    {{cargo_link_env}} cargo build --release -p {{bin_name}}

# Install release binary, desktop entry, icons, and AppStream metainfo into prefix (~/.local)
install: build-release
    install -Dm755 "target/release/{{bin_name}}" "{{bin_dir}}/{{bin_name}}"
    install -Dm644 "data/{{app_id}}.desktop" "{{apps_dir}}/{{app_id}}.desktop"
    install -Dm644 "data/icons/hicolor/scalable/apps/{{app_id}}.svg" "{{icons_dir}}/{{app_id}}.svg"
    install -Dm644 "data/icons/hicolor/scalable/apps/{{app_id}}-symbolic.svg" "{{icons_dir}}/{{app_id}}-symbolic.svg"
    install -Dm644 "data/{{app_id}}.metainfo.xml" "{{metainfo_dir}}/{{app_id}}.metainfo.xml"

# Remove installed binary, desktop entry, icons, and AppStream metainfo from prefix
uninstall:
    rm -f "{{bin_dir}}/{{bin_name}}"
    rm -f "{{apps_dir}}/{{app_id}}.desktop"
    rm -f "{{icons_dir}}/{{app_id}}.svg"
    rm -f "{{icons_dir}}/{{app_id}}-symbolic.svg"
    rm -f "{{metainfo_dir}}/{{app_id}}.metainfo.xml"

# Build native Debian/Pop!_OS .deb package via cargo-deb
deb:
    {{cargo_link_env}} cargo deb -p {{bin_name}}

# Validate desktop entry and AppStream metainfo.xml
check-metainfo:
    desktop-file-validate "data/{{app_id}}.desktop"
    appstreamcli validate --pedantic --no-net "data/{{app_id}}.metainfo.xml"

# Regenerate packaging/flatpak/cargo-sources.json from Cargo.lock via upstream flatpak-cargo-generator.py
flatpak-sources:
    #!/usr/bin/env bash
    set -euo pipefail
    out="packaging/flatpak/cargo-sources.json"
    mkdir -p "$(dirname "$out")"
    gen_url="https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py"
    tmpdir="$(mktemp -d)"
    trap 'rm -rf "$tmpdir"' EXIT
    gen_script="$tmpdir/flatpak-cargo-generator.py"
    if [ -n "${FLATPAK_CARGO_GENERATOR:-}" ] && [ -f "${FLATPAK_CARGO_GENERATOR}" ]; then
        cp "${FLATPAK_CARGO_GENERATOR}" "$gen_script"
    else
        curl -fsSL "$gen_url" -o "$gen_script"
    fi
    if command -v uv >/dev/null 2>&1; then
        uv run --script "$gen_script" Cargo.lock -o "$out"
    else
        python3 -m venv "$tmpdir/venv"
        "$tmpdir/venv/bin/pip" install --quiet "aiohttp<4.0.0,>=3.9.5" "PyYAML<7.0.0,>=6.0.2" "tomlkit>=0.13.3,<1.0"
        "$tmpdir/venv/bin/python" "$gen_script" Cargo.lock -o "$out"
    fi
    python3 scripts/fix-flatpak-cargo-sources.py Cargo.lock "$out"
    echo "Generated $out"

# Regenerate .claude/, .codex/, .opencode/, and opencode.jsonc from canonical .agents/
sync-agents:
    ./scripts/sync-agents.sh

# Verify zero drift across generated agent adapters and forbidden shims
verify-agents:
    ./scripts/sync-agents.sh --check

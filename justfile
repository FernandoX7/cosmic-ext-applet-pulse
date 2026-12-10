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
ROOTDIR := env_var_or_default("ROOTDIR", "")
rootdir := ROOTDIR
stage_root := trim_end_match(if rootdir != "" { rootdir } else { destdir }, "/")
norm_prefix := trim_end_match(trim_start_match(prefix, "/"), "/")
install_prefix := if stage_root != "" {
    if norm_prefix != "" { stage_root + "/" + norm_prefix } else { stage_root }
} else {
    trim_end_match(prefix, "/")
}

bin_dir := install_prefix + "/bin"
apps_dir := install_prefix + "/share/applications"
icons_dir := install_prefix + "/share/icons/hicolor/scalable/apps"
metainfo_dir := install_prefix + "/share/metainfo"

# Auto-enable clang + mold on x86_64 when both are installed locally and caller
# did not override target linker/rustflags. Keeps Flatpak/CI builds portable.
cargo_link_env := if arch() == "x86_64" {
    `if [ -z "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER:-}" ] && [ -z "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS:-}" ] && command -v clang >/dev/null 2>&1 && command -v mold >/dev/null 2>&1; then printf 'env CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-Clink-arg=-fuse-ld=mold'; fi`
} else {
    ""
}

# Build optimized release binary (default recipe, matches COSMIC Orbit developer flow)
default: build-release

# List available recipes
help:
    @just --list

# Alias for help
list: help

# Type-check all workspace crates and targets
check:
    {{cargo_link_env}} cargo check --workspace --all-targets

# Run workspace Rust tests, polyglot guardrail unit tests, and 11-locale Fluent & docs i18n audits
test:
    {{cargo_link_env}} cargo test --workspace
    {{cargo_link_env}} cargo test -p pulse-telemetry --all-features
    python3 scripts/test-guard.py
    {{just_executable()}} check-i18n
    {{just_executable()}} check-docs-i18n

# Audit Fluent (.ftl) i18n catalogs for parity, plural syntax, byte limits, and UI width budgets
check-i18n:
    python3 scripts/check-i18n.py --require-all

# Audit 11-locale Markdown documentation parity, switchers, links, and trademarks
check-docs-i18n:
    python3 scripts/check-docs-i18n.py --require-all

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

# Vendor Cargo dependencies into vendor.tar (with vendor/config.toml, leaving .cargo/config.toml untouched)
vendor:
    python3 scripts/vendor-offline.py vendor.tar

# Build optimized release binary offline using vendored dependencies (vendor/ or vendor.tar)
build-vendored:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ ! -d vendor ]; then
        if [ -f vendor.tar ]; then
            tar -xf vendor.tar
        else
            echo "ERROR: neither vendor/ nor vendor.tar found — run 'just vendor' first." >&2
            exit 1
        fi
    fi
    if [ -f vendor/config.toml ]; then
        {{cargo_link_env}} cargo build --release --frozen --offline --config vendor/config.toml -p {{bin_name}}
    else
        {{cargo_link_env}} cargo build --release --frozen --offline -p {{bin_name}}
    fi

# Install release binary, desktop entry, icons, and AppStream metainfo into rootdir/DESTDIR + prefix (~/.local)
install:
    #!/usr/bin/env bash
    set -euo pipefail
    target_dir="${CARGO_TARGET_DIR:-target}"
    bin_path="${target_dir}/release/{{bin_name}}"
    if [ ! -x "$bin_path" ]; then
        if [ -f vendor/config.toml ] || [ -f vendor.tar ]; then
            {{just_executable()}} build-vendored
        else
            {{just_executable()}} build-release
        fi
    fi
    install -Dm755 "$bin_path" "{{bin_dir}}/{{bin_name}}"
    install -Dm644 "data/{{app_id}}.desktop" "{{apps_dir}}/{{app_id}}.desktop"
    install -Dm644 "data/icons/hicolor/scalable/apps/{{app_id}}.svg" "{{icons_dir}}/{{app_id}}.svg"
    install -Dm644 "data/icons/hicolor/scalable/apps/{{app_id}}-symbolic.svg" "{{icons_dir}}/{{app_id}}-symbolic.svg"
    install -Dm644 "data/{{app_id}}.metainfo.xml" "{{metainfo_dir}}/{{app_id}}.metainfo.xml"

# Remove installed binary, desktop entry, icons, and AppStream metainfo from rootdir/DESTDIR + prefix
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

# Verify 100% Cargo.lock <-> Flatpak cargo-sources.json parity, Flatpak manifest, and COSMIC Orbit schema
check-flatpak-sources:
    python3 scripts/check-flatpak-sources.py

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

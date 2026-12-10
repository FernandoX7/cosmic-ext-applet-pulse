#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Validate Flatpak Cargo source parity, Flatpak manifest invariants, and COSMIC Orbit schema.

Checks:
1. 100% parity between `Cargo.lock` and `packaging/flatpak/cargo-sources.json`:
   - Every crates.io package (name, version, sha256) matches an archive + checksum entry.
   - Every git dependency (normalized repo URL, commit SHA) matches a git checkout entry.
   - Every distinct git source variant (including multi-rev repos such as libcosmic) has
     a matching `[source.*]` rewrite in inline `cargo/config` pointing to a valid vendor dir.
   - Zero vendor destination collisions across archive and shell copy entries.
2. Least-privilege and offline-lock invariants in `packaging/flatpak/<APP_ID>.json`.
3. COSMIC Orbit submission schema validation on
   `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json`
   (matching `cosmic-ext-orbit.github.io/scripts/sync-projects.py` expectations).
"""

from __future__ import annotations

import collections
import json
import re
import sys
import tomllib
from pathlib import Path, PurePosixPath
from urllib.parse import parse_qs, urlparse

APP_ID = "io.github.fernandox7.CosmicExtAppletPulse"
FLATPAK_SCHEMA_URL = (
    "https://raw.githubusercontent.com/flatpak/flatpak-builder/main/data/"
    "flatpak-manifest.schema.json"
)
CRATES_IO_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
CRATE_URL_RE = re.compile(
    r"^https://static\.crates\.io/crates/([^/]+)/([^/]+)\.crate$"
)
SHELL_CP_RE = re.compile(r'^cp\s+.*?"([^"]+)"\s+"(cargo/vendor[^"]*)"$')
HEX64_RE = re.compile(r"^[0-9a-f]{64}$")
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
ORBIT_ALLOWED_CATEGORIES = {"apps", "applets", "services", "themes", "utilities"}
ORBIT_PREFIX_TO_CATEGORY = {
    "app": "apps",
    "applet": "applets",
    "service": "services",
    "theme": "themes",
    "utility": "utilities",
}
ORBIT_REQUIRED_KEYS = ("category", "name", "description", "repo", "icon", "developer")
ORBIT_ALLOWED_KEYS = set(ORBIT_REQUIRED_KEYS) | {
    "website",
    "license",
    "screenshots",
    "tags",
}
ORBIT_FILENAME_RE = re.compile(
    r"^(app|applet|service|theme|utility)-(github|gitlab|codeberg)-([a-z0-9][a-z0-9._-]*)\.json$"
)


def normalize_repo(url: str) -> str:
    url = url.rstrip("/")
    return url[:-4] if url.endswith(".git") else url


def parse_git_source(source: str) -> tuple[str, dict[str, str], str]:
    """Parse `git+<url>[?<query>]#<commit>` -> (normalized_repo, query_params, commit)."""
    if not source.startswith("git+") or "#" not in source:
        raise ValueError(f"Malformed git source in Cargo.lock: {source!r}")
    rest = source[4:]
    url_part, commit = rest.split("#", 1)
    parsed = urlparse(url_part)
    repo_url = normalize_repo(f"{parsed.scheme}://{parsed.netloc}{parsed.path}")
    qs = {k: v[0] for k, v in parse_qs(parsed.query).items() if v}
    return repo_url, qs, commit


def check_cargo_sources(
    lock_path: Path, sources_path: Path, errors: list[str]
) -> tuple[int, int, int]:
    if not lock_path.is_file():
        errors.append(f"Missing lockfile: {lock_path}")
        return 0, 0, 0
    if not sources_path.is_file():
        errors.append(f"Missing Flatpak cargo sources: {sources_path}")
        return 0, 0, 0

    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    sources = json.loads(sources_path.read_text(encoding="utf-8"))
    if not isinstance(sources, list):
        errors.append(f"{sources_path}: root JSON value must be a list")
        return 0, 0, 0

    # 1. Collect expected crates.io and git packages from Cargo.lock.
    lock_crates: dict[tuple[str, str], str] = {}
    lock_gits: set[tuple[str, str]] = set()
    lock_git_variants: set[tuple[str, tuple[tuple[str, str], ...], str]] = set()
    lock_git_pkgs: set[tuple[str, str, tuple[tuple[str, str], ...], str, str]] = set()

    for pkg in lock.get("package", []):
        src = pkg.get("source", "")
        if not src:
            continue
        if src == CRATES_IO_SOURCE:
            key = (pkg["name"], pkg["version"])
            checksum = pkg.get("checksum", "")
            if not HEX64_RE.match(checksum):
                errors.append(
                    f"Cargo.lock crate {key[0]} {key[1]} has invalid checksum: {checksum!r}"
                )
            lock_crates[key] = checksum
        elif src.startswith("git+"):
            repo_url, qs, commit = parse_git_source(src)
            if not HEX40_RE.match(commit):
                errors.append(
                    f"Cargo.lock git source {src!r} has non-40-hex commit {commit!r}"
                )
            qs_items = tuple(sorted(qs.items()))
            lock_gits.add((repo_url, commit))
            lock_git_variants.add((repo_url, qs_items, commit))
            lock_git_pkgs.add((repo_url, commit, qs_items, pkg["name"], pkg["version"]))
        else:
            errors.append(f"Unexpected Cargo.lock source type: {src!r}")

    # 2. Parse archive, git, checksum, inline Cargo.toml, shell copies, and config entries.
    src_crates: dict[tuple[str, str], tuple[str, str]] = {}
    src_gits: set[tuple[str, str]] = set()
    git_dests: dict[str, tuple[str, str]] = {}
    checksum_inlines: dict[str, str | None] = {}
    inline_cargo_tomls: dict[str, tuple[str, str]] = {}
    shell_copies: list[tuple[str, str]] = []
    dst_counts: collections.Counter[str] = collections.Counter()
    config_contents: str | None = None

    for idx, item in enumerate(sources):
        if not isinstance(item, dict):
            errors.append(f"{sources_path}[{idx}]: entry must be a JSON object")
            continue
        typ = item.get("type")
        if typ == "archive":
            url = item.get("url", "")
            sha256 = item.get("sha256", "")
            dest = item.get("dest", "")
            if item.get("archive-type") != "tar-gzip":
                errors.append(
                    f"{sources_path}[{idx}]: expected archive-type 'tar-gzip', got {item.get('archive-type')!r}"
                )
            m = CRATE_URL_RE.match(url)
            if not m:
                errors.append(f"{sources_path}[{idx}]: unexpected crate archive URL: {url!r}")
                continue
            crate_name, filename_stem = m.group(1), m.group(2)
            expected_prefix = f"{crate_name}-"
            if not filename_stem.startswith(expected_prefix):
                errors.append(
                    f"{sources_path}[{idx}]: archive filename {filename_stem!r} does not start with {expected_prefix!r}"
                )
                continue
            version = filename_stem[len(expected_prefix) :]
            key = (crate_name, version)
            if key in src_crates:
                errors.append(f"{sources_path}: duplicate archive entry for {crate_name} {version}")
            src_crates[key] = (sha256, dest)
            if dest:
                dst_counts[dest] += 1
        elif typ == "git":
            repo = normalize_repo(item.get("url", ""))
            commit = item.get("commit", "")
            dest = item.get("dest", "")
            if not repo or not HEX40_RE.match(commit) or not dest:
                errors.append(f"{sources_path}[{idx}]: malformed git entry: {item!r}")
                continue
            pair = (repo, commit)
            if pair in src_gits:
                errors.append(f"{sources_path}: duplicate git entry for {repo}@{commit}")
            src_gits.add(pair)
            if dest in git_dests:
                errors.append(f"{sources_path}: colliding git dest directory {dest!r}")
            git_dests[dest] = pair
        elif typ == "inline":
            dest = item.get("dest", "")
            fname = item.get("dest-filename", "")
            contents = item.get("contents", "")
            if dest == "cargo" and fname == "config":
                if config_contents is not None:
                    errors.append(f"{sources_path}: duplicate inline cargo/config entry")
                config_contents = contents
            elif fname == ".cargo-checksum.json":
                try:
                    parsed = json.loads(contents)
                    pkg_hash = parsed.get("package")
                    if pkg_hash is None or isinstance(pkg_hash, str):
                        checksum_inlines[dest] = pkg_hash
                    else:
                        errors.append(
                            f"{sources_path}[{idx}]: unexpected .cargo-checksum.json package value at {dest}"
                        )
                except json.JSONDecodeError as exc:
                    errors.append(
                        f"{sources_path}[{idx}]: invalid .cargo-checksum.json at {dest}: {exc}"
                    )
            elif fname == "Cargo.toml":
                try:
                    parsed_toml = tomllib.loads(contents)
                    pkg_tbl = parsed_toml.get("package", {})
                    pname = pkg_tbl.get("name")
                    pver = pkg_tbl.get("version")
                    if isinstance(pname, str) and isinstance(pver, str):
                        inline_cargo_tomls[dest] = (pname, pver)
                    else:
                        errors.append(
                            f"{sources_path}[{idx}]: inline Cargo.toml at {dest} missing [package] name/version"
                        )
                except tomllib.TOMLDecodeError as exc:
                    errors.append(
                        f"{sources_path}[{idx}]: invalid inline Cargo.toml at {dest}: {exc}"
                    )
        elif typ == "shell":
            for cmd in item.get("commands", []):
                if not isinstance(cmd, str) or not cmd.startswith("cp "):
                    continue
                m = SHELL_CP_RE.match(cmd)
                if m:
                    src_dir, dst_dir = m.group(1), m.group(2)
                    shell_copies.append((src_dir, dst_dir))
                    dst_counts[dst_dir] += 1

    # 3. Compare crates.io archives.
    missing_crates = sorted(set(lock_crates) - set(src_crates))
    extra_crates = sorted(set(src_crates) - set(lock_crates))
    for name, ver in missing_crates:
        errors.append(f"Missing crates.io archive in {sources_path}: {name} {ver}")
    for name, ver in extra_crates:
        errors.append(f"Extra crates.io archive in {sources_path} not in Cargo.lock: {name} {ver}")

    for key in sorted(set(lock_crates) & set(src_crates)):
        lock_sha = lock_crates[key]
        src_sha, dest = src_crates[key]
        if lock_sha != src_sha:
            errors.append(
                f"SHA256 mismatch for {key[0]} {key[1]}: Cargo.lock={lock_sha} vs {sources_path}={src_sha}"
            )
        inline_sha = checksum_inlines.get(dest)
        if inline_sha != lock_sha:
            errors.append(
                f"Missing/mismatched .cargo-checksum.json for {key[0]} {key[1]} at {dest}"
            )

    # 4. Compare git checkouts.
    missing_gits = sorted(lock_gits - src_gits)
    extra_gits = sorted(src_gits - lock_gits)
    for repo, commit in missing_gits:
        errors.append(f"Missing git checkout in {sources_path}: {repo}@{commit}")
    for repo, commit in extra_gits:
        errors.append(f"Extra git checkout in {sources_path} not in Cargo.lock: {repo}@{commit}")

    # 5. Check vendor destination collisions.
    for dest, count in sorted(dst_counts.items()):
        if count > 1:
            errors.append(f"Colliding vendor destination in {sources_path}: {dest} ({count}x)")

    # 6. Verify inline cargo/config covers crates.io and every distinct git variant,
    #    and verify every git subcrate from Cargo.lock is copied to the right vendor dir
    #    with matching inline Cargo.toml and .cargo-checksum.json.
    variant_to_vendor_dir: dict[tuple[str, tuple[tuple[str, str], ...]], str] = {}
    if config_contents is None:
        errors.append(f"{sources_path}: missing inline cargo/config entry")
    else:
        cfg = tomllib.loads(config_contents)
        cfg_sources = cfg.get("source", {})
        crates_io_cfg = cfg_sources.get("crates-io", {})
        replace_crates = crates_io_cfg.get("replace-with")
        if not replace_crates or replace_crates not in cfg_sources:
            errors.append(
                f"{sources_path}: cargo/config [source.crates-io] missing valid replace-with target"
            )

        for repo_url, qs_items, commit in sorted(lock_git_variants):
            qs = dict(qs_items)
            matched_dir: str | None = None
            for _sname, sval in cfg_sources.items():
                if not isinstance(sval, dict) or "git" not in sval:
                    continue
                if normalize_repo(sval["git"]) != repo_url:
                    continue
                entry_qs = {k: sval[k] for k in ("rev", "tag", "branch") if k in sval}
                if entry_qs == qs:
                    target = sval.get("replace-with")
                    if target and target in cfg_sources and isinstance(cfg_sources[target].get("directory"), str):
                        matched_dir = cfg_sources[target]["directory"].rstrip("/")
                        break
            if matched_dir is None:
                errors.append(
                    f"{sources_path}: cargo/config has no [source.*] mapping for git variant "
                    f"{repo_url} {qs} ({commit[:7]}) — run scripts/fix-flatpak-cargo-sources.py"
                )
            else:
                variant_to_vendor_dir[(repo_url, qs_items)] = matched_dir

        actual_git_pkgs: set[tuple[str, str, str, str, str]] = set()
        for src_dir, dst_dir in shell_copies:
            matched_pair: tuple[str, str] | None = None
            for gdest, pair in git_dests.items():
                gdest_clean = gdest.rstrip("/")
                if src_dir == gdest_clean or src_dir.startswith(gdest_clean + "/"):
                    matched_pair = pair
                    break
            if matched_pair is None:
                errors.append(
                    f"{sources_path}: shell copy source {src_dir!r} does not match any git checkout dest"
                )
                continue
            pkg_meta = inline_cargo_tomls.get(dst_dir)
            if pkg_meta is None:
                errors.append(
                    f"{sources_path}: missing inline Cargo.toml for vendored git crate at {dst_dir!r}"
                )
                continue
            if dst_dir not in checksum_inlines:
                errors.append(
                    f"{sources_path}: missing inline .cargo-checksum.json for vendored git crate at {dst_dir!r}"
                )
                continue
            vendor_parent = str(PurePosixPath(dst_dir).parent)
            actual_git_pkgs.add(
                (matched_pair[0], matched_pair[1], pkg_meta[0], pkg_meta[1], vendor_parent)
            )

        expected_git_pkgs: set[tuple[str, str, str, str, str]] = set()
        for repo_url, commit, qs_items, pname, pver in lock_git_pkgs:
            vdir = variant_to_vendor_dir.get((repo_url, qs_items))
            if vdir is not None:
                expected_git_pkgs.add((repo_url, commit, pname, pver, vdir))

        for repo_url, commit, pname, pver, vdir in sorted(expected_git_pkgs - actual_git_pkgs):
            errors.append(
                f"Missing/misrouted git package in {sources_path}: "
                f"{pname} {pver} ({repo_url}@{commit[:7]}) expected under {vdir}/"
            )
        for repo_url, commit, pname, pver, vdir in sorted(actual_git_pkgs - expected_git_pkgs):
            errors.append(
                f"Extra/misrouted git package in {sources_path}: "
                f"{pname} {pver} ({repo_url}@{commit[:7]}) under {vdir}/"
            )

    return len(lock_crates), len(lock_gits), len(lock_git_pkgs)


def check_flatpak_manifest(manifest_path: Path, errors: list[str]) -> None:
    if not manifest_path.is_file():
        errors.append(f"Missing Flatpak manifest: {manifest_path}")
        return
    data = json.loads(manifest_path.read_text(encoding="utf-8"))
    if data.get("$schema") != FLATPAK_SCHEMA_URL:
        errors.append(
            f"{manifest_path}: expected $schema={FLATPAK_SCHEMA_URL!r}, got {data.get('$schema')!r}"
        )
    if data.get("id") != APP_ID:
        errors.append(f"{manifest_path}: expected id={APP_ID!r}, got {data.get('id')!r}")
    if data.get("runtime") != "org.freedesktop.Platform":
        errors.append(
            f"{manifest_path}: expected runtime='org.freedesktop.Platform', got {data.get('runtime')!r}"
        )
    if data.get("runtime-version") != "25.08":
        errors.append(
            f"{manifest_path}: expected runtime-version='25.08', got {data.get('runtime-version')!r}"
        )
    if data.get("base") != "com.system76.Cosmic.BaseApp":
        errors.append(f"{manifest_path}: unexpected base={data.get('base')!r}")
    if data.get("base-version") != "stable":
        errors.append(
            f"{manifest_path}: expected base-version='stable', got {data.get('base-version')!r}"
        )
    if data.get("sdk") != "org.freedesktop.Sdk":
        errors.append(
            f"{manifest_path}: expected sdk='org.freedesktop.Sdk', got {data.get('sdk')!r}"
        )
    if "org.freedesktop.Sdk.Extension.rust-stable" not in data.get("sdk-extensions", []):
        errors.append(
            f"{manifest_path}: sdk-extensions must include 'org.freedesktop.Sdk.Extension.rust-stable'"
        )
    env_map = data.get("build-options", {}).get("env", {})
    if env_map.get("CARGO_NET_OFFLINE") != "true":
        errors.append(f"{manifest_path}: build-options.env.CARGO_NET_OFFLINE must be 'true'")

    finish_args = data.get("finish-args", [])
    required_finish_args = (
        "--socket=wayland",
        "--device=dri",
        "--filesystem=xdg-config/cosmic:ro",
        f"--filesystem=xdg-config/cosmic/{APP_ID}:create",
    )
    for req in required_finish_args:
        if req not in finish_args:
            errors.append(f"{manifest_path}: missing required finish-arg {req!r}")

    forbidden_prefixes = (
        "--device=all",
        "--filesystem=host",
        "--filesystem=home",
        "--filesystem=/",
        "--filesystem=/sys",
        "--socket=x11",
        "--socket=fallback-x11",
    )
    forbidden_exact = {
        "--talk-name=org.freedesktop.Notifications",
        "--system-talk-name=org.freedesktop.UPower",
    }
    for arg in finish_args:
        if arg in forbidden_exact:
            errors.append(f"{manifest_path}: forbidden finish-arg {arg!r}")
            continue
        for bad in forbidden_prefixes:
            if arg.startswith(bad):
                errors.append(f"{manifest_path}: forbidden finish-arg {arg!r}")

    modules = data.get("modules", [])
    if not modules or not isinstance(modules, list):
        errors.append(f"{manifest_path}: missing modules list")
        return
    mod = modules[0]
    sources = mod.get("sources", [])
    if "cargo-sources.json" not in sources:
        errors.append(f"{manifest_path}: module sources must reference 'cargo-sources.json'")
    cmds = mod.get("build-commands", [])
    if not any("--locked" in c and "cargo --offline fetch" in c for c in cmds):
        errors.append(f"{manifest_path}: build-commands must invoke cargo --offline fetch --locked")
    if not any("--locked" in c and "cargo --offline build" in c for c in cmds):
        errors.append(f"{manifest_path}: build-commands must invoke cargo --offline build --locked")
    license_dir = f"/app/share/licenses/{APP_ID}"
    for lic_file in ("LICENSE-GPL-3.0", "LICENSE-MPL-2.0", "NOTICE"):
        target_lic = f"{license_dir}/{lic_file}"
        if not any(lic_file in c and target_lic in c for c in cmds):
            errors.append(
                f"{manifest_path}: build-commands must install {lic_file} into {target_lic}"
            )


def check_cosmic_orbit_manifest(
    repo_root: Path, orbit_path: Path, errors: list[str]
) -> None:
    if not orbit_path.is_file():
        errors.append(f"Missing COSMIC Orbit manifest: {orbit_path}")
        return

    fname_match = ORBIT_FILENAME_RE.match(orbit_path.name)
    if not fname_match:
        errors.append(
            f"{orbit_path.name}: filename must match <type>-<host>-<owner>-<repo>.json"
        )
    else:
        prefix_kind, file_host, file_slug = fname_match.groups()
    data = json.loads(orbit_path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        errors.append(f"{orbit_path}: root JSON value must be an object")
        return

    unknown_keys = sorted(set(data.keys()) - ORBIT_ALLOWED_KEYS)
    if unknown_keys:
        errors.append(f"{orbit_path}: unexpected keys {unknown_keys}")

    for key in ORBIT_REQUIRED_KEYS:
        val = data.get(key)
        if not isinstance(val, str) or not val.strip():
            errors.append(f"{orbit_path}: required non-empty string field {key!r} missing/empty")

    category = data.get("category", "")
    if category not in ORBIT_ALLOWED_CATEGORIES:
        errors.append(
            f"{orbit_path}: category {category!r} not in {sorted(ORBIT_ALLOWED_CATEGORIES)}"
        )
    if fname_match:
        expected_category = ORBIT_PREFIX_TO_CATEGORY.get(prefix_kind)
        if expected_category and category != expected_category:
            errors.append(
                f"{orbit_path}: filename prefix '{prefix_kind}-' requires category {expected_category!r}"
            )

    name = data.get("name", "")
    if "cosmic" in name.lower():
        errors.append(
            f"{orbit_path}: display name {name!r} violates System76 TRADEMARK.md §5 (must not contain COSMIC)"
        )

    desc = data.get("description", "")
    if len(desc) < 20 or len(desc) > 300:
        errors.append(
            f"{orbit_path}: description length {len(desc)} outside recommended 20..300 char range"
        )
    if "COSMIC" in desc and "COSMIC™" not in desc:
        errors.append(f"{orbit_path}: description mentions COSMIC without trademark symbol COSMIC™")

    repo_owner_repo: tuple[str, str] | None = None
    repo = data.get("repo", "")
    parsed_repo = urlparse(repo)
    if parsed_repo.scheme != "https" or not parsed_repo.netloc:
        errors.append(f"{orbit_path}: repo must be an https:// URL, got {repo!r}")
    elif repo.endswith("/") or repo.endswith(".git"):
        errors.append(f"{orbit_path}: repo URL must not have trailing '/' or '.git': {repo!r}")
    else:
        parts = [p for p in parsed_repo.path.split("/") if p]
        if len(parts) != 2:
            errors.append(f"{orbit_path}: repo URL must point to <owner>/<repo>, got {repo!r}")
        else:
            repo_owner_repo = (parts[0].lower(), parts[1].lower())
            if fname_match:
                host_slug = parsed_repo.netloc.lower().split(".")[0]
                expected_slug = f"{parts[0].lower()}-{parts[1].lower()}"
                if host_slug != file_host or expected_slug != file_slug:
                    errors.append(
                        f"{orbit_path}: repo {parsed_repo.netloc}/{parts[0]}/{parts[1]} "
                        f"does not match filename {file_host}-{file_slug}"
                    )

    icon = data.get("icon", "")
    parsed_icon = urlparse(icon)
    if parsed_icon.scheme != "https" or not parsed_icon.netloc:
        errors.append(f"{orbit_path}: icon must be an https:// URL, got {icon!r}")
    elif not parsed_icon.path.lower().endswith((".svg", ".png")):
        errors.append(f"{orbit_path}: icon URL must point to an .svg or .png asset: {icon!r}")
    elif parsed_icon.netloc == "raw.githubusercontent.com":
        icon_parts = [p for p in parsed_icon.path.split("/") if p]
        # Format: /<owner>/<repo>/<ref>/<path...>
        if len(icon_parts) < 4:
            errors.append(f"{orbit_path}: malformed raw.githubusercontent.com icon URL: {icon!r}")
        else:
            if repo_owner_repo is not None and (
                icon_parts[0].lower(),
                icon_parts[1].lower(),
            ) != repo_owner_repo:
                errors.append(
                    f"{orbit_path}: icon URL owner/repo {icon_parts[0]}/{icon_parts[1]} "
                    f"does not match repo {repo_owner_repo[0]}/{repo_owner_repo[1]}"
                )
            local_rel = Path(*icon_parts[3:])
            if not (repo_root / local_rel).is_file():
                errors.append(
                    f"{orbit_path}: icon URL targets {local_rel}, which does not exist in repository"
                )


def main() -> int:
    repo_root = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd().resolve()
    errors: list[str] = []

    lock_path = repo_root / "Cargo.lock"
    sources_path = repo_root / "packaging/flatpak/cargo-sources.json"
    manifest_path = repo_root / f"packaging/flatpak/{APP_ID}.json"
    orbit_path = (
        repo_root
        / "packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json"
    )

    crate_count, git_count, git_pkg_count = check_cargo_sources(lock_path, sources_path, errors)
    check_flatpak_manifest(manifest_path, errors)
    check_cosmic_orbit_manifest(repo_root, orbit_path, errors)

    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    print(
        f"OK: Flatpak cargo-sources.json has 100% parity with Cargo.lock "
        f"({crate_count} crates.io archives, {git_count} git checkouts / {git_pkg_count} git packages, 0 collisions), "
        f"Flatpak manifest hardened, and COSMIC Orbit schema valid."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Create an offline vendor.tar archive (with vendor/config.toml) for distro builds.

Handles multi-revision Git repositories in Cargo.lock (such as workspace-pinned
`libcosmic?rev=3479b2fd...` alongside transitive `libcosmic#772881a0` via
`cosmic-panel-config`) by isolating secondary Git revisions into dedicated
`vendor/_git-<slug>/` directory sources inside `vendor/config.toml`, without
modifying `Cargo.toml`, `Cargo.lock`, or the portable `.cargo/config.toml`.
"""

from __future__ import annotations

import collections
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path
from urllib.parse import parse_qs, urlparse

CRATES_IO_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"


def normalize_repo(url: str) -> str:
    url = url.rstrip("/")
    return url[:-4] if url.endswith(".git") else url


def parse_git_source(source: str) -> tuple[str, dict[str, str], str]:
    rest = source[4:]
    url_part, commit = rest.split("#", 1)
    parsed = urlparse(url_part)
    repo_url = normalize_repo(f"{parsed.scheme}://{parsed.netloc}{parsed.path}")
    qs = {k: v[0] for k, v in parse_qs(parsed.query).items() if v}
    return repo_url, qs, commit


def vendor_git_subset(
    tmp: Path,
    tag: str,
    repo_url: str,
    commit: str,
    pkgs: list[tuple[str, str]],
    patch_paths: dict[str, Path] | None = None,
) -> tuple[subprocess.CompletedProcess[str], Path, Path]:
    stub = tmp / f"stub-{tag}"
    (stub / "src").mkdir(parents=True)
    (stub / "src/lib.rs").write_text("", encoding="utf-8")
    dep_lines = [
        f'dep_{i} = {{ package = "{pname}", git = "{repo_url}", rev = "{commit}", default-features = false }}'
        for i, (pname, _pver) in enumerate(sorted(pkgs))
    ]
    toml_txt = (
        '[package]\nname = "vendor-stub"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n'
        + "\n".join(dep_lines)
        + "\n"
    )
    if patch_paths:
        toml_txt += f'\n[patch."{repo_url}"]\n'
        for pname, pdir in sorted(patch_paths.items()):
            toml_txt += f'{pname} = {{ path = "{pdir}" }}\n'
    (stub / "Cargo.toml").write_text(toml_txt, encoding="utf-8")
    sv = tmp / f"sv-{tag}"
    res = subprocess.run(
        [
            "cargo",
            "vendor",
            "--offline",
            "--manifest-path",
            str(stub / "Cargo.toml"),
            str(sv),
        ],
        capture_output=True,
        text=True,
    )
    return res, stub / "Cargo.lock", sv


def verified_commit_packages(stub_lock: Path, repo_url: str, commit: str) -> set[tuple[str, str]]:
    if not stub_lock.is_file():
        return set()
    data = tomllib.loads(stub_lock.read_text(encoding="utf-8"))
    matched: set[tuple[str, str]] = set()
    for pkg in data.get("package", []):
        src = pkg.get("source", "")
        if not src.startswith("git+"):
            continue
        p_repo, _qs, p_commit = parse_git_source(src)
        if p_repo == repo_url and p_commit == commit:
            matched.add((pkg["name"], pkg["version"]))
    return matched


def main() -> int:
    repo_root = Path.cwd().resolve()
    lock_path = repo_root / "Cargo.lock"
    out_tar = repo_root / (sys.argv[1] if len(sys.argv) > 1 else "vendor.tar")

    if not lock_path.is_file():
        sys.stderr.write(f"ERROR: missing {lock_path}\n")
        return 1

    # Ensure Cargo cache has every crates.io archive and git checkout from Cargo.lock.
    fetch = subprocess.run(["cargo", "fetch", "--locked"], cwd=repo_root)
    if fetch.returncode != 0:
        return fetch.returncode

    cargo_home = Path(os.environ.get("CARGO_HOME") or (Path.home() / ".cargo"))
    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))

    crate_cache: dict[str, Path] = {}
    cache_root = cargo_home / "registry/cache"
    if cache_root.is_dir():
        for p in cache_root.rglob("*.crate"):
            crate_cache[p.name] = p

    crates_io_pkgs: list[tuple[str, str, str]] = []
    git_groups: dict[
        tuple[str, tuple[tuple[str, str], ...], str], list[tuple[str, str]]
    ] = collections.defaultdict(list)
    repo_variants: dict[str, set[tuple[tuple[str, str], ...], str]] = (
        collections.defaultdict(set)
    )

    for pkg in lock.get("package", []):
        src = pkg.get("source", "")
        if not src:
            continue
        if src == CRATES_IO_SOURCE:
            crates_io_pkgs.append((pkg["name"], pkg["version"], pkg["checksum"]))
        elif src.startswith("git+"):
            repo_url, qs, commit = parse_git_source(src)
            qs_key = tuple(sorted(qs.items()))
            git_groups[(repo_url, qs_key, commit)].append((pkg["name"], pkg["version"]))
            repo_variants[repo_url].add((qs_key, commit))
        else:
            sys.stderr.write(f"ERROR: unsupported Cargo.lock source: {src!r}\n")
            return 1

    primary_variants = {
        repo_url: sorted(variants, key=lambda v: (0 if v[0] else 1, v[1]))[0]
        for repo_url, variants in repo_variants.items()
    }

    with tempfile.TemporaryDirectory(prefix="pulse-vendor-") as tmp_str:
        tmp = Path(tmp_str)
        vendor_dir = tmp / "vendor"
        vendor_dir.mkdir()

        # 1. Extract and SHA-256 verify all crates.io archives.
        for name, ver, checksum in sorted(crates_io_pkgs):
            fname = f"{name}-{ver}.crate"
            cpath = crate_cache.get(fname)
            if cpath is None:
                sys.stderr.write(
                    f"ERROR: cached crate {fname} not found under {cache_root}\n"
                )
                return 1
            actual_sha = hashlib.sha256(cpath.read_bytes()).hexdigest()
            if actual_sha != checksum:
                sys.stderr.write(
                    f"ERROR: SHA-256 mismatch for {fname}: expected {checksum}, got {actual_sha}\n"
                )
                return 1
            dst = vendor_dir / f"{name}-{ver}"
            dst.mkdir()
            prefix = f"{name}-{ver}/"
            with tarfile.open(cpath, "r:gz") as tf:
                for member in tf.getmembers():
                    if not member.name.startswith(prefix):
                        continue
                    rel = member.name[len(prefix) :]
                    if not rel or rel.startswith("/") or ".." in Path(rel).parts:
                        continue
                    member.name = rel
                    if member.islnk() and member.linkname.startswith(prefix):
                        member.linkname = member.linkname[len(prefix) :]
                    tf.extract(member, dst, filter="data")
            (dst / ".cargo-checksum.json").write_text(
                json.dumps({"files": {}, "package": checksum}) + "\n", encoding="utf-8"
            )

        # 2. Vendor each Git checkout via Cargo's own manifest resolver, isolating secondary revs.
        config_blocks = [
            "[source.vendored-sources]",
            'directory = "vendor"',
            "",
            "[source.crates-io]",
            'replace-with = "vendored-sources"',
        ]

        used_slugs: set[str] = set()
        used_sections: set[str] = set()

        for (repo_url, qs_key, commit), pkgs in sorted(git_groups.items()):
            qs = dict(qs_key)
            is_primary = (qs_key, commit) == primary_variants[repo_url]
            collides_with_primary = any(
                (vendor_dir / f"{pname}-{pver}").exists() for pname, pver in pkgs
            )
            repo_name = repo_url.rsplit("/", 1)[-1]
            base_slug = f"{repo_name}-{commit[:7]}"
            slug = base_slug
            suffix = 2
            while slug in used_slugs:
                slug = f"{base_slug}-{suffix}"
                suffix += 1
            used_slugs.add(slug)

            if is_primary and not collides_with_primary and repo_url not in used_sections:
                target_dir = vendor_dir
                source_target = "vendored-sources"
                section_name = repo_url
            else:
                target_dir = vendor_dir / f"_git-{slug}"
                target_dir.mkdir(parents=True, exist_ok=True)
                source_target = f"vendored-sources-{slug}"
                base_section = f"{repo_url}#{commit[:7]}"
                section_name = base_section
                sec_suffix = 2
                while section_name in used_sections:
                    section_name = f"{base_section}-{sec_suffix}"
                    sec_suffix += 1
                config_blocks.extend(
                    [
                        "",
                        f"[source.{source_target}]",
                        f'directory = "vendor/_git-{slug}"',
                    ]
                )
            used_sections.add(section_name)

            wanted = set(pkgs)
            copied: dict[tuple[str, str], Path] = {}

            def harvest(sv: Path, stub_lock: Path, allowed: set[tuple[str, str]]) -> None:
                verified = verified_commit_packages(stub_lock, repo_url, commit)
                for sub in sv.iterdir():
                    ct = sub / "Cargo.toml"
                    if not ct.is_file():
                        continue
                    meta = tomllib.loads(ct.read_text(encoding="utf-8")).get("package", {})
                    key = (meta.get("name"), meta.get("version"))
                    if key in allowed and key in verified and key not in copied:
                        dst = target_dir / f"{key[0]}-{key[1]}"
                        if dst.exists():
                            raise RuntimeError(f"Vendor collision at {dst}")
                        shutil.copytree(sub, dst)
                        copied[key] = dst

            res, stub_lock, sv = vendor_git_subset(
                tmp, f"{slug}-{len(qs)}", repo_url, commit, pkgs
            )
            if res.returncode == 0:
                harvest(sv, stub_lock, wanted)
            else:
                remaining: list[tuple[str, str]] = []
                for i, item in enumerate(sorted(pkgs)):
                    r1, l1, sv1 = vendor_git_subset(
                        tmp, f"{slug}-one-{i}", repo_url, commit, [item]
                    )
                    if r1.returncode == 0:
                        harvest(sv1, l1, wanted)
                    else:
                        remaining.append(item)
                if remaining:
                    patch_map = {k[0]: path for k, path in copied.items()}
                    r2, l2, sv2 = vendor_git_subset(
                        tmp,
                        f"{slug}-rem",
                        repo_url,
                        commit,
                        remaining,
                        patch_paths=patch_map,
                    )
                    if r2.returncode != 0:
                        sys.stderr.write(
                            f"ERROR: failed to vendor {repo_url}@{commit[:7]}:\n{r2.stderr}\n"
                        )
                        return 1
                    harvest(sv2, l2, set(remaining))

            missing = wanted - set(copied)
            if missing:
                sys.stderr.write(
                    f"ERROR: missing vendored git crates for {repo_url}@{commit[:7]}: {sorted(missing)}\n"
                )
                return 1

            config_blocks.extend(
                [
                    "",
                    f'[source."{section_name}"]',
                    f'git = "{repo_url}"',
                    f'replace-with = "{source_target}"',
                ]
            )
            for key_name in ("rev", "tag", "branch"):
                if key_name in qs:
                    config_blocks.append(f'{key_name} = "{qs[key_name]}"')

        (vendor_dir / "config.toml").write_text(
            "\n".join(config_blocks) + "\n", encoding="utf-8"
        )

        # 3. Pack vendor/ (including vendor/config.toml) into vendor.tar.
        tmp_tar = tmp / "vendor.tar"
        with tarfile.open(tmp_tar, "w") as out_tf:
            out_tf.add(vendor_dir, arcname="vendor")
        out_tar.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(tmp_tar), str(out_tar))

    print(
        f"Created {out_tar.name} ({len(crates_io_pkgs)} crates.io crates, "
        f"{len(git_groups)} git checkouts, portable .cargo/config.toml untouched)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

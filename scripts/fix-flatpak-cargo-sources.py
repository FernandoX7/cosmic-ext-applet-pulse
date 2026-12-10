#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Post-process flatpak-cargo-generator.py output for multi-rev git repos.

Upstream `flatpak-cargo-generator.py` keys `[source."<url>"]` by repository URL
without distinguishing multiple distinct git refspecs of the same repo (for
example, a workspace-pinned `libcosmic?rev=3479b2fd...` alongside a transitive
unpinned `libcosmic#772881a0...` from `cosmic-panel-config`). It also copies
shared workspace subcrates from both checkouts into the same `cargo/vendor/<crate>`
destination, causing colliding `cp -r` commands and an unmapped git source in
offline Flatpak builds.

This script routes secondary checkouts of any multi-refspec git repository into
isolated `cargo/vendor-<slug>/` directories with dedicated `[source.*]` entries
in `cargo/config`, guaranteeing zero vendor collisions and clean
`cargo --offline --locked` resolution.
"""

from __future__ import annotations

import collections
import json
import re
import sys
import tomllib
from pathlib import Path
from urllib.parse import parse_qs, urlparse


def normalize_repo(url: str) -> str:
    return url[:-4] if url.endswith(".git") else url


def parse_git_source(source: str) -> tuple[str, dict[str, str], str]:
    """Parse `git+<url>[?<query>]#<commit>` -> (repo_url, query_params, commit)."""
    assert source.startswith("git+"), f"expected git+ source, got {source!r}"
    rest = source[4:]
    url_part, commit = rest.split("#", 1)
    parsed = urlparse(url_part)
    repo_url = f"{parsed.scheme}://{parsed.netloc}{parsed.path}"
    qs = {k: v[0] for k, v in parse_qs(parsed.query).items() if v}
    return repo_url, qs, commit


def main() -> int:
    if len(sys.argv) != 3:
        sys.stderr.write(
            f"Usage: {sys.argv[0]} <Cargo.lock> <cargo-sources.json>\n"
        )
        return 2

    lock_path = Path(sys.argv[1])
    sources_path = Path(sys.argv[2])

    with lock_path.open("rb") as f:
        lock = tomllib.load(f)

    # Group distinct git sources in Cargo.lock by normalized repo URL.
    repo_variants: dict[str, dict[str, tuple[str, dict[str, str], str]]] = (
        collections.defaultdict(dict)
    )
    for pkg in lock.get("package", []):
        src = pkg.get("source", "")
        if not src.startswith("git+"):
            continue
        repo_url, qs, commit = parse_git_source(src)
        norm = normalize_repo(repo_url)
        repo_variants[norm][src] = (repo_url, qs, commit)

    sources: list[dict] = json.loads(sources_path.read_text(encoding="utf-8"))

    # Locate the generated `cargo/config` inline entry.
    config_idx = None
    for i, item in enumerate(sources):
        if (
            item.get("type") == "inline"
            and item.get("dest") == "cargo"
            and item.get("dest-filename") == "config"
        ):
            config_idx = i
            break
    if config_idx is None:
        sys.stderr.write("ERROR: could not find inline cargo/config entry\n")
        return 1

    config_toml = tomllib.loads(sources[config_idx]["contents"])
    config_sources = config_toml.get("source", {})

    # Map commit -> git checkout dest dir from `{"type": "git"}` entries.
    commit_to_dest: dict[str, str] = {}
    for item in sources:
        if item.get("type") == "git" and "commit" in item and "dest" in item:
            commit_to_dest[item["commit"]] = item["dest"]

    # Determine which git variants already have a matching [source.*] block in
    # `cargo/config`, and collect secondary variants that need isolated vendor dirs.
    extra_config_blocks: list[str] = []
    # checkout_dest_prefix -> (vendor_dir, crate_rewrite_count)
    isolated_checkouts: dict[str, str] = {}

    for norm_repo, variants in sorted(repo_variants.items()):
        if len(variants) <= 1:
            continue

        for _src, (repo_url, qs, commit) in sorted(variants.items()):
            # Check if an existing [source.*] entry already matches this exact (git, rev/tag/branch).
            matched = False
            for _sname, sval in config_sources.items():
                if not isinstance(sval, dict) or "git" not in sval:
                    continue
                if normalize_repo(sval["git"]) != norm_repo:
                    continue
                entry_qs = {
                    k: sval[k]
                    for k in ("rev", "tag", "branch")
                    if k in sval
                }
                if entry_qs == qs:
                    matched = True
                    break
            if matched:
                continue

            checkout_dest = commit_to_dest.get(commit)
            if not checkout_dest:
                sys.stderr.write(
                    f"ERROR: no git checkout entry in {sources_path} for commit {commit}\n"
                )
                return 1

            slug = Path(checkout_dest).name  # e.g. libcosmic-772881a
            vendor_dir = f"cargo/vendor-{slug}"
            vendor_source_name = f"vendored-sources-{slug}"
            git_source_name = f"{normalize_repo(repo_url)}#{commit[:7]}"

            isolated_checkouts[checkout_dest] = vendor_dir

            if vendor_source_name not in config_sources:
                block_lines = [
                    f"[source.{vendor_source_name}]",
                    f'directory = "{vendor_dir}"',
                    "",
                    f'[source."{git_source_name}"]',
                    f'git = "{normalize_repo(repo_url)}"',
                    f'replace-with = "{vendor_source_name}"',
                ]
                for key in ("rev", "tag", "branch"):
                    if key in qs:
                        block_lines.append(f'{key} = "{qs[key]}"')
                extra_config_blocks.append("\n".join(block_lines))

    # Rewrite shell cp + adjacent Cargo.toml / .cargo-checksum.json inline entries
    # for every isolated secondary git checkout.
    cp_re = re.compile(
        r'^cp -r --reflink=auto "([^"]+)" "(cargo/vendor/[^"]+)"$'
    )
    rewritten_crates = 0
    idx = 0
    while idx < len(sources):
        item = sources[idx]
        if item.get("type") == "shell":
            cmds = item.get("commands", [])
            if len(cmds) == 1:
                m = cp_re.match(cmds[0])
                if m:
                    src_path, dst_path = m.group(1), m.group(2)
                    for checkout_dest, vendor_dir in isolated_checkouts.items():
                        prefix = checkout_dest.rstrip("/") + "/"
                        if src_path.startswith(prefix):
                            crate_dir_name = Path(dst_path).name
                            new_dst = f"{vendor_dir}/{crate_dir_name}"
                            item["commands"] = [
                                f'mkdir -p "{vendor_dir}"',
                                f'cp -r --reflink=auto "{src_path}" "{new_dst}"',
                            ]
                            # Update matching adjacent inline Cargo.toml & .cargo-checksum.json.
                            j = idx + 1
                            while j < len(sources):
                                nxt = sources[j]
                                if (
                                    nxt.get("type") == "inline"
                                    and nxt.get("dest") == dst_path
                                    and nxt.get("dest-filename")
                                    in {"Cargo.toml", ".cargo-checksum.json"}
                                ):
                                    nxt["dest"] = new_dst
                                    j += 1
                                else:
                                    break
                            rewritten_crates += 1
                            break
        idx += 1

    if extra_config_blocks:
        base_cfg = sources[config_idx]["contents"].rstrip()
        sources[config_idx]["contents"] = (
            base_cfg + "\n\n" + "\n\n".join(extra_config_blocks) + "\n"
        )

    # Final invariant check: assert zero colliding vendor destinations.
    dst_counts: collections.Counter[str] = collections.Counter()
    for item in sources:
        if item.get("type") == "archive" and "dest" in item:
            dst_counts[item["dest"]] += 1
        elif item.get("type") == "shell":
            for cmd in item.get("commands", []):
                if not cmd.startswith("cp "):
                    continue
                m = re.search(r'"(cargo/vendor[^"]*)"$', cmd)
                if m:
                    dst_counts[m.group(1)] += 1

    collisions = {d: c for d, c in dst_counts.items() if c > 1}
    if collisions:
        sys.stderr.write(
            f"ERROR: remaining vendor destination collisions: {collisions}\n"
        )
        return 1

    sources_path.write_text(
        json.dumps(sources, indent=4) + "\n", encoding="utf-8"
    )
    print(
        f"OK: normalized {sources_path} "
        f"(isolated {len(isolated_checkouts)} multi-rev git checkout(s), "
        f"rewrote {rewritten_crates} crate vendor triplet(s), 0 collisions)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

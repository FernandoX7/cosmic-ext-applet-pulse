#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
#
# Polyglot PostToolUse auto-formatter for Rust files (.rs).
# Supports agy, Claude Code, Codex, and Grok JSON payloads on stdin.

set -euo pipefail

payload="$(cat)"

parsed="$(
  printf '%s' "$payload" | python3 -c '
import json, sys

raw = sys.stdin.read().strip()
if not raw:
    print("other\t")
    raise SystemExit(0)

try:
    data = json.loads(raw)
except Exception:
    print("other\t")
    raise SystemExit(0)

if not isinstance(data, dict):
    print("other\t")
    raise SystemExit(0)

is_agy = isinstance(data.get("toolCall"), dict)
harness = "agy" if is_agy else "other"

args = {}
if is_agy:
    args = data["toolCall"].get("args") or {}
elif isinstance(data.get("toolInput"), dict):
    args = data["toolInput"]
elif isinstance(data.get("tool_input"), dict):
    args = data["tool_input"]

path = ""
if isinstance(args, dict):
    for key in ("Path", "path", "file_path", "FilePath", "TargetFile", "target_file"):
        val = args.get(key)
        if isinstance(val, str) and val.strip():
            path = val.strip()
            break

print(f"{harness}\t{path}")
' 2>/dev/null || printf 'other\t'
)"

IFS=$'\t' read -r harness target_path <<< "$parsed"

if [[ -n "${target_path:-}" && "$target_path" == *.rs && -f "$target_path" ]]; then
  if command -v rustfmt >/dev/null 2>&1; then
    rustfmt --edition 2024 "$target_path" >/dev/null 2>&1 || true
  fi
fi

if [[ "${harness:-}" == "agy" ]]; then
  printf '{}\n'
fi

exit 0

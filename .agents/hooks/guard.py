#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Polyglot PreToolUse guardrail for Pulse (cosmic-ext-applet-pulse).

Supports stdin/stdout/exit-code protocols across:
- agy (Antigravity CLI/IDE/2.0): {"toolCall": {"name": ..., "args": {...}}}
  -> exit 0 + JSON {"decision": "deny", "reason": "..."} or {"decision": "allow"}
- grok (Grok Build): {"toolName": ..., "toolInput": {...}, "toolInputTruncated": bool}
  -> fail-safe deny when toolInputTruncated is true; exit 2 + stderr on deny
- claude & codex: {"tool_name": ..., "tool_input": {...}}
  -> exit 2 + stderr on deny, exit 0 on allow
"""

from __future__ import annotations

import json
import os
import re
import shlex
import sys
from typing import Any

SHELL_TOOLS = {
    "run_command",
    "bash",
    "shell",
    "exec_command",
    "run_terminal_command",
    "terminal",
}

PATH_KEYS = (
    "Path",
    "path",
    "file_path",
    "FilePath",
    "TargetFile",
    "target_file",
    "filename",
    "file",
)

TEXT_KEYS = (
    "Content",
    "content",
    "Replacement",
    "replacement",
    "ReplacementContent",
    "CodeContent",
    "new_string",
    "new_str",
    "new_text",
    "text",
    "patch",
    "diff",
    "input",
)

SECRET_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    (
        "private key block",
        re.compile(r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----"),
    ),
    (
        "GitHub personal/app token",
        re.compile(r"\b(?:gh[pous]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b"),
    ),
    (
        "AWS access key ID",
        re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    ),
    (
        "API secret key (sk-/xai-)",
        re.compile(r"\b(?:sk-(?:ant-|proj-)?[A-Za-z0-9_-]{20,}|xai-[A-Za-z0-9_-]{20,})\b"),
    ),
    (
        "Google API key",
        re.compile(r"\bAIza[0-9A-Za-z_-]{35}\b"),
    ),
    (
        "Slack token",
        re.compile(r"\bxox[baprs]-[0-9A-Za-z-]{10,}\b"),
    ),
]

WGPU_PATTERN = re.compile(
    r"""(?ix)
    (?:["'](?:no-)?wgpu["'])
    | (?:^\s*wgpu(?:\.[a-z0-9_-]+)?\s*=)
    | (?:\[(?:workspace\.)?dependencies\.wgpu\])
    """,
    re.MULTILINE,
)

ZBUS_LINE_PATTERN = re.compile(r"^\s*zbus\s*=\s*(.+)$", re.MULTILINE)
ZBUS_TABLE_HEADER_PATTERN = re.compile(
    r"^\s*\[(?:workspace\.)?(?:dev-|build-)?dependencies\.zbus\]\s*$",
    re.MULTILINE,
)

TELEMETRY_SUBPROCESS_PATTERN = re.compile(
    r"\b(?:(?:std|tokio)::process::Command|Command::new)\b"
)


def detect_harness(payload: dict[str, Any]) -> tuple[str, str, Any]:
    """Return (harness, tool_name, tool_args)."""
    if isinstance(payload.get("toolCall"), dict):
        tc = payload["toolCall"]
        return ("agy", str(tc.get("name", "")), tc.get("args", {}))

    if (
        "toolInputTruncated" in payload
        or "toolName" in payload
        or "toolInput" in payload
    ):
        name = str(payload.get("toolName") or payload.get("tool_name") or "")
        args = payload.get("toolInput")
        if args is None:
            args = payload.get("tool_input", {})
        return ("grok", name, args)

    name = str(payload.get("tool_name", ""))
    args = payload.get("tool_input", {})
    return ("claude_codex", name, args)


def emit_decision(harness: str, allow: bool, reason: str = "") -> int:
    """Emit protocol-specific response and return process exit code."""
    if harness == "agy":
        if allow:
            sys.stdout.write(json.dumps({"decision": "allow"}) + "\n")
        else:
            sys.stdout.write(json.dumps({"decision": "deny", "reason": reason}) + "\n")
        return 0

    if allow:
        return 0

    sys.stderr.write(f"Blocked by Pulse guardrail: {reason}\n")
    return 2


def extract_file_operations(tool_name: str, args: Any) -> list[tuple[str, str]]:
    """Extract (file_path, new_text) pairs from tool arguments (including apply_patch)."""
    ops: list[tuple[str, str]] = []

    if isinstance(args, str):
        if tool_name.lower() == "apply_patch" or "*** Update File:" in args or "*** Add File:" in args:
            return parse_apply_patch(args)
        return ops

    if not isinstance(args, dict):
        return ops

    patch_str = args.get("patch") or args.get("input")
    if isinstance(patch_str, str) and (
        "*** Update File:" in patch_str or "*** Add File:" in patch_str
    ):
        ops.extend(parse_apply_patch(patch_str))

    path = ""
    for key in PATH_KEYS:
        val = args.get(key)
        if isinstance(val, str) and val.strip():
            path = val.strip()
            break

    chunks: list[str] = []
    for key in TEXT_KEYS:
        val = args.get(key)
        if isinstance(val, str):
            chunks.append(val)

    for list_key in ("Edits", "edits", "ReplacementChunks", "chunks"):
        entries = args.get(list_key)
        if isinstance(entries, list):
            for item in entries:
                if isinstance(item, dict):
                    for subkey in (
                        "Replacement",
                        "replacement",
                        "ReplacementContent",
                        "new_string",
                        "new_str",
                        "new_text",
                    ):
                        subval = item.get(subkey)
                        if isinstance(subval, str):
                            chunks.append(subval)

    if path or chunks:
        ops.append((path, "\n".join(chunks)))

    return ops


def parse_apply_patch(patch_text: str) -> list[tuple[str, str]]:
    """Parse Codex apply_patch envelopes into (path, added_lines) pairs."""
    ops: list[tuple[str, str]] = []
    current_path = ""
    added_lines: list[str] = []

    for line in patch_text.splitlines():
        if line.startswith("*** Update File: ") or line.startswith("*** Add File: "):
            if current_path:
                ops.append((current_path, "\n".join(added_lines)))
            current_path = line.split(": ", 1)[1].strip()
            added_lines = []
        elif line.startswith("*** Move to: "):
            current_path = line.split(": ", 1)[1].strip()
        elif line.startswith("*** "):
            if current_path:
                ops.append((current_path, "\n".join(added_lines)))
                current_path = ""
                added_lines = []
        elif line.startswith("+") and not line.startswith("+++"):
            added_lines.append(line[1:])

    if current_path:
        ops.append((current_path, "\n".join(added_lines)))

    return ops


def strip_toml_comments(text: str) -> str:
    """Remove TOML line comments (# ...) outside quotes for clean inspection."""
    out_lines: list[str] = []
    for line in text.splitlines():
        in_single = False
        in_double = False
        escaped = False
        cut = len(line)
        for idx, ch in enumerate(line):
            if escaped:
                escaped = False
                continue
            if ch == "\\" and in_double:
                escaped = True
                continue
            if ch == "'" and not in_double:
                in_single = not in_single
            elif ch == '"' and not in_single:
                in_double = not in_double
            elif ch == "#" and not in_single and not in_double:
                cut = idx
                break
        out_lines.append(line[:cut])
    return "\n".join(out_lines)


def check_cargo_toml(text: str) -> str | None:
    """Enforce zero-wgpu/no-wgpu and tokio-only zbus rules on Cargo.toml content."""
    clean = strip_toml_comments(text)

    if WGPU_PATTERN.search(clean):
        return (
            "Forbidden Cargo.toml dependency/feature: 'wgpu' and nonexistent "
            "'no-wgpu' are prohibited in Pulse."
        )

    for match in ZBUS_LINE_PATTERN.finditer(clean):
        rhs = match.group(1).strip()
        # Reject explicit default-features = true anywhere on zbus
        if re.search(r"default-features\s*=\s*true", rhs):
            return (
                "Forbidden Cargo.toml zbus config: default-features must be false "
                "(prevents duplicate async-io + blocking thread pool)."
            )
        # Allow workspace inheritance: zbus = { workspace = true, ... }
        if re.search(r"workspace\s*=\s*true", rhs):
            continue
        # Otherwise require default-features = false
        if not re.search(r"default-features\s*=\s*false", rhs):
            return (
                "Forbidden Cargo.toml zbus config: zbus MUST specify "
                "`default-features = false` (with `features = [\"tokio\"]`) or "
                "inherit from workspace."
            )

    for match in ZBUS_TABLE_HEADER_PATTERN.finditer(clean):
        # Inspect lines following the table header until the next [section]
        tail = clean[match.end() :]
        next_sec = re.search(r"^\s*\[", tail, re.MULTILINE)
        block = tail[: next_sec.start()] if next_sec else tail
        if re.search(r"default-features\s*=\s*true", block):
            return (
                "Forbidden Cargo.toml [dependencies.zbus] config: "
                "default-features must be false."
            )
        if not re.search(r"workspace\s*=\s*true", block) and not re.search(
            r"default-features\s*=\s*false", block
        ):
            return (
                "Forbidden Cargo.toml [dependencies.zbus] config: "
                "zbus MUST specify `default-features = false`."
            )

    return None


def strip_rust_line_comments(text: str) -> str:
    """Remove Rust line comments (// ...) outside double-quoted strings."""
    out_lines: list[str] = []
    for line in text.splitlines():
        in_double = False
        escaped = False
        cut = len(line)
        idx = 0
        while idx < len(line):
            ch = line[idx]
            if escaped:
                escaped = False
                idx += 1
                continue
            if ch == "\\" and in_double:
                escaped = True
                idx += 1
                continue
            if ch == '"':
                in_double = not in_double
            elif (
                ch == "/"
                and not in_double
                and idx + 1 < len(line)
                and line[idx + 1] == "/"
            ):
                cut = idx
                break
            idx += 1
        out_lines.append(line[:cut])
    return "\n".join(out_lines)


def check_telemetry_subprocess(path: str, text: str) -> str | None:
    """Forbid subprocess spawning in crates/pulse-telemetry while allowing applet System Monitor launch."""
    norm = path.replace("\\", "/")
    is_telemetry_rs = (
        norm.endswith(".rs")
        and (
            norm.startswith("crates/pulse-telemetry/")
            or "/crates/pulse-telemetry/" in norm
        )
    )
    if not is_telemetry_rs:
        return None

    clean = strip_rust_line_comments(text)
    if TELEMETRY_SUBPROCESS_PATTERN.search(clean):
        return (
            "Policy violation: spawning subprocesses (Command) is strictly forbidden in "
            "crates/pulse-telemetry (telemetry collection must stay 100% read-only in-process; "
            "only user-clicked cosmic-monitor / flatpak-spawn launch in crates/cosmic-ext-applet-pulse "
            "is permitted)."
        )
    return None


def check_secrets(path: str, text: str) -> str | None:
    """Block writing secrets or .env credential files."""
    base = os.path.basename(path)
    if base == ".env" or (
        base.startswith(".env.")
        and base not in {".env.example", ".env.sample", ".env.template"}
    ):
        return f"Writing secret environment file '{base}' is blocked."

    for label, pattern in SECRET_PATTERNS:
        if pattern.search(text):
            return f"Potential secret detected ({label}); refusing to write credentials."

    return None


def check_shell_command(command: str) -> str | None:
    """Block destructive shell commands and policy-violating mutations."""
    # Split into shell segments on control operators
    segments = re.split(r"(?:&&|\|\||[;\n|])", command)

    for seg in segments:
        seg_stripped = seg.strip()
        if not seg_stripped:
            continue

        try:
            tokens = shlex.split(seg_stripped, comments=True)
        except ValueError:
            tokens = seg_stripped.split()

        if not tokens:
            continue

        # Drop leading env assignments (KEY=VALUE) and wrappers (sudo, env, command)
        idx = 0
        while idx < len(tokens):
            tok = tokens[idx]
            if re.match(r"^[A-Za-z_][A-Za-z0-9_]*=.*", tok):
                idx += 1
            elif tok in {"env", "command", "builtin", "nohup", "time"}:
                idx += 1
            else:
                break
        cmd_tokens = tokens[idx:]
        if not cmd_tokens:
            continue

        exe = os.path.basename(cmd_tokens[0])
        rest = cmd_tokens[1:]

        # 1. Block `rm -rf` / `rm -fr` / `rm -r -f` / `rm --recursive --force`
        if exe == "rm":
            has_recursive = False
            has_force = False
            for arg in rest:
                if arg == "--":
                    break
                if arg in {"--recursive"}:
                    has_recursive = True
                elif arg in {"--force"}:
                    has_force = True
                elif arg.startswith("-") and not arg.startswith("--"):
                    flags = arg[1:]
                    if "r" in flags or "R" in flags:
                        has_recursive = True
                    if "f" in flags:
                        has_force = True
            if has_recursive and has_force:
                return "Destructive shell command blocked: `rm -rf` is prohibited."

        # 2. Block `git push --force` / `git push -f`
        if exe == "git":
            subcmd_idx = None
            i = 0
            while i < len(rest):
                tok = rest[i]
                if tok in {"-C", "-c", "--git-dir", "--work-tree"}:
                    i += 2
                    continue
                if tok.startswith("-"):
                    i += 1
                    continue
                subcmd_idx = i
                break
            if subcmd_idx is not None and rest[subcmd_idx] == "push":
                push_args = rest[subcmd_idx + 1 :]
                for arg in push_args:
                    if arg == "--":
                        break
                    if arg == "--force" or (
                        arg.startswith("-")
                        and not arg.startswith("--")
                        and "f" in arg[1:]
                    ):
                        return (
                            "Destructive git command blocked: `git push --force` / `-f` "
                            "is prohibited."
                        )

        # 3. Block `cargo add` introducing wgpu/no-wgpu or default-feature zbus
        if exe == "cargo" and rest and rest[0] == "add":
            add_args = rest[1:]
            if any(
                a in {"wgpu", "no-wgpu"} or "wgpu" in a.split(",")
                for a in add_args
            ):
                return "Policy violation: adding 'wgpu' or 'no-wgpu' via `cargo add` is prohibited."
            if "zbus" in add_args and "--no-default-features" not in add_args:
                return (
                    "Policy violation: `cargo add zbus` MUST include "
                    "`--no-default-features` and `--features tokio`."
                )

    # 4. Block shell commands writing X-HostWaylandDisplay into .desktop files
    if re.search(r"x-hostwaylanddisplay", command, re.IGNORECASE) and (
        ".desktop" in command
        and re.search(r"(?:>|>>|\btee\b|\bsed\s+-i|\bperl\s+-i)", command)
    ):
        return (
            "Policy violation: writing X-HostWaylandDisplay into a .desktop file "
            "is prohibited."
        )

    # 5. Block shell commands containing hardcoded secrets
    secret_err = check_secrets("", command)
    if secret_err:
        return secret_err

    return None


def evaluate(payload: dict[str, Any]) -> tuple[str, bool, str]:
    """Evaluate a PreToolUse hook payload and return (harness, allow, reason)."""
    harness, tool_name, args = detect_harness(payload)

    # Fail-safe for Grok (or any harness) truncated tool inputs
    if payload.get("toolInputTruncated") is True:
        return (
            harness,
            False,
            "Fail-safe deny: toolInputTruncated is true; refusing uninspectable tool input.",
        )

    lower_tool = tool_name.lower()

    # Inspect shell commands
    if lower_tool in SHELL_TOOLS:
        command = ""
        if isinstance(args, dict):
            for key in ("CommandLine", "command", "cmd", "script"):
                val = args.get(key)
                if isinstance(val, str):
                    command = val
                    break
        elif isinstance(args, str):
            command = args

        if command:
            err = check_shell_command(command)
            if err:
                return (harness, False, err)
        return (harness, True, "")

    # Inspect file writes / edits / patches
    for path, text in extract_file_operations(tool_name, args):
        base = os.path.basename(path)

        # 1. Block X-HostWaylandDisplay in .desktop files
        if path.endswith(".desktop") and re.search(
            r"x-hostwaylanddisplay", text, re.IGNORECASE
        ):
            return (
                harness,
                False,
                "Policy violation: X-HostWaylandDisplay is forbidden in Pulse .desktop entries.",
            )

        # 2. Block wgpu / no-wgpu & default-feature zbus in Cargo.toml
        if base == "Cargo.toml":
            err = check_cargo_toml(text)
            if err:
                return (harness, False, err)

        # 3. Block subprocess spawning in crates/pulse-telemetry (applet System Monitor launch allowed)
        subproc_err = check_telemetry_subprocess(path, text)
        if subproc_err:
            return (harness, False, subproc_err)

        # 4. Block secrets and .env writes
        secret_err = check_secrets(path, text)
        if secret_err:
            return (harness, False, secret_err)

    return (harness, True, "")


def main() -> int:
    raw = sys.stdin.read().strip()
    if not raw:
        return 0

    try:
        payload = json.loads(raw)
    except json.JSONDecodeError as exc:
        sys.stderr.write(f"Blocked by Pulse guardrail: invalid JSON payload ({exc})\n")
        return 2

    if not isinstance(payload, dict):
        sys.stderr.write("Blocked by Pulse guardrail: expected JSON object payload\n")
        return 2

    harness, allow, reason = evaluate(payload)
    return emit_decision(harness, allow, reason)


if __name__ == "__main__":
    raise SystemExit(main())

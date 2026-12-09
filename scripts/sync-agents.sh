#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
#
# Synchronizes canonical `.agents/` definitions into thin harness adapters:
#   - .claude/{settings.json,skills/* (relative symlinks),agents/*.md}
#   - .codex/{config.toml,hooks.json,agents/*.toml}
#   - .opencode/agents/*.md
#   - opencode.jsonc (DeepSeek V4 Pro / Flash)
#
# Usage:
#   scripts/sync-agents.sh          # regenerate all thin adapters
#   scripts/sync-agents.sh --check  # verify zero drift (CI / just verify-agents)

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="sync"

if [[ "${1:-}" == "--check" ]]; then
  MODE="check"
elif [[ -n "${1:-}" ]]; then
  echo "Usage: $0 [--check]" >&2
  exit 2
fi

export REPO_ROOT MODE

python3 - <<'PY'
import json
import os
import re
import sys
from pathlib import Path

root = Path(os.environ["REPO_ROOT"])
mode = os.environ["MODE"]
agents_dir = root / ".agents"

errors: list[str] = []


def fail(msg: str) -> None:
    errors.append(msg)


def parse_frontmatter(path: Path) -> tuple[dict[str, object], str]:
    raw = path.read_text(encoding="utf-8")
    if not raw.startswith("---\n"):
        raise ValueError(f"{path}: missing YAML frontmatter")
    end = raw.find("\n---\n", 4)
    if end == -1:
        raise ValueError(f"{path}: unterminated YAML frontmatter")
    fm_block = raw[4:end]
    body = raw[end + 5 :].lstrip("\n")

    meta: dict[str, object] = {}
    lines = fm_block.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip() or line.lstrip().startswith("#"):
            i += 1
            continue
        if ":" not in line:
            i += 1
            continue
        key, val = line.split(":", 1)
        key = key.strip()
        val = val.strip()
        if val in {">-", ">", "|-", "|"}:
            folded: list[str] = []
            i += 1
            while i < len(lines) and (lines[i].startswith("  ") or not lines[i].strip()):
                folded.append(lines[i].strip())
                i += 1
            meta[key] = " ".join(part for part in folded if part)
            continue
        if val.startswith("[") and val.endswith("]"):
            inner = val[1:-1].strip()
            items = [x.strip().strip("\"'") for x in inner.split(",") if x.strip()]
            meta[key] = items
        elif val.lower() in {"true", "false"}:
            meta[key] = val.lower() == "true"
        else:
            meta[key] = val.strip("\"'")
        i += 1

    return meta, body


def map_claude_tools(agy_tools: list[str]) -> str:
    mapped: list[str] = []
    table = {
        "read_file": ["Read", "Glob", "Grep"],
        "edit_file": ["Edit"],
        "write_file": ["Write"],
        "run_command": ["Bash"],
        "search_web": ["WebSearch", "WebFetch"],
    }
    for tool in agy_tools:
        for out in table.get(tool, []):
            if out not in mapped:
                mapped.append(out)
    return ", ".join(mapped)


def is_readonly_agent(agy_tools: list[str]) -> bool:
    return "edit_file" not in agy_tools and "write_file" not in agy_tools


def toml_escape_basic(value: str) -> str:
    return value.replace("\\", "\\\\").replace('"', '\\"')


def toml_multiline(value: str) -> str:
    safe = value.replace('"""', '\\"\\"\\"')
    if not safe.endswith("\n"):
        safe += "\n"
    return f'"""\n{safe}"""'


def yaml_quote(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


# 1. Enforce forbidden drift files & AGENTS.md budget
agents_md = root / "AGENTS.md"
if not agents_md.is_file():
    fail("Missing root AGENTS.md")
else:
    size = agents_md.stat().st_size
    if size >= 10_000:
        fail(f"AGENTS.md is {size} bytes; must stay strictly under 10,000 bytes (Grok limit).")

if (root / "CLAUDE.md").exists() or (root / "CLAUDE.md").is_symlink():
    fail("Forbidden CLAUDE.md shim detected (causes Grok double-loading; Claude Code reads AGENTS.md natively).")

if (root / ".grok" / "hooks").exists():
    fail("Forbidden .grok/hooks/ directory detected (Grok already loads .claude/settings.json; never duplicate hooks).")

# 2. Discover canonical skills and agents
skills_root = agents_dir / "skills"
canonical_skills = sorted(
    p.name for p in skills_root.iterdir() if p.is_dir() and (p / "SKILL.md").is_file()
)

agents_src_root = agents_dir / "agents"
canonical_agents: list[tuple[str, dict[str, object], str]] = []
for md_path in sorted(agents_src_root.glob("*.md")):
    meta, body = parse_frontmatter(md_path)
    name = str(meta.get("name") or md_path.stem)
    canonical_agents.append((name, meta, body))

# 3. Build desired generated files map (relative path -> content)
desired_files: dict[Path, str] = {}

# 3a. .claude/settings.json
claude_settings = {
    "hooks": {
        "PreToolUse": [
            {
                "matcher": "Bash|Edit|MultiEdit|Write|NotebookEdit",
                "hooks": [
                    {
                        "type": "command",
                        "command": 'python3 "${CLAUDE_PROJECT_DIR:-.}/.agents/hooks/guard.py"',
                        "timeout": 10,
                    }
                ],
            }
        ],
        "PostToolUse": [
            {
                "matcher": "Edit|MultiEdit|Write",
                "hooks": [
                    {
                        "type": "command",
                        "command": '"${CLAUDE_PROJECT_DIR:-.}/.agents/hooks/post-edit-fmt.sh"',
                        "timeout": 15,
                    }
                ],
            }
        ],
    }
}
desired_files[Path(".claude/settings.json")] = json.dumps(claude_settings, indent=2) + "\n"

# 3b. .claude/agents/*.md
for name, meta, body in canonical_agents:
    desc = str(meta.get("description", ""))
    tools = [str(t) for t in (meta.get("tools") or [])]
    claude_tools = map_claude_tools(tools)
    content = (
        "---\n"
        f"name: {name}\n"
        f"description: {yaml_quote(desc)}\n"
        f"tools: {claude_tools}\n"
        "---\n\n"
        f"<!-- Generated by scripts/sync-agents.sh from .agents/agents/{name}.md — do not edit by hand. -->\n\n"
        f"{body.rstrip()}\n"
    )
    desired_files[Path(f".claude/agents/{name}.md")] = content

# 3c. .codex/config.toml
desired_files[Path(".codex/config.toml")] = (
    "# Generated by scripts/sync-agents.sh from canonical .agents/ — do not edit by hand.\n\n"
    "[features]\n"
    "hooks = true\n"
)

# 3d. .codex/hooks.json
codex_hooks = {
    "hooks": {
        "PreToolUse": [
            {
                "matcher": "Bash|apply_patch|write_file|edit_file|shell|exec_command",
                "hooks": [
                    {
                        "type": "command",
                        "command": "python3 .agents/hooks/guard.py",
                        "timeout": 10,
                    }
                ],
            }
        ],
        "PostToolUse": [
            {
                "matcher": "apply_patch|write_file|edit_file",
                "hooks": [
                    {
                        "type": "command",
                        "command": "./.agents/hooks/post-edit-fmt.sh",
                        "timeout": 15,
                    }
                ],
            }
        ],
    }
}
desired_files[Path(".codex/hooks.json")] = json.dumps(codex_hooks, indent=2) + "\n"

# 3e. .codex/agents/*.toml
for name, meta, body in canonical_agents:
    desc = str(meta.get("description", ""))
    tools = [str(t) for t in (meta.get("tools") or [])]
    sandbox = "read-only" if is_readonly_agent(tools) else "workspace-write"
    content = (
        f"# Generated by scripts/sync-agents.sh from .agents/agents/{name}.md — do not edit by hand.\n"
        f'name = "{toml_escape_basic(name)}"\n'
        f'description = "{toml_escape_basic(desc)}"\n'
        f'sandbox_mode = "{sandbox}"\n'
        f"developer_instructions = {toml_multiline(body.rstrip())}\n"
    )
    desired_files[Path(f".codex/agents/{name}.toml")] = content

# 3f. .opencode/agents/*.md
for name, meta, body in canonical_agents:
    desc = str(meta.get("description", ""))
    tools = [str(t) for t in (meta.get("tools") or [])]
    readonly = is_readonly_agent(tools)
    model_id = (
        "deepseek/deepseek-v4-flash" if readonly else "deepseek/deepseek-v4-pro"
    )
    edit_perm = "deny" if readonly else "allow"
    content = (
        "---\n"
        f"description: {yaml_quote(desc)}\n"
        "mode: subagent\n"
        f"model: {yaml_quote(model_id)}\n"
        "permission:\n"
        f"  edit: {edit_perm}\n"
        "  bash: allow\n"
        "---\n\n"
        f"<!-- Generated by scripts/sync-agents.sh from .agents/agents/{name}.md — do not edit by hand. -->\n\n"
        f"{body.rstrip()}\n"
    )
    desired_files[Path(f".opencode/agents/{name}.md")] = content

# 3g. Root opencode.jsonc (DeepSeek V4 Pro / Flash)
desired_files[Path("opencode.jsonc")] = """// Generated by scripts/sync-agents.sh from canonical .agents/ — do not edit by hand.
{
  "$schema": "https://opencode.ai/config.json",
  // Primary reasoning/coding model and fast lightweight model (DeepSeek V4 Pro / Flash)
  "model": "deepseek/deepseek-v4-pro",
  "small_model": "deepseek/deepseek-v4-flash",
  "instructions": [
    "AGENTS.md"
  ],
  "provider": {
    "deepseek": {
      "options": {
        "apiKey": "{env:DEEPSEEK_API_KEY}"
      }
    }
  }
}
"""

# 4. Build desired relative symlinks (.claude/skills/<name> -> ../../.agents/skills/<name>)
desired_symlinks: dict[Path, str] = {
    Path(f".claude/skills/{skill}"): f"../../.agents/skills/{skill}"
    for skill in canonical_skills
}

# 5. Apply or verify regular generated files
managed_dirs = [
    Path(".claude/agents"),
    Path(".codex/agents"),
    Path(".opencode/agents"),
]

if mode == "sync":
    for rel_path, content in desired_files.items():
        abs_path = root / rel_path
        abs_path.parent.mkdir(parents=True, exist_ok=True)
        abs_path.write_text(content, encoding="utf-8")

    # Remove stale files in managed generated directories
    for rel_dir in managed_dirs:
        abs_dir = root / rel_dir
        abs_dir.mkdir(parents=True, exist_ok=True)
        expected_names = {
            p.name for p in desired_files if p.parent == rel_dir
        }
        for existing in abs_dir.iterdir():
            if existing.name not in expected_names:
                existing.unlink()

    # Sync .claude/skills relative symlinks
    claude_skills_dir = root / ".claude/skills"
    claude_skills_dir.mkdir(parents=True, exist_ok=True)
    for rel_link, target in desired_symlinks.items():
        abs_link = root / rel_link
        if abs_link.is_symlink():
            if os.readlink(abs_link) != target:
                abs_link.unlink()
                abs_link.symlink_to(target)
        elif abs_link.exists():
            fail(f"Refusing to overwrite non-symlink at {rel_link}")
        else:
            abs_link.symlink_to(target)

    expected_skill_links = {p.name for p in desired_symlinks}
    for existing in claude_skills_dir.iterdir():
        if existing.name not in expected_skill_links:
            if existing.is_symlink():
                existing.unlink()
            else:
                fail(f"Unexpected non-symlink entry in .claude/skills/: {existing.name}")
else:
    for rel_path, expected in desired_files.items():
        abs_path = root / rel_path
        if not abs_path.is_file():
            fail(f"Missing generated file: {rel_path}")
            continue
        actual = abs_path.read_text(encoding="utf-8")
        if actual != expected:
            fail(f"Drift detected in generated file: {rel_path} (run `just sync-agents`)")

    for rel_dir in managed_dirs:
        abs_dir = root / rel_dir
        if not abs_dir.is_dir():
            fail(f"Missing generated directory: {rel_dir}")
            continue
        expected_names = {
            p.name for p in desired_files if p.parent == rel_dir
        }
        for existing in abs_dir.iterdir():
            if existing.name not in expected_names:
                fail(f"Stale generated file: {rel_dir / existing.name}")

    claude_skills_dir = root / ".claude/skills"
    if not claude_skills_dir.is_dir():
        fail("Missing directory: .claude/skills")
    else:
        for rel_link, expected_target in desired_symlinks.items():
            abs_link = root / rel_link
            if not abs_link.is_symlink():
                fail(f"Expected relative symlink at {rel_link} -> {expected_target}")
                continue
            actual_target = os.readlink(abs_link)
            if actual_target != expected_target:
                fail(
                    f"Symlink drift at {rel_link}: expected '{expected_target}', got '{actual_target}'"
                )
            if not (abs_link / "SKILL.md").is_file():
                fail(f"Broken skill symlink: {rel_link}")

        expected_skill_links = {p.name for p in desired_symlinks}
        for existing in claude_skills_dir.iterdir():
            if existing.name not in expected_skill_links:
                fail(f"Stale entry in .claude/skills/: {existing.name}")

if errors:
    for err in errors:
        print(f"ERROR: {err}", file=sys.stderr)
    sys.exit(1)

if mode == "sync":
    print(
        f"Synced {len(canonical_skills)} skills and {len(canonical_agents)} agents "
        f"({len(desired_files)} files, {len(desired_symlinks)} symlinks)."
    )
else:
    print(
        f"OK: zero drift across {len(canonical_skills)} skills, "
        f"{len(canonical_agents)} agents, {len(desired_files)} files, "
        f"and {len(desired_symlinks)} symlinks."
    )
PY

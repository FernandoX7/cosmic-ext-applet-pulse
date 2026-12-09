---
name: maintain-agent-docs
description: >-
  Keep root AGENTS.md, canonical .agents/ customizations (skills, agents, hooks),
  and generated multi-harness adapters (.claude, .codex, .opencode, opencode.jsonc)
  accurate and zero-drift. Use whenever architecture, invariants, recipes, or
  agent configs change.
---

# Maintaining Agent Documentation & Multi-Harness Adapters

Follow the **Living Context Rule** from root `AGENTS.md`: documentation and harness configuration stay synchronized with the codebase in the same commit.

## 1. Source of Truth vs Generated Adapters

- **Edit ONLY canonical sources:**
  - `AGENTS.md` (must stay `< 10 KB` / `< 10,000` chars; **NEVER** create `CLAUDE.md`).
  - `.agents/skills/<name>/SKILL.md`
  - `.agents/agents/<name>.md` (snake_case tool names for `agy`)
  - `.agents/hooks.json` (named groups, CWD = `.agents/`, matching CLI & IDE tool names)
  - `.agents/hooks/guard.py` and `.agents/hooks/post-edit-fmt.sh`
  - `scripts/sync-agents.sh`
- **NEVER hand-edit generated outputs:**
  - `.claude/settings.json`, `.claude/skills/*` (relative symlinks `../../.agents/skills/*`), `.claude/agents/*.md`
  - `.codex/config.toml`, `.codex/hooks.json`, `.codex/agents/*.toml`
  - `.opencode/agents/*.md`, `opencode.jsonc`
- **NEVER create `.grok/hooks/`:** Grok loads `.claude/settings.json` natively via vendor compatibility; duplicating hooks causes double execution.

## 2. Sync & Verification Workflow

1. Update `AGENTS.md` and/or canonical files in `.agents/`.
2. Regenerate all thin adapters:
   ```bash
   just sync-agents
   ```
3. Verify zero drift and structural invariants:
   ```bash
   just verify-agents
   ```
4. Verify `AGENTS.md` size stays under 10,000 bytes (`wc -c AGENTS.md`).
5. Run the polyglot `guard.py` unit test suite via `just test` (covers `agy`, `claude`, `codex`, and `grok` payloads, including `toolInputTruncated: true`).
6. Smoke-test local harness discovery when modifying agent or hook schemas:
   - `agy agents`
   - `codex features list`
   - `ls -la .claude/skills/`
   - `opencode debug agents`

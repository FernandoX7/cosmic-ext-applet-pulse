#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Unit tests for the polyglot PreToolUse guardrail (.agents/hooks/guard.py)."""

from __future__ import annotations

import json
import subprocess
import sys
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
GUARD_SCRIPT = REPO_ROOT / ".agents" / "hooks" / "guard.py"


def run_guard(payload: dict) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(GUARD_SCRIPT)],
        input=json.dumps(payload),
        text=True,
        capture_output=True,
        check=False,
    )


class GuardPolyglotTests(unittest.TestCase):
    # --- agy (exit 0 + JSON allow/deny) ---

    def test_agy_blocks_desktop_x_host_wayland_display(self) -> None:
        payload = {
            "hookEventName": "PreToolUse",
            "toolCall": {
                "id": "call_1",
                "name": "write_file",
                "args": {
                    "Path": "data/io.github.fernandox7.CosmicExtAppletPulse.desktop",
                    "Content": "[Desktop Entry]\nName=Pulse\nX-HostWaylandDisplay=true\n",
                },
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0, res.stderr)
        out = json.loads(res.stdout)
        self.assertEqual(out["decision"], "deny")
        self.assertIn("X-HostWaylandDisplay", out["reason"])

    def test_agy_blocks_cargo_wgpu_and_no_wgpu(self) -> None:
        for bad_feat in ('features = ["applet", "wgpu"]', 'features = ["applet", "no-wgpu"]'):
            payload = {
                "hookEventName": "PreToolUse",
                "toolCall": {
                    "id": "call_2",
                    "name": "edit_file",
                    "args": {
                        "Path": "Cargo.toml",
                        "Replacement": f'libcosmic = {{ {bad_feat} }}',
                    },
                },
            }
            res = run_guard(payload)
            self.assertEqual(res.returncode, 0, res.stderr)
            out = json.loads(res.stdout)
            self.assertEqual(out["decision"], "deny")
            self.assertIn("wgpu", out["reason"].lower())

    def test_agy_ide_multi_replace_blocks_default_zbus(self) -> None:
        payload = {
            "hookEventName": "PreToolUse",
            "toolCall": {
                "id": "call_3",
                "name": "multi_replace_file_content",
                "args": {
                    "TargetFile": "crates/pulse-telemetry/Cargo.toml",
                    "ReplacementChunks": [
                        {"ReplacementContent": 'zbus = "6"'},
                    ],
                },
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0, res.stderr)
        out = json.loads(res.stdout)
        self.assertEqual(out["decision"], "deny")
        self.assertIn("zbus", out["reason"].lower())

    def test_agy_allows_valid_cargo_toml(self) -> None:
        payload = {
            "hookEventName": "PreToolUse",
            "toolCall": {
                "id": "call_4",
                "name": "write_file",
                "args": {
                    "Path": "Cargo.toml",
                    "Content": (
                        '[workspace.dependencies]\n'
                        'zbus = { version = "6", default-features = false, features = ["tokio"] }\n'
                    ),
                },
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0, res.stderr)
        out = json.loads(res.stdout)
        self.assertEqual(out["decision"], "allow")

    def test_agy_blocks_rm_rf(self) -> None:
        payload = {
            "hookEventName": "PreToolUse",
            "toolCall": {
                "id": "call_5",
                "name": "run_command",
                "args": {"CommandLine": "rm -rf /tmp/some-dir"},
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0)
        out = json.loads(res.stdout)
        self.assertEqual(out["decision"], "deny")
        self.assertIn("rm -rf", out["reason"])

    # --- grok (exit 2 + stderr on deny, fail-safe on toolInputTruncated: true) ---

    def test_grok_fails_closed_when_tool_input_truncated(self) -> None:
        payload = {
            "hookEventName": "pre_tool_use",
            "hook_event_name": "PreToolUse",
            "toolName": "write_file",
            "toolInput": {
                "path": "crates/pulse-telemetry/src/lib.rs",
                "content": "// benign prefix [truncated]",
            },
            "toolInputTruncated": True,
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 2)
        self.assertIn("toolInputTruncated", res.stderr)

    def test_grok_blocks_git_push_force(self) -> None:
        payload = {
            "hookEventName": "pre_tool_use",
            "hook_event_name": "PreToolUse",
            "toolName": "run_terminal_command",
            "toolInput": {"command": "git push --force origin main"},
            "toolInputTruncated": False,
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 2)
        self.assertIn("git push --force", res.stderr)

    def test_grok_allows_safe_command_when_not_truncated(self) -> None:
        payload = {
            "hookEventName": "pre_tool_use",
            "hook_event_name": "PreToolUse",
            "toolName": "run_terminal_command",
            "toolInput": {"command": "cargo check --workspace"},
            "toolInputTruncated": False,
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0, res.stderr)

    # --- claude (tool_name / tool_input -> exit 2 + stderr on deny) ---

    def test_claude_blocks_desktop_x_host_wayland_display(self) -> None:
        payload = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Edit",
            "tool_input": {
                "file_path": "data/io.github.fernandox7.CosmicExtAppletPulse.desktop",
                "new_string": "X-HostWaylandDisplay=true",
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 2)
        self.assertIn("X-HostWaylandDisplay", res.stderr)

    def test_claude_blocks_secrets_and_env_file(self) -> None:
        fake_token = "ghp_" + "A" * 36
        payload_token = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": {
                "file_path": "crates/pulse-config/src/lib.rs",
                "content": f'const TOKEN: &str = "{fake_token}";\n',
            },
        }
        res = run_guard(payload_token)
        self.assertEqual(res.returncode, 2)
        self.assertIn("secret", res.stderr.lower())

        payload_env = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": {
                "file_path": ".env",
                "content": "DEEPSEEK_API_KEY=example\n",
            },
        }
        res_env = run_guard(payload_env)
        self.assertEqual(res_env.returncode, 2)
        self.assertIn(".env", res_env.stderr)

    def test_claude_allows_wgpu_mention_in_markdown_docs(self) -> None:
        payload = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Edit",
            "tool_input": {
                "file_path": "AGENTS.md",
                "new_string": 'Never enable "wgpu" or "no-wgpu" or X-HostWaylandDisplay.',
            },
        }
        res = run_guard(payload)
        self.assertEqual(res.returncode, 0, res.stderr)

    # --- codex (tool_name / tool_input + apply_patch -> exit 2 + stderr on deny) ---

    def test_codex_apply_patch_blocks_cargo_wgpu_and_zbus(self) -> None:
        patch_wgpu = (
            "*** Begin Patch\n"
            "*** Update File: Cargo.toml\n"
            "@@\n"
            '-features = ["applet"]\n'
            '+features = ["applet", "wgpu"]\n'
            "*** End Patch\n"
        )
        res = run_guard(
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "apply_patch",
                "tool_input": {"patch": patch_wgpu},
            }
        )
        self.assertEqual(res.returncode, 2)
        self.assertIn("wgpu", res.stderr.lower())

        patch_zbus = (
            "*** Begin Patch\n"
            "*** Update File: crates/pulse-telemetry/Cargo.toml\n"
            "@@\n"
            '+zbus = { version = "6", features = ["tokio"] }\n'
            "*** End Patch\n"
        )
        res_z = run_guard(
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "apply_patch",
                "tool_input": {"patch": patch_zbus},
            }
        )
        self.assertEqual(res_z.returncode, 2)
        self.assertIn("zbus", res_z.stderr.lower())

    def test_codex_bash_blocks_rm_fr_and_force_push(self) -> None:
        for cmd in ("rm -fr target", "git -C . push -f origin main"):
            res = run_guard(
                {
                    "hook_event_name": "PreToolUse",
                    "tool_name": "Bash",
                    "tool_input": {"command": cmd},
                }
            )
            self.assertEqual(res.returncode, 2, f"Expected deny for: {cmd}")

    def test_codex_allows_workspace_zbus_inheritance(self) -> None:
        patch_ok = (
            "*** Begin Patch\n"
            "*** Update File: crates/pulse-telemetry/Cargo.toml\n"
            "@@\n"
            "+zbus = { workspace = true, optional = true }\n"
            "*** End Patch\n"
        )
        res = run_guard(
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "apply_patch",
                "tool_input": {"patch": patch_ok},
            }
        )
        self.assertEqual(res.returncode, 0, res.stderr)

    # --- Telemetry zero-subprocess vs applet System Monitor launch ---

    def test_blocks_subprocess_in_pulse_telemetry_crate(self) -> None:
        for snippet in (
            'let _ = std::process::Command::new("sensors").output();',
            'use tokio::process::Command;\nfn poll() { let _ = Command::new("lsblk"); }',
        ):
            payload = {
                "hookEventName": "PreToolUse",
                "toolCall": {
                    "id": "call_tel_subproc",
                    "name": "edit_file",
                    "args": {
                        "Path": "crates/pulse-telemetry/src/hwmon.rs",
                        "Replacement": snippet,
                    },
                },
            }
            res = run_guard(payload)
            self.assertEqual(res.returncode, 0, res.stderr)
            out = json.loads(res.stdout)
            self.assertEqual(out["decision"], "deny")
            self.assertIn("pulse-telemetry", out["reason"])

        # Doc comments referencing Command in pulse-telemetry must still be allowed.
        doc_payload = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Edit",
            "tool_input": {
                "file_path": "crates/pulse-telemetry/src/lib.rs",
                "new_string": "//! Never spawn std::process::Command in telemetry collectors.\n",
            },
        }
        res_doc = run_guard(doc_payload)
        self.assertEqual(res_doc.returncode, 0, res_doc.stderr)

    def test_allows_system_monitor_launch_in_applet_crate(self) -> None:
        for snippet in (
            'let _ = std::process::Command::new("cosmic-monitor").spawn();',
            'let _ = std::process::Command::new("flatpak-spawn").args(["--host", "cosmic-monitor"]).spawn();',
        ):
            payload = {
                "hookEventName": "PreToolUse",
                "toolCall": {
                    "id": "call_applet_launch",
                    "name": "edit_file",
                    "args": {
                        "Path": "crates/cosmic-ext-applet-pulse/src/applet.rs",
                        "Replacement": snippet,
                    },
                },
            }
            res = run_guard(payload)
            self.assertEqual(res.returncode, 0, res.stderr)
            out = json.loads(res.stdout)
            self.assertEqual(out["decision"], "allow")


if __name__ == "__main__":
    unittest.main(verbosity=2)

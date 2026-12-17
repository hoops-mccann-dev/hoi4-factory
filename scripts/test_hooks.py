#!/usr/bin/env python3
"""Tests for the Claude Code hooks in .claude/hooks. Run: scripts/py.sh -m unittest scripts/test_hooks.py"""
from __future__ import annotations

import io
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".claude" / "hooks"))
import pre_bash  # noqa: E402
import session_start  # noqa: E402
import stop_check  # noqa: E402


def run_hook(module, event) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    stdin = io.StringIO(event if isinstance(event, str) else json.dumps(event))
    with mock.patch("sys.stdin", stdin), redirect_stdout(out), redirect_stderr(err):
        code = module.main()
    return code, out.getvalue(), err.getvalue()


def git(*args: str, cwd: Path) -> None:
    subprocess.run(["git", "-c", "core.autocrlf=false", *args], cwd=cwd, check=True, capture_output=True)


class PreBash(unittest.TestCase):
    def refused(self, command: str, cwd: str = "C:/x/hoi4-factory") -> bool:
        code, _, err = run_hook(pre_bash, {"tool_input": {"command": command}, "cwd": cwd})
        if code == 2:
            self.assertIn("pre_bash.py", err)
        return code == 2

    def test_python_without_a_script_is_refused(self) -> None:
        for command in ("python", "py -3.13", "scripts/py.sh", "cd /x && python3 -B", "python &"):
            self.assertTrue(self.refused(command), command)

    def test_python_with_a_script_or_module_passes(self) -> None:
        for command in ("python x.py", "py -3.13 -c 'print(1)'", "scripts/py.sh scripts/sync_skills.py --check",
                "python -m unittest", "python3 --version", "sh .tools/py.sh .tools/check.py gate"):
            self.assertFalse(self.refused(command), command)

    def test_a_quoted_search_pattern_naming_the_interpreter_passes(self) -> None:
        for command in ('ps -ef | grep -E "hoi4|python|rsync"', "rg 'a|python3|b' x.txt", 'grep -E "(python)" log.txt'):
            self.assertFalse(self.refused(command), command)
        self.assertTrue(self.refused("grep x f; python"))

    def test_docker_prune_and_restart_are_refused(self) -> None:
        for command in ("docker system prune -af", "docker image prune", "docker builder prune -f",
                "docker volume prune", "docker desktop restart", "docker desktop stop"):
            self.assertTrue(self.refused(command), command)
        for command in ("docker ps", "docker rm -f mycontainer", "docker desktop status"):
            self.assertFalse(self.refused(command), command)

    def test_rm_rf_on_a_variable_outside_work_is_refused(self) -> None:
        for command in ('rm -rf "$DIR"', "rm -rf $X/sub", "rm -fr $OUT"):
            self.assertTrue(self.refused(command), command)
        for command in ('rm -rf "$ROOT/.work/probe"', "rm -rf /c/Users/Public/hi2/x", "rm -rf build",
                'rm -rf "$TMP/scratchpad/x"', "rm -f $LOG"):
            self.assertFalse(self.refused(command), command)

    def test_commit_all_in_another_repository_is_refused(self) -> None:
        self.assertTrue(self.refused("git -C ../hoi4-mod-setup commit -am x"))
        self.assertTrue(self.refused("cd /c/p/kit && git commit -a -m x"))
        self.assertTrue(self.refused("git commit --all -m x", cwd="C:/p/hoi4-agent-tools"))
        self.assertFalse(self.refused("git commit -am x", cwd="C:/p/hoi4-factory-wt-adopt"))
        self.assertFalse(self.refused("git -C ../hoi4-mod-setup commit -m x"))
        self.assertFalse(self.refused("git -C ../kit add a.md && git -C ../kit commit -m 'add a'"))

    def test_a_bad_event_lets_the_call_through(self) -> None:
        self.assertEqual(run_hook(pre_bash, "not json")[0], 0)
        self.assertEqual(run_hook(pre_bash, {"tool_input": None})[0], 0)


class SessionStart(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        git("init", "-q", "-b", "main", cwd=self.root)

    def tearDown(self) -> None:
        self.dir.cleanup()

    def write(self, rel: str, text: str) -> None:
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_prints_the_current_plan_from_a_worktree_too(self) -> None:
        self.write(".work/coordinator-notes/STATE.md", "# State\n\nintro\n\n## CURRENT PLAN (17 Dec)\n\n- one\n- two\n\n## FOCUS\n\n- not this\n")
        code, out, _ = run_hook(session_start, {"cwd": str(self.root)})
        self.assertEqual(code, 0)
        self.assertIn("- one", out)
        self.assertNotIn("not this", out)
        (self.root / "f.txt").write_text("x", encoding="utf-8")
        git("add", "f.txt", cwd=self.root)
        git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "f", cwd=self.root)
        worktree = self.root.parent / (self.root.name + "-wt")
        git("worktree", "add", "-q", str(worktree), cwd=self.root)
        self.assertIn("- one", run_hook(session_start, {"cwd": str(worktree)})[1])

    def test_prints_nothing_in_a_public_clone(self) -> None:
        self.assertEqual(run_hook(session_start, {"cwd": str(self.root)}), (0, "", ""))

    def test_a_failing_toolchain_check_still_prints_the_state(self) -> None:
        self.write(".work/coordinator-notes/STATE.md", "# State\n\n## CURRENT PLAN\n\n- one\n")
        self.write(".work/session-start.json", '{"toolchain": true}')
        code, out, _ = run_hook(session_start, {"cwd": str(self.root)})
        self.assertEqual(code, 0)
        self.assertIn("- one", out)

    def test_a_broken_local_file_prints_nothing(self) -> None:
        self.write(".work/session-start.json", "{")
        self.assertEqual(run_hook(session_start, {"cwd": str(self.root)})[:2], (0, ""))


class StopCheck(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name) / "wt"
        self.root.mkdir()
        git("init", "-q", "-b", "main", cwd=self.root)
        (self.root / "a.txt").write_text("1\n", encoding="utf-8")
        git("add", "a.txt", cwd=self.root)
        git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "a", cwd=self.root)
        self.transcript = Path(self.dir.name) / "t.jsonl"

    def tearDown(self) -> None:
        self.dir.cleanup()

    def record(self, *paths: Path) -> None:
        lines = [json.dumps({"type": "assistant", "message": {"content": [
            {"type": "tool_use", "name": "Edit", "input": {"file_path": str(p)}}]}}) for p in paths]
        self.transcript.write_text("\n".join(lines) + "\n", encoding="utf-8")

    def event(self, name: str, active: bool = False) -> dict:
        return {"hook_event_name": name, "transcript_path": str(self.transcript), "stop_hook_active": active}

    def test_a_subagent_with_uncommitted_work_is_stopped_once(self) -> None:
        (self.root / "a.txt").write_text("2\n", encoding="utf-8")
        self.record(self.root / "a.txt")
        code, _, err = run_hook(stop_check, self.event("SubagentStop"))
        self.assertEqual(code, 2)
        self.assertIn("Uncommitted work", err)
        self.assertEqual(run_hook(stop_check, self.event("SubagentStop", active=True))[0], 0)

    def test_a_session_is_warned_not_stopped(self) -> None:
        (self.root / "a.txt").write_text("2\n", encoding="utf-8")
        self.record(self.root / "a.txt")
        code, out, _ = run_hook(stop_check, self.event("Stop"))
        self.assertEqual(code, 0)
        self.assertIn("systemMessage", out)

    def test_clean_work_or_a_fresh_handover_passes(self) -> None:
        self.record(self.root / "a.txt")
        self.assertEqual(run_hook(stop_check, self.event("SubagentStop")), (0, "", ""))
        (self.root / "a.txt").write_text("2\n", encoding="utf-8")
        handover = Path(self.dir.name) / "RESUME.md"
        handover.write_text("next step\n", encoding="utf-8")
        self.record(self.root / "a.txt", handover)
        self.assertEqual(run_hook(stop_check, self.event("SubagentStop"))[0], 0)
        old = time.time() - 7200
        os.utime(handover, (old, old))
        self.assertEqual(run_hook(stop_check, self.event("SubagentStop"))[0], 2)

    def test_a_branch_only_on_this_machine_is_named(self) -> None:
        # 17 Dec 2026: a reported pull request was an issue number, and its branch existed only locally.
        self.record(self.root / "a.txt")
        self.assertEqual(run_hook(stop_check, self.event("Stop")), (0, "", ""))
        git("checkout", "-q", "-b", "feature", cwd=self.root)
        (self.root / "a.txt").write_text("2\n", encoding="utf-8")
        git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-am", "b", cwd=self.root)
        code, out, _ = run_hook(stop_check, self.event("Stop"))
        self.assertEqual(code, 0)
        self.assertIn("Branch only on this machine: feature", json.loads(out)["systemMessage"])
        self.assertEqual(run_hook(stop_check, self.event("SubagentStop")), (0, "", ""))

    def test_a_missing_transcript_lets_the_stop_through(self) -> None:
        self.assertEqual(run_hook(stop_check, {"hook_event_name": "SubagentStop", "transcript_path": "nope"})[0], 0)


if __name__ == "__main__":
    unittest.main()

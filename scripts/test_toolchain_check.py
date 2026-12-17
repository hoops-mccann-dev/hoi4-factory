"""Tests for scripts/toolchain_check.py. Run: scripts/py.sh -m unittest scripts/test_toolchain_check.py"""
from __future__ import annotations

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import toolchain_check  # noqa: E402

WANT = {
	"agent_tools": {"version": "4.22.3", "package": "hoi4-agent-tools", "commands": ["hoi4-agent-tools"], "claude_entry": "hoi4_agent_tools",
		"fix": "npm install -g hoi4-agent-tools@{version}"},
	"live_tools": {"version": "1.5.0-beta.2", "install_record": ["{LOCALAPPDATA}/hoi4-live-tools/install.json"], "fix": "installer {version}"},
	"python": {"min": "3.13", "imports": ["tomllib"], "fix": "install Python {min}"},
	"node": {"majors": [22, 24], "fix": "install Node 22 or 24"},
}


def runner(pythons: dict, node: str = "v22.12.0"):
	"""A stand-in for running programs: `pythons` maps a candidate's first word to (version, import ok)."""
	def fake(command, timeout, stdin=None):
		if command[0] == "node":
			return 0, node + "\n"
		version = pythons.get(command[0] if command[0] != "py" else "py " + command[1])
		if version is None:
			return 127, ""
		if "sys.version_info" in command[-1]:
			return (0 if version[0] >= "3.11" else 1), version[0] + "\n"
		return (0, "") if version[1] else (1, "ModuleNotFoundError: No module named 'tomllib'\n")
	return fake


class ToolchainCheck(unittest.TestCase):
	def setUp(self) -> None:
		self.dir = tempfile.TemporaryDirectory()
		self.root = Path(self.dir.name)
		self.bin = self.root / "bin"
		self.local = self.root / "local"
		self.home = self.root / "home"
		for folder in (self.bin, self.local, self.home):
			folder.mkdir()
		self.env = mock.patch.dict(os.environ, {"PATH": str(self.bin), "LOCALAPPDATA": str(self.local), "HOME": str(self.home),
			"USERPROFILE": str(self.home)})
		self.env.start()

	def tearDown(self) -> None:
		self.env.stop()
		self.dir.cleanup()

	def install_agent_tools(self, version: str) -> None:
		package = self.bin / "node_modules" / "hoi4-agent-tools"
		package.mkdir(parents=True, exist_ok=True)
		(package / "package.json").write_text(json.dumps({"name": "hoi4-agent-tools", "version": version}), encoding="utf-8")
		for shim in ("hoi4-agent-tools", "hoi4-agent-tools.cmd"):
			(self.bin / shim).write_text("@echo off\n", encoding="utf-8")
			(self.bin / shim).chmod(0o755)

	def install_live_tools(self, version: str) -> None:
		record = self.local / "hoi4-live-tools" / "install.json"
		record.parent.mkdir(parents=True)
		record.write_text(json.dumps({"version": version}), encoding="utf-8")

	def check(self, pythons: dict, **kwargs) -> list:
		return toolchain_check.check(WANT, False, runner=runner(pythons, **kwargs), root=self.root)

	def test_everything_right_prints_nothing(self) -> None:
		self.install_agent_tools("4.22.3")
		self.install_live_tools("1.5.0-beta.2")
		self.assertEqual(self.check({"py -3.13": ("3.13.9", True)}), [])

	def test_an_old_global_copy_is_named_with_its_fix(self) -> None:
		self.install_agent_tools("4.21.0")
		self.install_live_tools("1.5.0-beta.2")
		problems = self.check({"py -3.13": ("3.13.9", True)})
		self.assertEqual(len(problems), 1)
		self.assertIn("4.21.0", problems[0])
		self.assertIn("npm install -g hoi4-agent-tools@4.22.3", problems[0])

	def test_an_empty_newer_python_found_first_is_named(self) -> None:
		# 17 Dec 2026: `py -3` became a 3.15 without packages. Here no 3.13 is found and python3 is an empty 3.15.
		self.install_agent_tools("4.22.3")
		problems = self.check({"python3": ("3.15.3", False), "python": ("3.9.13", True)})
		self.assertEqual(len(problems), 1)
		self.assertIn("3.15.3", problems[0])
		self.assertIn("tomllib", problems[0])

	def test_an_old_node_and_a_missing_python_are_named(self) -> None:
		problems = self.check({}, node="v18.19.0")
		self.assertTrue(any("v18.19.0" in line for line in problems))
		self.assertTrue(any("No Python" in line for line in problems))

	def test_the_claude_entry_is_read_from_its_own_package(self) -> None:
		runtime = self.root / "runtime" / "node_modules" / "hoi4-agent-tools"
		(runtime / "dist").mkdir(parents=True)
		(runtime / "package.json").write_text(json.dumps({"name": "hoi4-agent-tools", "version": "4.21.0"}), encoding="utf-8")
		entry = {"mcpServers": {"hoi4_agent_tools": {"command": "node", "args": [str(runtime / "dist" / "stdio.js")], "env": {"SECRET": "x"}}}}
		(self.home / ".claude.json").write_text(json.dumps(entry), encoding="utf-8")
		problems = self.check({"py -3.13": ("3.13.9", True)})
		self.assertTrue(any("~/.claude.json" in line and "4.21.0" in line for line in problems))
		self.assertFalse(any("SECRET" in line for line in problems))

	def test_the_full_part_reads_the_version_the_server_answers(self) -> None:
		self.install_agent_tools("4.22.3")
		def answers(command, timeout, stdin=None):
			if stdin:
				return 0, json.dumps({"jsonrpc": "2.0", "id": 1, "result": {"serverInfo": {"name": "x", "version": "4.21.0"}}}) + "\n"
			return runner({"py -3.13": ("3.13.9", True)})(command, timeout, stdin)
		problems = toolchain_check.check({"agent_tools": WANT["agent_tools"]}, True, runner=answers, root=self.root)
		self.assertEqual(problems, ["Agent Tools on PATH (hoi4-agent-tools) answers 4.21.0, intended 4.22.3: npm install -g hoi4-agent-tools@4.22.3"])


if __name__ == "__main__":
	unittest.main()

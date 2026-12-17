#!/usr/bin/env python3
"""Compare the tools that really start on this machine with the intended versions in scripts/toolchain.json.

Why (17 Dec 2026): every session here ran Agent Tools 4.21.0 for a week after 4.22.3 was out, and `py -3` turned into a
3.15 without packages. A written rule did not catch either, so this check does.

  --fast  (the SessionStart hook): reads each tool's own package or install record where the started command resolves,
          runs `node --version`, the Python that scripts/py.sh would pick and a git ancestry test. Prints one line per
          difference with the fixing command, nothing when all is right. Always exits 0.
  --full  (preflight of every rehearsal and benchmark): also starts each MCP server and reads the version it answers
          itself. Exits 1 on any difference.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Callable, Dict, List, Optional, Sequence, Tuple

ROOT = Path(__file__).resolve().parent.parent
LIST = Path(__file__).resolve().parent / "toolchain.json"
FAST_TIMEOUT = 3
FULL_TIMEOUT = 60
# The order scripts/py.sh tries: keep the two in step.
PY_CANDIDATES = (("py", "-3.13"), ("python3.13",), ("python3.12",), ("python3.11",), ("python3",), ("python",))

Runner = Callable[[Sequence[str], float, Optional[str]], Tuple[int, str]]


def run(command: Sequence[str], timeout: float, stdin: Optional[str] = None) -> Tuple[int, str]:
	"""Run a command, returning (exit code, stdout plus stderr). A missing program or a timeout is code 127 or 124."""
	path = shutil.which(command[0])
	if not path:
		return 127, ""
	try:
		done = subprocess.run([path, *command[1:]], input=stdin, capture_output=True, text=True, encoding="utf-8",
			errors="replace", timeout=timeout)
	except subprocess.TimeoutExpired as error:
		# A server that keeps running after its answer: keep what it already said.
		said = error.stdout.decode("utf-8", "replace") if isinstance(error.stdout, bytes) else (error.stdout or "")
		return 124, said
	except OSError:
		return 127, ""
	return done.returncode, (done.stdout or "") + (done.stderr or "")


def expand(text: str) -> str:
	return text.replace("{HOME}", str(Path.home())).replace("{LOCALAPPDATA}", os.environ.get("LOCALAPPDATA", "{none}"))


def package_version(start: Path, name: str) -> Optional[str]:
	"""The version in the nearest package.json named `name` at or above `start`."""
	for folder in (start, *start.parents):
		manifest = folder / "package.json"
		if manifest.is_file():
			try:
				data = json.loads(manifest.read_text(encoding="utf-8"))
			except ValueError:
				continue
			if data.get("name") == name:
				return str(data.get("version") or "")
	return None


def command_package(command: str, name: str) -> Tuple[Optional[str], Optional[str]]:
	"""(resolved path, version) of the npm package a command on PATH starts: the Windows shim folder or a symlink."""
	found = shutil.which(command)
	if not found:
		return None, None
	shim = Path(found)
	beside = shim.parent / "node_modules" / name
	if beside.is_dir():
		return str(beside), package_version(beside, name)
	real = shim.resolve()
	return str(real), package_version(real.parent, name)


def claude_entry(name: str) -> Optional[Tuple[str, List[str]]]:
	"""The command and arguments of the user-scope MCP entry `name` in ~/.claude.json. Reads that entry only."""
	path = Path.home() / ".claude.json"
	if not path.is_file():
		return None
	entry = (json.loads(path.read_text(encoding="utf-8")).get("mcpServers") or {}).get(name)
	if not isinstance(entry, dict) or not entry.get("command"):
		return None
	return str(entry["command"]), [str(arg) for arg in entry.get("args") or []]


def mcp_version(command: Sequence[str], runner: Runner) -> Optional[str]:
	"""Start an MCP stdio server, send initialize, return serverInfo.version from its own answer."""
	hello = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18",
		"capabilities": {}, "clientInfo": {"name": "toolchain-check", "version": "1"}}}) + "\n"
	_, out = runner(command, FULL_TIMEOUT, hello)
	for line in out.splitlines():
		try:
			answer = json.loads(line)
		except ValueError:
			continue
		info = (answer.get("result") or {}).get("serverInfo") if isinstance(answer, dict) else None
		if isinstance(info, dict) and info.get("version"):
			return str(info["version"])
	return None


def pick_python(runner: Runner) -> Tuple[Optional[Tuple[str, ...]], str]:
	"""The interpreter scripts/py.sh would start (the first that runs and is 3.11 or newer) and its version."""
	probe = "import sys; print('%d.%d.%d' % sys.version_info[:3]); sys.exit(sys.version_info < (3, 11))"
	for candidate in PY_CANDIDATES:
		code, out = runner([*candidate, "-c", probe], FAST_TIMEOUT, None)
		if code == 0:
			return candidate, out.strip().splitlines()[-1] if out.strip() else ""
	return None, ""


def older(found: str, wanted: str) -> bool:
	numbers = lambda text: [int(part) for part in re.findall(r"\d+", text)[:3]]
	return numbers(found) < numbers(wanted)


def check(intended: Dict, full: bool, runner: Runner = run, root: Path = ROOT, notes: Optional[List[str]] = None) -> List[str]:
	"""One line per difference, each with the command that fixes it. The notes list collects tools the full part could not find."""
	problems: List[str] = []
	notes = notes if notes is not None else []

	tools = intended.get("agent_tools") or {}
	if tools:
		want, name = tools["version"], tools["package"]
		fix = tools["fix"].format(version=want)
		for command in tools.get("commands", []):
			where, version = command_package(command, name)
			if where and version != want:
				problems.append(f"Agent Tools on PATH ({command}) is {version or 'unknown'}, intended {want}: {fix}")
		entry = claude_entry(tools.get("claude_entry", ""))
		if entry:
			script = next((Path(arg) for arg in entry[1] if arg.endswith(".js")), None)
			version = package_version(script.parent, name) if script else None
			if script and version != want:
				problems.append(f"Agent Tools in ~/.claude.json ({tools['claude_entry']}) is {version or 'unknown'}, intended {want}: "
					"point the entry at the runtime of the intended release (D-146)")
			if full:
				answered = mcp_version([entry[0], *entry[1]], runner)
				if answered != want:
					problems.append(f"Agent Tools in ~/.claude.json answers {answered or 'nothing'}, intended {want}")
		if full:
			for command in tools.get("commands", []):
				if shutil.which(command):
					answered = mcp_version([command], runner)
					if answered != want:
						problems.append(f"Agent Tools on PATH ({command}) answers {answered or 'nothing'}, intended {want}: {fix}")

	live = intended.get("live_tools") or {}
	if live:
		want = live["version"]
		for record in (Path(expand(text)) for text in live.get("install_record", [])):
			if not record.is_file():
				continue
			data = json.loads(record.read_text(encoding="utf-8"))
			if str(data.get("version")) != want:
				problems.append(f"Live Tools installed is {data.get('version')}, intended {want}: {live['fix'].format(version=want)}")
			elif full and data.get("launcher"):
				answered = mcp_version([str(data["launcher"])], runner)
				if answered != want:
					problems.append(f"Live Tools answers {answered or 'nothing'}, intended {want}")
			break

	image = intended.get("imagegen") or {}
	if image and full:
		want = image["version"]
		if not any(shutil.which(command) for command in image.get("commands", [])):
			notes.append(f"imagegen not found on PATH here ({', '.join(image.get('commands', []))}), not checked")
		for command in image.get("commands", []):
			code, out = runner([command, *image.get("version_args", ["--version"])], FAST_TIMEOUT, None)
			if code == 127:
				continue
			found = re.search(r"\d+\.\d+\.\d+[-.\w]*", out)
			if not found or found.group(0) != want:
				problems.append(f"imagegen ({command}) is {found.group(0) if found else 'unknown'}, intended {want}: {image['fix'].format(version=want)}")
			break

	kit = intended.get("kit") or {}
	if kit:
		for relative in kit.get("checkouts", []):
			path = (root / relative).resolve()
			if not (path / ".git").exists():
				continue
			code, branch = runner(["git", "-C", str(path), "rev-parse", "--abbrev-ref", "HEAD"], FAST_TIMEOUT, None)
			if code == 0 and branch.strip() == "main":
				code, _ = runner(["git", "-C", str(path), "merge-base", "--is-ancestor", kit["commit"], "HEAD"], FAST_TIMEOUT, None)
				if code == 1:
					problems.append(f"Kit checkout {path.name} on main is older than {kit['commit']}: {kit['fix'].format(path=path)}")
			break

	python = intended.get("python") or {}
	if python:
		fix = python["fix"].format(min=python["min"])
		chosen, version = pick_python(runner)
		if not chosen:
			problems.append(f"No Python 3.11 or newer for scripts/py.sh: {fix}")
		else:
			name = " ".join(chosen)
			if older(version, python["min"]):
				problems.append(f"scripts/py.sh starts Python {version} ({name}), intended {python['min']} or newer: {fix}")
			imports = python.get("imports") or []
			if imports:
				code, out = runner([*chosen, "-c", "import " + ", ".join(imports)], FAST_TIMEOUT, None)
				if code != 0:
					missing = re.search(r"No module named '([^']+)'", out)
					problems.append(f"scripts/py.sh starts Python {version} ({name}) without {missing.group(1) if missing else 'a needed package'}: {fix}")

	node = intended.get("node") or {}
	if node:
		code, out = runner(["node", "--version"], FAST_TIMEOUT, None)
		found = re.search(r"v(\d+)\.", out)
		if code != 0 or not found or int(found.group(1)) not in node["majors"]:
			problems.append(f"Node is {out.strip() or 'missing'}, intended major {' or '.join(map(str, node['majors']))}: {node['fix']}")
	return problems


def main(argv: Optional[Sequence[str]] = None) -> int:
	parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
	parser.add_argument("--full", action="store_true", help="also start each server and read its own version; exit 1 on a difference")
	parser.add_argument("--list", default=str(LIST), help="the intended versions (default scripts/toolchain.json)")
	arguments = parser.parse_args(argv)
	try:
		notes: List[str] = []
		problems = check(json.loads(Path(arguments.list).read_text(encoding="utf-8")), arguments.full, notes=notes)
	except Exception as error:  # noqa: BLE001 - the fast part fails open
		if arguments.full:
			print(f"toolchain check failed to run: {error}", file=sys.stderr)
			return 1
		return 0
	for line in problems:
		print(f"toolchain: {line}")
	for line in notes:
		print(f"toolchain note: {line}")
	if arguments.full and not problems:
		print("toolchain: every tool matches scripts/toolchain.json")
	return 1 if arguments.full and problems else 0


if __name__ == "__main__":
	sys.exit(main())

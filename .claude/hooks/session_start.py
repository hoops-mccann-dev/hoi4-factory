#!/usr/bin/env python3
"""SessionStart hook: print the short state, so a fresh or compacted session starts from it.

Reads the git-ignored local file `.work/session-start.json` of the main checkout, if there is one:
  {"state": ".work/coordinator-notes/STATE.md", "section": "CURRENT PLAN"}
With "toolchain": true it also runs the fast part of scripts/toolchain_check.py and prints one line per tool that
differs from the intended versions. Without the file, prints the top of `.work/coordinator-notes/STATE.md` when that exists. A lane's own finish list is not printed:
the event names neither the app session nor its title, and most lanes share the main checkout on `main`. Prints nothing in a
public clone. Any fault prints nothing and exits 0.
"""
from __future__ import annotations

import importlib.util
import json
import sys
from pathlib import Path

MAX_LINES = 14
MAX_CHARS = 220


def main_checkout(cwd: Path) -> Path:
    """The main checkout, read from the .git files, with no git process."""
    for folder in (cwd, *cwd.parents):
        dot_git = folder / ".git"
        if dot_git.is_dir():
            return folder
        if dot_git.is_file():
            git_dir = (folder / dot_git.read_text(encoding="utf-8").split("gitdir:", 1)[1].strip()).resolve()
            common = git_dir / "commondir"
            common_dir = (git_dir / common.read_text(encoding="utf-8").strip()).resolve() if common.is_file() else git_dir
            return common_dir.parent
    return cwd


def short(lines: list[str]) -> list[str]:
    kept = [line if len(line) <= MAX_CHARS else line[:MAX_CHARS] + "..." for line in lines if line.strip()]
    return kept[:MAX_LINES]


def section(text: str, heading: str) -> list[str]:
    """The lines under the first heading that contains `heading`, or the first lines of the file."""
    lines = text.splitlines()
    for number, line in enumerate(lines):
        if line.startswith("#") and heading.lower() in line.lower():
            body = []
            for following in lines[number + 1:]:
                if following.startswith("## "):
                    break
                body.append(following)
            return [line] + body
    return lines


def build(cwd: Path) -> str:
    root = main_checkout(cwd)
    config_path = root / ".work" / "session-start.json"
    config = json.loads(config_path.read_text(encoding="utf-8")) if config_path.is_file() else {}
    parts = []
    state = root / config.get("state", ".work/coordinator-notes/STATE.md")
    if state.is_file():
        lines = short(section(state.read_text(encoding="utf-8", errors="replace"), config.get("section", "CURRENT PLAN")))
        parts.append(f"Short state from {state.relative_to(root).as_posix()} (read the file for the rest):\n" + "\n".join(lines))
    if config.get("toolchain"):
        try:
            parts.extend(toolchain(root))
        except Exception:  # fail open: the state above still prints
            pass
    return "\n\n".join(parts)


def toolchain(root: Path) -> list[str]:
    """The fast toolchain check of this checkout, as one block, or nothing when every tool matches."""
    path = root / "scripts" / "toolchain_check.py"
    spec = importlib.util.spec_from_file_location("toolchain_check", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    problems = module.check(json.loads((root / "scripts" / "toolchain.json").read_text(encoding="utf-8")), False, root=root)
    return ["\n".join(f"toolchain: {line}" for line in problems)] if problems else []


def main() -> int:
    try:
        event = json.load(sys.stdin)
        text = build(Path(event.get("cwd") or ".").resolve())
        if text:
            print(text)
    except Exception:  # fail open
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())

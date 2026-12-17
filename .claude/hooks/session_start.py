#!/usr/bin/env python3
"""SessionStart hook: print the short state, so a fresh or compacted session starts from it.

Reads the git-ignored local file `.work/session-start.json` of the main checkout, if there is one:
  {"state": ".work/coordinator-notes/STATE.md", "section": "CURRENT PLAN",
   "lanes": {"<text in the working folder or branch>": ".work/<lane>/RESUME.md"}}
Without it, prints the top of `.work/coordinator-notes/STATE.md` when that exists. Prints nothing in a
public clone. Any fault prints nothing and exits 0.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

MAX_LINES = 14
MAX_CHARS = 220


def git_dirs(cwd: Path) -> tuple[Path, Path]:
    """The main checkout and this worktree's git folder, read from the files, with no git process."""
    for folder in (cwd, *cwd.parents):
        dot_git = folder / ".git"
        if dot_git.is_dir():
            return folder, dot_git
        if dot_git.is_file():
            git_dir = (folder / dot_git.read_text(encoding="utf-8").split("gitdir:", 1)[1].strip()).resolve()
            common = git_dir / "commondir"
            common_dir = (git_dir / common.read_text(encoding="utf-8").strip()).resolve() if common.is_file() else git_dir
            return common_dir.parent, git_dir
    return cwd, cwd / ".git"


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


def finish_list(text: str) -> list[str]:
    """The finish list at the top of a RESUME (D-240): the lines up to the first blank line after a list."""
    out, seen_item = [], False
    for line in text.splitlines():
        if seen_item and not line.strip():
            break
        seen_item = seen_item or line.lstrip().startswith(("-", "1.", "|"))
        out.append(line)
    return out


def build(cwd: Path) -> str:
    root, git_dir = git_dirs(cwd)
    config_path = root / ".work" / "session-start.json"
    config = json.loads(config_path.read_text(encoding="utf-8")) if config_path.is_file() else {}
    parts = []
    state = root / config.get("state", ".work/coordinator-notes/STATE.md")
    if state.is_file():
        lines = short(section(state.read_text(encoding="utf-8", errors="replace"), config.get("section", "CURRENT PLAN")))
        parts.append(f"Short state from {state.relative_to(root).as_posix()} (read the file for the rest):\n" + "\n".join(lines))
    head = git_dir / "HEAD"
    branch = head.read_text(encoding="utf-8").strip().removeprefix("ref: refs/heads/") if head.is_file() else ""
    for key, resume in config.get("lanes", {}).items():
        if key and (key in cwd.as_posix() or key in branch):
            path = root / resume
            if path.is_file():
                parts.append(f"Finish list of your lane, {resume}:\n" + "\n".join(short(finish_list(path.read_text(encoding="utf-8", errors="replace")))))
            break
    return "\n\n".join(parts)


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

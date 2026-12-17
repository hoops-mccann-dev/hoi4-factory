#!/usr/bin/env python3
"""Stop and SubagentStop hook: catch uncommitted work in a worktree the session edited.

A worktree counts when the session's transcript has an Edit, Write or MultiEdit of a file in it. When such a
worktree has uncommitted changes to tracked files and the session wrote no handover file (RESUME.md, STATE*.md)
in the last hour, a subagent is stopped once with the reason, and a session gets a warning. A session also gets a
warning when such a worktree is on a branch other than main whose commits are on no remote: a reported pull request
once turned out to be an issue number, and its branch existed only on this machine (17 Dec 2026). Any fault of the
hook itself lets the stop through.
"""
from __future__ import annotations

import json
import subprocess
import sys
import time
from pathlib import Path

EDIT_TOOLS = {"Edit", "Write", "MultiEdit", "NotebookEdit"}
TAIL = 2_000_000
HANDOVER_AGE = 3600
MAX_ROOTS = 4


def edited_files(transcript: Path) -> list[Path]:
    with transcript.open("rb") as handle:
        handle.seek(max(0, transcript.stat().st_size - TAIL))
        data = handle.read().decode("utf-8", errors="replace")
    files = []
    for line in data.splitlines():
        if '"tool_use"' not in line:
            continue
        try:
            message = json.loads(line).get("message", {})
        except ValueError:
            continue
        for block in message.get("content", []) if isinstance(message.get("content"), list) else []:
            if isinstance(block, dict) and block.get("type") == "tool_use" and block.get("name") in EDIT_TOOLS:
                path = block.get("input", {}).get("file_path") or block.get("input", {}).get("notebook_path")
                if path:
                    files.append(Path(path))
    return files


def edited_roots(files: list[Path]) -> list[str]:
    """Worktrees of the most recently edited files, found by their .git entry with no git process."""
    roots: dict[str, None] = {}
    seen: set[Path] = set()
    for parent in (f.parent for f in reversed(files)):
        if parent in seen:
            continue
        seen.add(parent)
        top = next((p for p in (parent, *parent.parents) if (p / ".git").exists()), None)
        if top is not None:
            roots[str(top)] = None
        if len(roots) >= MAX_ROOTS:
            break
    return list(roots)


def dirty_roots(roots: list[str]) -> list[str]:
    dirty = []
    for root in roots:
        status = subprocess.run(["git", "-C", root, "status", "--porcelain", "--untracked-files=no"],
            capture_output=True, text=True, timeout=5).stdout
        if status.strip():
            dirty.append(root)
    return dirty


def local_only(roots: list[str]) -> list[str]:
    """'<branch> in <root>' for each worktree on a branch other than main whose commits are on no remote."""
    found = []
    for root in roots:
        branch = subprocess.run(["git", "-C", root, "symbolic-ref", "--short", "-q", "HEAD"],
            capture_output=True, text=True, timeout=5).stdout.strip()
        if not branch or branch in ("main", "master"):
            continue
        ahead = subprocess.run(["git", "-C", root, "rev-list", "--count", "HEAD", "--not", "--remotes"],
            capture_output=True, text=True, timeout=5).stdout.strip()
        if ahead.isdigit() and int(ahead) > 0:
            found.append(f"{branch} in {root} ({ahead} commits on no remote)")
    return found


def recent_handover(files: list[Path]) -> bool:
    now = time.time()
    return any((f.name == "RESUME.md" or f.name.startswith("STATE")) and f.is_file() and now - f.stat().st_mtime < HANDOVER_AGE
        for f in files)


def main() -> int:
    try:
        event = json.load(sys.stdin)
        subagent = event.get("hook_event_name") == "SubagentStop"
        transcript = Path(event.get("agent_transcript_path") or event.get("transcript_path") or "")
        if not transcript.is_file():
            return 0
        files = edited_files(transcript)
        roots = edited_roots(files)
        dirty = dirty_roots(roots)
        unpushed = [] if subagent else local_only(roots)
        if unpushed and not dirty:
            print(json.dumps({"systemMessage": "Branch only on this machine: " + "; ".join(unpushed)
                + ". Push it before you report a pull request."}))
            return 0
        if not dirty or recent_handover(files):
            return 0
        where = ", ".join(dirty)
        if subagent and not event.get("stop_hook_active"):
            print(f"Uncommitted work in {where}. Commit it in that worktree, or write your handover file, "
                "before you stop (.claude/hooks/stop_check.py).", file=sys.stderr)
            return 2
        if not subagent:
            print(json.dumps({"systemMessage": f"Uncommitted work in {where} and no handover written in the last hour."}))
    except Exception:  # fail open
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())

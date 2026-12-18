#!/usr/bin/env python3
"""PreToolUse hook for Bash: refuse the few commands CLAUDE.md forbids, with a one-line reason.

Exit 2 with the reason on stderr refuses the call. Any fault of the hook itself lets the call through.
"""
from __future__ import annotations

import datetime
import json
import re
import sys
from pathlib import Path

PY = r"(?:python3?(?:\.\d+)?|py(?: -3(?:\.\d+)?)?|\S*scripts/py\.sh|\S*\.tools/py\.sh)"
RULES = [
    (re.compile(rf"(?:^|[;&|(]\s*){PY}(?:\s+-[A-Za-z]+)*\s*(?:$|[;&|)])"),
        "Python with no script, -c or -m: its REPL loops without a console and fills the disk (CLAUDE.md, Windows)."),
    (re.compile(r"\bdocker\s+(?:system|image|builder|volume|container|network)\s+prune\b"),
        "Docker prune removes other projects' images and volumes. Ask the maintainer (CLAUDE.md)."),
    (re.compile(r"\bdocker\s+desktop\s+(?:restart|stop)\b"),
        "Docker Desktop runs other projects. Never restart or stop it, ask the maintainer (CLAUDE.md)."),
    (re.compile(r"\brm\s+-(?:[a-zA-Z]*r[a-zA-Z]*f|[a-zA-Z]*f[a-zA-Z]*r)[a-zA-Z]*\s+(?:--\s+)?\"?\$(?![^\s\"]*(?:\.work|scratchpad))"),
        "rm -rf on a variable: check first that it resolves under .work/, the scratchpad or your worktree (CLAUDE.md)."),
]
COMMIT_ALL = re.compile(r"\bgit\b[^;&|]*?\bcommit\b[^;&|]*?\s(?:-[a-zA-Z]*a[a-zA-Z]*|--all)\b")
TARGET = re.compile(r"(?:\bcd\s+|\bgit\s+-C\s+)(\"[^\"]+\"|'[^']+'|\S+)")


# A quoted search pattern is not a command: grep -E "a|python|b" must not look like a bare interpreter.
SEARCH_PATTERN = re.compile(r"(\b(?:grep|egrep|fgrep|rg|pgrep|pkill|findstr|sed|awk)\b(?:\s+-[-\w=]+)*\s+)(?:\"[^\"]*\"|'[^']*')")


def reason(command: str, cwd: str) -> str:
    masked = SEARCH_PATTERN.sub(r"\1''", command)
    for pattern, why in RULES:
        if pattern.search(masked if why.startswith("Python with no script") else command):
            return why
    if COMMIT_ALL.search(command):
        targets = [t.strip("\"'") for t in TARGET.findall(command)] or [cwd]
        if any("hoi4-factory" not in t.replace("\\", "/") for t in targets):
            return ("git commit -a in another repository stages CRLF copies of every file. "
                "Add the files by name (CLAUDE.md, Working environment).")
    return ""


def log(event: dict, command: str, why: str) -> None:
    """One line per refusal in the git-ignored .work/hook-blocks.jsonl, so attempts can be counted by rule and session."""
    if not event.get("session_id"):  # a test event, not a session's call
        return
    try:
        line = {"time": datetime.datetime.now().isoformat(timespec="seconds"), "rule": why[:40],
            "session": event.get("session_id"), "agent": event.get("agent_type") or event.get("agent_id"), "command": command[:300]}
        with (Path(__file__).resolve().parents[2] / ".work" / "hook-blocks.jsonl").open("a", encoding="utf-8", newline="\n") as handle:
            handle.write(json.dumps(line) + "\n")
    except Exception:  # a log fault never changes the answer
        pass


def main() -> int:
    try:
        event = json.load(sys.stdin)
        command = event.get("tool_input", {}).get("command", "")
        why = reason(command, event.get("cwd", ""))
    except Exception:  # fail open
        return 0
    if why:
        log(event, command, why)
        print(f"Refused by .claude/hooks/pre_bash.py: {why}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

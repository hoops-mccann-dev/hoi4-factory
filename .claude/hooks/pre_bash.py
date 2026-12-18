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

PY = r"(?:python3?(?:\.\d+)?|py(?: -3(?:\.\d+)?)?|[^\s=]*scripts/py\.sh|[^\s=]*\.tools/py\.sh)"
RULES = [
    (re.compile(rf"(?:^|[;&|(]\s*){PY}(?:\s+-[A-Za-z]+)*\s*(?:$|[;&|)])"),
        "Python with no script, -c or -m: its REPL loops without a console and fills the disk (CLAUDE.md, Windows)."),
    (re.compile(r"\bdocker\s+(?:system|image|builder|volume|container|network)\s+prune\b"),
        "Docker prune removes other projects' images and volumes. Ask the maintainer (CLAUDE.md)."),
    (re.compile(r"\bdocker\s+desktop\s+(?:restart|stop)\b"),
        "Docker Desktop runs other projects. Never restart or stop it, ask the maintainer (CLAUDE.md)."),
    (RM_VAR := re.compile(r"\brm\s+-(?:[a-zA-Z]*r[a-zA-Z]*f|[a-zA-Z]*f[a-zA-Z]*r)[a-zA-Z]*\s+(?:--\s+)?\"?\$\{?(\w+)(?![^\s\"]*(?:\.work|scratchpad))"),
        "rm -rf on a variable that is not set in this command to a path under .work/ or the scratchpad. Set it in the same "
        "command (D=/abs/.work/x; rm -rf \"$D\") or write the path out (CLAUDE.md)."),
]
ALLOWED_PATH = re.compile(r"\.work|scratchpad")
ASSIGN = re.compile(r"(?:^|[\s;&|(])(\w+)=(\"[^\"]*\"|'[^']*'|[^\s;&|]+)")
FOR_WORDS = re.compile(r"\bfor\s+(\w+)\s+in\s+([^;\n]*)")
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1[^\n]*\n.*?\n\s*\2\s*(?:\n|$)", re.S)
QUOTED = re.compile(r"\"(?:[^\"\\]|\\.)*\"|'[^']*'")
COMMIT_ALL = re.compile(r"\bgit\b[^;&|]*?\bcommit\b[^;&|]*?\s(?:-[a-zA-Z]*a[a-zA-Z]*|--all)\b")
TARGET = re.compile(r"(?:\bcd\s+|\bgit\s+-C\s+)(\"[^\"]+\"|'[^']+'|\S+)")


# A quoted search pattern is not a command: grep -E "a|python|b" must not look like a bare interpreter.
SEARCH_PATTERN = re.compile(r"(\b(?:grep|egrep|fgrep|rg|pgrep|pkill|findstr|sed|awk)\b(?:\s+-[-\w=]+)*\s+)(?:\"[^\"]*\"|'[^']*')")


def set_safely(name: str, command: str) -> bool:
    """The variable is set in this command to a path under .work/ or the scratchpad, or loops over plain names
    after a cd into such a folder."""
    values = [value for key, value in ASSIGN.findall(command) if key == name]
    if values and all(ALLOWED_PATH.search(value) for value in values):
        return True
    for key, words in FOR_WORDS.findall(command):
        if key == name and "/" not in words and "$" not in words:
            return any(ALLOWED_PATH.search(target) for target in TARGET.findall(command))
    return False


def reason(command: str, cwd: str) -> str:
    # Text a heredoc writes is not run by this shell, and quoted text is an argument, not a command.
    body = HEREDOC.sub("<<EOF\n", command)
    masked = QUOTED.sub("''", SEARCH_PATTERN.sub(r"\1''", body))
    for pattern, why in RULES:
        if pattern is RM_VAR:
            if any(not set_safely(match.group(1), body) for match in RM_VAR.finditer(body)):
                return why
        elif pattern.search(masked if why.startswith("Python with no script") else body):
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

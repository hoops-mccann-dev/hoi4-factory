#!/usr/bin/env python3
"""Handover check for the coordinator state file. Prints READY or NOT READY with one line per fault.

Checks (the faults fixed by hand at the handover of 10 Dec 2026):
  1. STATE.md has at most 120 lines.
  2. The "Dated lines" section holds at most five entries.
  3. Every dated line's hour ("- 10 Dec 17:35 (clock)") is no later than the file's mtime, and the lines are in order.
  4. Every row of the Lanes table has an id cell (a session id, or a name or address for the other family and the Mac).
  5. Every backticked path ending in .md, .py, .sh, .txt or .json resolves: beside the file, under the repository
     root, in the folder's archive/, or as an absolute path. Paths on the Mac (hoi4-macos-native/...) and in other
     repositories are skipped.
  6. Every entry at the top of the state file's folder that is older than two days is named in STATE.md, in an
     OPEN-LIST file or in LEDGERS. Anything else goes to archive/ (17 Dec 2026: the folder had grown to 50 entries of
     replaced briefs, plans and reports that nothing moved out).
  7. A warning, not a fault: a lane's RESUME named in the Lanes table shows no date of the last three days in its
     first 15 lines (17 Dec 2026: three lanes had a RESUME head a week old).

Usage: scripts/py.sh scripts/handoff_check.py [.work/coordinator-notes/STATE.md]
Exit 0 READY, 1 NOT READY, 2 the file cannot be read. Reads only, writes nothing, no model turns.
"""
import datetime
import os
import re
import sys

MONTHS = {m: i for i, m in enumerate(
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], 1)}
MAX_LINES = 120
MAX_DATED = 5
SKIP_PREFIXES = ("hoi4-macos-native/", "ai-video-editor/", "C:\\zlog", "docs/", "scripts/", "bench/", "tools/")
DATED = re.compile(r"^- (\d{1,2}) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) (\d{2}):(\d{2})")
STALE_DAYS = 2
# Living files that stay at the top whether or not STATE names them.
LEDGERS = ("STATE.md", "STATE-HISTORY-to-2026-12-10.md", "OPEN-LIST.md", "OWNER-PREFERENCES.md", "anthropic-api-spend.md",
    "tripo-credit-ledger.md", "wsl-root-log.md", "wsl-cache-drops.log", "NO-WINDOWS-GAME", "archive")
RESUME_DAYS = 3
RESUME_HEAD = 15
HEAD_DATE = re.compile(r"\b(\d{1,2}) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\b|\b(\d{4})-(\d{2})-(\d{2})\b")
PATH = re.compile(r"`([^`\s]+\.(?:md|py|sh|txt|json))`")


def section(lines, title_start):
    out, on = [], False
    for ln in lines:
        if ln.startswith("## "):
            on = ln.startswith("## " + title_start)
            continue
        if on:
            out.append(ln)
    return out


def check(path):
    faults = []
    try:
        text = open(path, "rb").read().decode("utf-8")
        mtime = datetime.datetime.fromtimestamp(os.path.getmtime(path))
    except OSError as e:
        print(f"CANNOT READ {path}: {e}")
        return 2
    lines = text.split("\n")
    if text.endswith("\n"):
        lines = lines[:-1]
    here = os.path.dirname(os.path.abspath(path))
    repo = os.path.abspath(os.path.join(here, "..", ".."))

    if len(lines) > MAX_LINES:
        faults.append(f"length: {len(lines)} lines, the limit is {MAX_LINES}")

    dated = [ln for ln in section(lines, "Dated lines") if ln.startswith("- ")]
    if len(dated) > MAX_DATED:
        faults.append(f"dated lines: {len(dated)}, the limit is {MAX_DATED}. Move the older ones to the history file")
    prev = None
    for ln in dated:
        m = DATED.match(ln)
        if not m:
            faults.append(f"dated line without a 'D Mon HH:MM' hour: {ln[:60]}")
            continue
        day, mon, hh, mm = int(m.group(1)), MONTHS[m.group(2)], int(m.group(3)), int(m.group(4))
        year = mtime.year if mon <= mtime.month else mtime.year - 1
        try:
            when = datetime.datetime(year, mon, day, hh, mm)
        except ValueError:
            faults.append(f"impossible date: {ln[:40]}")
            continue
        if when > mtime + datetime.timedelta(minutes=1):
            faults.append(f"hour later than the file's mtime {mtime:%d %b %H:%M}: {ln[:40]}")
        if prev and when < prev:
            faults.append(f"out of order: {ln[:40]}")
        prev = when

    rows = [ln for ln in section(lines, "Lanes") if ln.startswith("|") and not ln.startswith("|---")]
    warnings = []
    for ln in rows[1:]:
        for resume in re.findall(r"`([^`\s]*RESUME[^`\s]*\.md)`", ln):
            found = next((c for c in (os.path.join(here, resume), os.path.join(repo, resume)) if os.path.isfile(c)), None)
            if found and not recent_head(found, mtime):
                warnings.append(f"warning: {resume} shows no date of the last {RESUME_DAYS} days in its first {RESUME_HEAD} lines")
    for ln in rows[1:]:
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if len(cells) < 2 or not cells[1]:
            faults.append(f"lane row without an id: {cells[0] if cells else ln[:40]}")

    for p in sorted(set(PATH.findall(text))):
        if p.startswith(SKIP_PREFIXES) or "*" in p or "<" in p:
            continue
        cands = [p] if os.path.isabs(p) else [os.path.join(here, p), os.path.join(repo, p),
            os.path.join(here, "archive", os.path.basename(p))]
        if not any(os.path.exists(c) for c in cands):
            faults.append(f"pointer does not resolve: {p}")

    named = text
    for entry in os.listdir(here):
        if entry.startswith("OPEN-LIST") and entry.endswith(".md"):
            named += open(os.path.join(here, entry), "rb").read().decode("utf-8", "replace")
    limit = mtime.timestamp() - STALE_DAYS * 86400
    for entry in sorted(os.listdir(here)):
        full = os.path.join(here, entry)
        if entry in LEDGERS or entry.startswith(".") or os.path.getmtime(full) > limit or entry in named:
            continue
        faults.append(f"stale: {entry} is older than {STALE_DAYS} days and named nowhere live. Move it to archive/ or name its reader")

    if faults:
        print("NOT READY")
        for f in faults + warnings:
            print("- " + f)
        return 1
    print("READY")
    for w in warnings:
        print("- " + w)
    return 0


def recent_head(path, now):
    """True when the first lines of a lane's RESUME carry a date within RESUME_DAYS of the state file's time."""
    head = "\n".join(open(path, "rb").read().decode("utf-8", "replace").split("\n")[:RESUME_HEAD])
    for m in HEAD_DATE.finditer(head):
        try:
            if m.group(1):
                mon = MONTHS[m.group(2)]
                when = datetime.datetime(now.year if mon <= now.month else now.year - 1, mon, int(m.group(1)))
            else:
                when = datetime.datetime(int(m.group(3)), int(m.group(4)), int(m.group(5)))
        except ValueError:
            continue
        if abs((now - when).days) <= RESUME_DAYS:
            return True
    return False


if __name__ == "__main__":
    default = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".work", "coordinator-notes", "STATE.md")
    sys.exit(check(sys.argv[1] if len(sys.argv) > 1 else default))

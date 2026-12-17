#!/usr/bin/env python3
"""Keep the decision index, the by-topic page and the status marks in sync with the topic files.

The topic files in docs/decisions/ hold three tables each: In force, Decisions and
Replaced or expired. Those tables are the source of truth. This script derives:

- docs/decisions/index.json, one machine-readable record per table row.
- docs/decisions/topics/<topic>.md, the rules in force on each topic across all files.
- the topic map block in docs/decisions/README.md.
- an anchor and a status mark in the ID cell of every Decisions row, and links in the
  Full entry column of In force rows and the By or until column of Replaced rows.

Usage: scripts/py.sh scripts/decisions_index.py --write   (regenerate everything)
       scripts/py.sh scripts/decisions_index.py --check   (fail when anything is stale)
Row text other than those cells is never changed.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEC = ROOT / "docs" / "decisions"
FILES = ["operations", "factory", "agent-tools", "kit", "setup", "live-tools", "imagegen", "3d", "mods"]

TOKEN = re.compile(r"\b(?:3D-\d+[a-z]?|ADR-\d+|W\d+-\d+|S\d\d-\d+|[DMR]-\d+[a-z]?|D\d+|[PE]\d+)\b")
ANCHOR_HTML = re.compile(r'<a id="[^"]*"></a>')
MARK = re.compile(r"<br>\*[^*]*\*")
MD_LINK = re.compile(r"\[([^\]]*)\]\(([^)]*)\)")

# slug, title, one-line scope, group regex (matches the In force group heading), text regex, files
TOPICS = [
    ("approvals", "Approvals and autonomy", "What agents may do without asking, and what waits for the maintainer.",
     r"Approvals", r"without asking|need no approval|true blockers", ()),
    ("game-launches", "Game launches", "When and how Hearts of Iron IV may be started on the maintainer's machines.",
     r"Game launches", r"game launch|launch the game|Windows game|isolated WSL|start(ing)? (the )?game|in-game check", ()),
    ("sessions", "Sessions and coordination", "How sessions, coordinators, subagents and worktrees are run.",
     r"Sessions", r"coordinator|worktree|subagent|handover|check-in", ()),
    ("usage-and-pacing", "Usage and pacing", "Weekly usage, session limits, model and effort choices.",
     r"Usage", r"usage|pacing|effort|Fable|Opus|Sonnet|Haiku|weekly limit|session limit", ()),
    ("heavy-jobs", "Heavy jobs and machine load", "The slot pool, memory and disk lines, exclusive game and benchmark runs.",
     None, r"heavy|slot pool|memory line|disk line|exclusive", ()),
    ("releases-and-promotion", "Releases and promotion", "Release cadence, pins and what a promotion involves.",
     None, r"release|promotion|promote", ()),
    ("trailers-and-video", "Trailers and video", "Trailers and promotion videos, their standards and order.",
     None, r"trailer|video", ()),
    ("money-keys-privacy", "Money, keys and private material", "Spending, API keys, accounts and what stays private.",
     r"Money", r"spend|budget|paid plan|subscription|private (material|repositor|note)|API key", ()),
    ("issues-and-github", "Issues, pull requests and GitHub", "Tickets, merges, pushes and repository rules.",
     None, r"GitHub issue|pull request|merge|force push|\bpush(es)?\b", ()),
    ("machines", "Machines and platforms", "Windows, Mac and WSL rules.",
     None, r"\bMac\b|macOS|WSL|Windows|Linux", ()),
    ("tripo", "Tripo", "The Tripo 3D generation route and its referral link.", None, r"Tripo", ()),
    ("meshy", "Meshy", "The Meshy 3D generation route.", None, r"Meshy", ()),
    ("3d-route", "3D route and production", "The kit's 3D route, models, animation and review rules.", None, r"", ("3d",)),
    ("zin", "ZIN", "Decisions governing the ZIN mod.", None, r"\bZIN\b", ()),
    ("chaos-redux", "Chaos Redux", "Decisions governing the Chaos Redux mod.", None, r"Chaos Redux", ()),
    ("factory-product", "HOI4 Factory product", "The hosted product, its architecture and stages.", None, r"", ("factory",)),
    ("agent-tools", "HOI4 Agent Tools", "The MCP server and the shared Rust engine.", None, r"", ("agent-tools",)),
    ("kit", "The kit", "The Agentic HOI4 Modding kit, its skills and wiki.", None, r"", ("kit",)),
    ("setup", "HOI4 Agentic Setup", "The installer app.", None, r"", ("setup",)),
    ("live-tools", "HOI4 Live Tools", "In-game testing.", None, r"", ("live-tools",)),
    ("imagegen", "hoi4-imagegen", "Image generation for HOI4 assets.", None, r"", ("imagegen",)),
    ("quality", "Quality, tests and benchmarks", "Quality bars, acceptance and benchmark rules.",
     None, r"quality bar|benchmark|acceptance|regression", ()),
]


def slug(ident: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", ident.lower()).strip("-")


def cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def clean_id(cell: str) -> str:
    cell = ANCHOR_HTML.sub("", cell)
    cell = MARK.sub("", cell)
    cell = MD_LINK.sub(lambda m: m.group(1), cell)
    return cell.replace("**", "").strip()


def ids_of(label: str) -> list[str]:
    return TOKEN.findall(re.sub(r"\([^)]*\)", "", label)) or TOKEN.findall(label)


def split_sections(text: str) -> dict[str, list[int]]:
    """Map section name to the line indexes of its table rows."""
    out: dict[str, list[int]] = {}
    current = None
    for i, line in enumerate(text.split("\n")):
        if line.startswith("## "):
            current = line[3:].strip()
            out[current] = []
        elif current and line.startswith("|"):
            out[current].append(i)
    return out


def load():
    data = {}
    for name in FILES:
        path = DEC / f"{name}.md"
        lines = path.read_text(encoding="utf-8").split("\n")
        secs = split_sections("\n".join(lines))
        data[name] = {"lines": lines, "secs": secs}
    return data


def build(data):
    """Return (records, anchor_of, status_of). Does not touch files."""
    # Pass 1: dated record anchors
    anchor_of: dict[str, tuple[str, str]] = {}
    for name, d in data.items():
        for i in d["secs"].get("Decisions", []):
            c = cells(d["lines"][i])
            if c[0] in ("ID", "") or set(c[0]) <= set("-: "):
                continue
            label = clean_id(c[0])
            for ident in ids_of(label)[:1]:
                anchor_of.setdefault(ident, (name, slug(ident)))
    # Pass 2: replaced or expired
    state: dict[str, list[dict]] = {}
    replaced_rows = []
    for name, d in data.items():
        for i in d["secs"].get("Replaced or expired", []):
            c = cells(d["lines"][i])
            if c[0] in ("ID", "") or set(c[0]) <= set("-: ") or len(c) < 3:
                continue
            label = clean_id(c[0])
            ident = (ids_of(label) or [label])[0]
            by_text = MD_LINK.sub(r"\1", c[2])
            rec = {
                "id": ident, "label": label, "file": name, "status": c[1].lower(),
                "partial": "(" in label, "by": by_text,
                "replaced_by": [t for t in TOKEN.findall(by_text) if t != ident] if c[1].lower() == "replaced" else [],
            }
            state.setdefault(ident, []).append(rec)
            replaced_rows.append(rec)
    # Pass 3: In force rows
    records = []
    amended: dict[str, list[str]] = {}
    for name, d in data.items():
        group = ""
        for i in d["secs"].get("In force", []):
            c = cells(d["lines"][i])
            if c[0] in ("ID", "") and c[1:2] == ["Since"] or set(c[0]) <= set("-: "):
                continue
            if c[0].startswith("**") and len(c) >= 2 and not c[1]:
                group = c[0].strip("*").strip()
                continue
            if len(c) < 4:
                continue
            label = clean_id(c[0])
            idl = ids_of(label)
            if not idl:
                idl = [label]
            summary = MD_LINK.sub(r"\1", c[2])
            links = MD_LINK.findall(c[3])
            target = links[0][1] if links else ""
            am = re.findall(r"[Aa]mended by ([^.]*)", summary)
            amended_by = sorted({t for chunk in am for t in TOKEN.findall(chunk) if t not in idl})
            for ident in idl:
                if amended_by:
                    amended.setdefault(ident, [])
                    amended[ident] = sorted(set(amended[ident]) | set(amended_by))
            records.append({
                "ids": idl, "id": idl[0], "label": label, "file": name, "group": group,
                "since": c[1], "status": "in force", "rule": summary, "target": target,
                "amended_by": amended_by, "replaces": [], "replaced_by": [], "topics": [],
                "row": i,
            })
    # topics
    for r in records:
        hay = f"{r['label']} {r['group']} {r['rule']}"
        for tslug, _t, _d, grp, rx, files in TOPICS:
            hit = (r["file"] in files) or (grp and re.search(grp, r["group"])) or (rx and re.search(rx, hay, re.I))
            if hit:
                r["topics"].append(tslug)
    # supersedes
    for rec in replaced_rows:
        for by in rec["replaced_by"]:
            for r in records:
                if by in r["ids"] and rec["id"] not in r["replaces"]:
                    r["replaces"].append(rec["id"])
    return records, replaced_rows, anchor_of, state, amended


def status_text(ident, state, amended, anchor_of, here):
    parts = []

    def link(t):
        if t in anchor_of:
            f, a = anchor_of[t]
            return f"[{t}]({'' if f == here else f + '.md'}#{a})"
        return t

    for rec in state.get(ident, []):
        if rec["status"] == "replaced":
            tag = "Partly replaced" if rec["partial"] else "Replaced"
            who = ", ".join(link(t) for t in rec["replaced_by"])
            parts.append(f"{tag} by {who}" if who else tag)
        else:
            parts.append("Partly expired" if rec["partial"] else "Expired")
    if ident in amended:
        parts.append("Amended by " + ", ".join(link(t) for t in amended[ident]))
    return " and ".join(parts)


def keep(old: str, new_cells: list[str]) -> str:
    """Return the old line untouched when its cells did not change."""
    return old if cells(old) == new_cells else "| " + " | ".join(new_cells) + " |"


def rewrite_tables(data, records, replaced_rows, anchor_of, state, amended):
    """Return {file: new lines} with anchors, marks and links applied."""
    out = {}
    for name, d in data.items():
        lines = list(d["lines"])
        for i in d["secs"].get("Decisions", []):
            c = cells(lines[i])
            if c[0] == "ID" or set(c[0]) <= set("-: ") or not c[0]:
                continue
            label = clean_id(c[0])
            ident = (ids_of(label) or [label])[0]
            mark = status_text(ident, state, amended, anchor_of, name)
            cell = f'<a id="{slug(ident)}"></a>{label}' + (f"<br>*{mark}*" if mark else "")
            c[0] = cell
            lines[i] = keep(lines[i], c)
        for i in d["secs"].get("In force", []):
            c = cells(lines[i])
            if len(c) < 4 or not c[3] or c[0] == "ID" or set(c[0]) <= set("-: "):
                continue
            ids = ids_of(clean_id(c[0]))
            m = re.search(r"\]\(#decisions\)|\]\(#d-[^)]*\)|\]\(#[0-9a-z-]+\)", c[3])
            if m:
                for ident in ids:
                    if anchor_of.get(ident, ("",))[0] == name:
                        c[3] = c[3][: m.start()] + f"](#{anchor_of[ident][1]})" + c[3][m.end():]
                        break
            lines[i] = keep(lines[i], c)
        for i in d["secs"].get("Replaced or expired", []):
            c = cells(lines[i])
            if len(c) < 3 or c[0] == "ID" or set(c[0]) <= set("-: "):
                continue
            ident = (ids_of(clean_id(c[0])) or [""])[0]
            by = MD_LINK.sub(r"\1", c[2])

            def relink(m, name=name):
                t = m.group(0)
                if t in anchor_of:
                    f, a = anchor_of[t]
                    return f"[{t}]({'' if f == name else f + '.md'}#{a})"
                return t

            c[2] = TOKEN.sub(relink, by) if c[1].lower() == "replaced" else by
            if ident in anchor_of and anchor_of[ident][0]:
                f, a = anchor_of[ident]
                label = clean_id(c[0])
                c[0] = f"[{label}]({'' if f == name else f + '.md'}#{a})" if label else c[0]
            lines[i] = keep(lines[i], c)
        out[name] = lines
    return out


def entry_link(rec, anchor_of):
    best = None
    for ident in rec["ids"]:
        if ident in anchor_of:
            f, a = anchor_of[ident]
            best = f"{f}.md#{a}"
            break
    if best:
        return best
    t = rec["target"]
    if t.startswith("#"):
        return f"{rec['file']}.md{t}"
    return t


def make_index(records, replaced_rows, anchor_of, state):
    items = []
    for r in records:
        items.append({
            "id": r["id"], "ids": r["ids"], "label": r["label"], "file": f"{r['file']}.md",
            "group": r["group"], "since": r["since"], "status": "in force",
            "topics": r["topics"], "rule": r["rule"],
            "entry": entry_link(r, anchor_of), "replaces": r["replaces"], "amended_by": r["amended_by"],
        })
    for r in replaced_rows:
        items.append({
            "id": r["id"], "ids": [r["id"]], "label": r["label"], "file": f"{r['file']}.md",
            "group": "", "since": "", "status": r["status"], "topics": [],
            "rule": r["by"], "entry": (f"{anchor_of[r['id']][0]}.md#{anchor_of[r['id']][1]}"
                                        if r["id"] in anchor_of else ""),
            "replaced_by": r["replaced_by"], "partial": r["partial"],
        })
    return {
        "generated_by": "scripts/decisions_index.py",
        "note": "Derived from the tables in docs/decisions/*.md. Edit the tables, then run scripts/py.sh scripts/decisions_index.py --write.",
        "topics": [{"slug": s, "title": t, "scope": d} for s, t, d, *_ in TOPICS],
        "decisions": items,
    }


def sort_key(r):
    return (r["since"], r["id"])


def rebase(link: str) -> str:
    """Make a link written for docs/decisions/ work from docs/decisions/topics/."""
    if not link or link.startswith(("http", "#")):
        return link
    return "../" + link


def topic_pages(records, replaced_rows, anchor_of):
    pages = {}
    for tslug, title, desc, *_ in TOPICS:
        rows = sorted([r for r in records if tslug in r["topics"]], key=sort_key)
        out = [f"# {title}", "",
               "Generated by `scripts/decisions_index.py`. Do not edit. Edit the tables in the topic files and run `scripts/py.sh scripts/decisions_index.py --write`.",
               "", f"{desc} These are the rules in force on this topic across every decision file, oldest first. The link on each ID opens the full dated entry. A decision can appear under several topics. All topics are listed in the [README](../README.md#topic-map).",
               "", "| ID | Since | Rule in force |", "|---|---|---|"]
        for r in rows:
            link = rebase(entry_link(r, anchor_of))
            idtxt = f"[{r['label']}]({link})" if link else r["label"]
            out.append(f"| {idtxt} | {r['since']} | {r['rule']} |")
        ids_here = {i for r in rows for i in r["ids"]}
        rel = [x for x in replaced_rows if x["id"] in ids_here or any(b in ids_here for b in x["replaced_by"])]
        if rel:
            out += ["", "## Replaced or expired on this topic", ""]
            for x in rel:
                link = rebase(f"{anchor_of[x['id']][0]}.md#{anchor_of[x['id']][1]}") if x["id"] in anchor_of else ""
                nm = f"[{x['label']}]({link})" if link else x["label"]
                out.append(f"- {nm}: " + (f"replaced by {x['by']}" if x["status"] == "replaced" else f"expired, {x['by']}"))
        pages[DEC / "topics" / f"{tslug}.md"] = "\n".join(out) + "\n"
    return pages


MAP_START = "<!-- topic-map:start -->"
MAP_END = "<!-- topic-map:end -->"


def topic_map_block(records):
    rows = [MAP_START, "", "| Topic | Rules in force, with IDs |", "|---|---|"]
    for tslug, title, _d, *_ in TOPICS:
        ids = sorted({r["id"] for r in records if tslug in r["topics"]}, key=lambda s: (re.sub(r"\d+.*", "", s), int(re.sub(r"\D", "", s) or 0), s))
        shown = ", ".join(ids[:14]) + (f" and {len(ids) - 14} more" if len(ids) > 14 else "")
        rows.append(f"| [{title}](topics/{tslug}.md) | {shown} |")
    rows += ["", MAP_END]
    return "\n".join(rows)


def render_readme(records):
    p = DEC / "README.md"
    text = p.read_text(encoding="utf-8")
    block = topic_map_block(records)
    if MAP_START in text:
        text = re.sub(re.escape(MAP_START) + r".*?" + re.escape(MAP_END), lambda m: block, text, flags=re.S)
    return text


def table_problems(data) -> list[str]:
    """Every row of a table must have as many cells as its header, or the row would be dropped."""
    problems = []
    for name, d in data.items():
        for sec, rows in d["secs"].items():
            if not rows:
                continue
            want = len(cells(d["lines"][rows[0]]))
            for i in rows[1:]:
                got = len(cells(d["lines"][i]))
                if got != want:
                    problems.append(f"docs/decisions/{name}.md line {i + 1} ({sec}): {got} cells, header has {want}")
    return problems


def unruled(records, anchor_of, state) -> list[str]:
    """A dated decision that no table states as a rule would be missing from the index and every topic page."""
    ruled = {ident for r in records for ident in r["ids"]}
    return [ident for ident in anchor_of if ident not in ruled and ident not in state]


def generate():
    data = load()
    bad = table_problems(data)
    if bad:
        raise SystemExit("table rows with the wrong number of cells:\n  " + "\n  ".join(bad))
    records, replaced_rows, anchor_of, state, amended = build(data)
    lost = unruled(records, anchor_of, state)
    if lost:
        raise SystemExit("decisions with neither an 'In force' row nor a 'Replaced or expired' row: " + ", ".join(lost))
    files = {}
    for name, lines in rewrite_tables(data, records, replaced_rows, anchor_of, state, amended).items():
        files[DEC / f"{name}.md"] = "\n".join(lines)
    files[DEC / "index.json"] = json.dumps(make_index(records, replaced_rows, anchor_of, state), indent=2, ensure_ascii=False) + "\n"
    files.update(topic_pages(records, replaced_rows, anchor_of))
    files[DEC / "README.md"] = render_readme(records)
    return files, records


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--write", action="store_true")
    g.add_argument("--check", action="store_true")
    ap.add_argument("--stats", action="store_true")
    args = ap.parse_args(argv)
    files, records = generate()
    if args.stats:
        print(len(records), "in force rows")
    stale = []
    for path, text in files.items():
        cur = path.read_text(encoding="utf-8") if path.exists() else None
        if cur != text:
            stale.append(path.relative_to(ROOT).as_posix())
            if args.write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8", newline="\n")
    if args.check:
        if stale:
            print("stale, run scripts/py.sh scripts/decisions_index.py --write:", *stale, sep="\n  ")
            return 1
        print("decision index is current")
    else:
        print("updated:", *stale, sep="\n  ") if stale else print("already current")
    return 0


if __name__ == "__main__":
    sys.exit(main())

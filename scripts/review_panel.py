#!/usr/bin/env python3
"""Check a review item file and make the panel the maintainer answers in (D-410).

Run: scripts/py.sh scripts/review_panel.py <items.json>
Writes <folder of items.json>/out/ and prints what the chat does next.
The item format is in the review-panel skill, a filled example in scripts/review-panel/example/items.json.
"""
import argparse
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
KIT = HERE / "review-panel"
CDN = "https://cdn.jsdelivr.net/gh/hoops-mccann-dev/hoi4-factory@{sha}/scripts/review-panel/"
PICTURES = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".svg"}
SOUNDS = {".wav", ".mp3"}
TOP = {"title", "id", "text", "accept", "sections"}
SECTION = {"title", "text", "options", "recommended", "unit", "total", "lost", "items"}
ITEM = {"id", "name", "text", "size", "unit", "options", "recommended", "why", "lost", "more", "pictures", "sounds", "single", "step", "command", "parts"}


class Problems(Exception):
    def __init__(self, lines):
        super().__init__("\n".join(lines))
        self.lines = lines


def read_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8-sig"))
    except OSError as exc:
        raise Problems([f"cannot read {path}: {exc.strerror}"]) from exc
    except ValueError as exc:
        raise Problems([f"{path.name} is not valid JSON: {exc}"]) from exc


class Check:
    """The checks that the review panel and the results panel share. Every fault lands in `bad`."""

    def __init__(self, folder):
        self.folder, self.bad = folder, []

    def text(self, obj, key, where, needed=False):
        value = obj.get(key)
        if value is None and not needed:
            return None
        if not isinstance(value, str) or not value.strip():
            self.bad.append(f'{where}: "{key}" is ' + ("missing" if value is None else "empty" if isinstance(value, str) else "not a text"))
            return None
        return value.strip()

    def unknown(self, obj, allowed, where):
        for key in obj:
            if key not in allowed:
                self.bad.append(f'{where}: unknown field "{key}" (allowed: {", ".join(sorted(allowed))})')

    def file(self, src, where, kind="picture", allowed=PICTURES):
        if not isinstance(src, str) or not src.strip():
            self.bad.append(f"{where}: a {kind} has no file name")
            return None
        file = (self.folder / src).resolve()
        if file.suffix.lower() not in allowed:
            self.bad.append(f"{where}: {kind} {src} is not one of {', '.join(sorted(allowed))}")
        elif not file.is_file():
            self.bad.append(f"{where}: {kind} not found: {src}")
        return file


def load(path):
    """Read, check and complete an item file. Raises Problems with every fault found."""
    path = Path(path)
    raw, check = read_json(path), Check(path.parent)
    bad, text, unknown, picture = check.bad, check.text, check.unknown, check.file

    def options(value, where):
        if not isinstance(value, list) or len(value) < 2:
            bad.append(f'{where}: "options" needs a list of at least two answers')
            return []
        out = []
        for one in value:
            one = {"name": one} if isinstance(one, str) else one
            if not isinstance(one, dict):
                bad.append(f"{where}: an option is neither a text nor an object")
                continue
            unknown(one, {"name", "text", "picture"}, f"{where}, option")
            opt = {k: v for k in ("name", "text") if (v := text(one, k, f"{where}, option", k == "name"))}
            if one.get("picture") is not None:
                opt["picture"] = picture(one["picture"], where)
            if "name" in opt:
                out.append(opt)
        names = [o["name"] for o in out]
        for name in sorted({n for n in names if names.count(n) > 1}):
            bad.append(f'{where}: the option "{name}" is there twice')
        if len(out) > 9:
            bad.append(f"{where}: more than nine options")
        return out

    def is_size(value):
        return not isinstance(value, bool) and isinstance(value, (int, float)) and 0 <= value < 1e15

    def parts(value, one, names, at):
        """A group in one item: the reader unticks what the named option should not cover."""
        if not isinstance(value, dict) or not isinstance(value.get("list"), list) or len(value["list"]) < 2:
            bad.append(f'{at}: "parts" needs an option and a list of at least two parts')
            return
        unknown(value, {"option", "list"}, f"{at}, parts")
        if value.get("option") not in names:
            bad.append(f'{at}: the parts belong to "{value.get("option")}", which is not one of its options')
        out = []
        for part in value["list"]:
            part = {"name": part} if isinstance(part, str) else part if isinstance(part, dict) else {}
            unknown(part, {"name", "size", "text"}, f"{at}, part")
            new_part = {k: v for k in ("name", "text") if (v := text(part, k, f"{at}, part", k == "name"))}
            if part.get("size") is not None:
                if is_size(part["size"]):
                    new_part["size"] = part["size"]
                else:
                    bad.append(f'{at}: the size of a part must be a number')
            out.append(new_part)
        found = [p.get("name") for p in out]
        if len(set(found)) < len(found):
            bad.append(f"{at}: two parts have the same name")
        sized = [p["size"] for p in out if "size" in p]
        if sized and len(sized) < len(out):
            bad.append(f"{at}: give every part a size, or none")
        elif sized and "size" in one and abs(sum(sized) - one["size"]) > 0.05:
            bad.append(f'{at}: the sizes of the parts add up to {sum(sized):.1f}, but "size" says {one["size"]}')
        elif not sized and "size" in one:
            bad.append(f"{at}: give the sizes at the parts, not at the item")
        one["parts"] = {"option": value.get("option"), "list": out}

    if not isinstance(raw, dict):
        raise Problems([f"{path.name}: the file must hold one object with title and sections"])
    unknown(raw, TOP, "file")
    data = {"title": text(raw, "title", "file", True), "id": text(raw, "id", "file") or path.resolve().parent.name, "sections": []}
    if intro := text(raw, "text", "file"):
        data["text"] = intro
    if accept := text(raw, "accept", "file"):
        data["accept"] = accept
    sections = raw.get("sections")
    if not isinstance(sections, list) or not sections:
        raise Problems(bad + ['file: "sections" needs a list with at least one section'])
    seen = {}
    for number, sec in enumerate(sections, 1):
        where = f"section {number}"
        if not isinstance(sec, dict):
            bad.append(f"{where}: is not an object")
            continue
        unknown(sec, SECTION, where)
        new = {"title": text(sec, "title", where, True), "items": []}
        where = f'section "{new["title"] or number}"'
        if intro := text(sec, "text", where):
            new["text"] = intro
        if lost := text(sec, "lost", where):
            new["lost"] = lost
        unit = text(sec, "unit", where)
        items = sec.get("items")
        if not isinstance(items, list) or not items:
            bad.append(f'{where}: "items" needs a list with at least one item')
            items = []
        for index, item in enumerate(items, 1):
            at = f"{where}, item {index}"
            if not isinstance(item, dict):
                bad.append(f"{at}: is not an object")
                continue
            unknown(item, ITEM, at)
            one = {k: text(item, k, at, True) for k in ("id", "name", "text")}
            at = f'item "{one["id"] or index}" in {where}'
            if one["id"]:
                if not re.fullmatch(r"[A-Za-z0-9._-]{1,40}", one["id"]):
                    bad.append(f"{at}: the id may hold letters, digits, dot, dash and underscore, at most 40")
                if one["id"] in seen:
                    bad.append(f'{at}: the id is used twice, also in {seen[one["id"]]}')
                seen[one["id"]] = where
            for key in ("why", "lost", "more", "step", "command"):
                if value := text(item, key, at):
                    one[key] = value
            if "lost" not in item and "lost" not in new:
                bad.append(f'{at}: "lost" is missing. Say what is lost with the recommendation, or once for the whole section')
            if item.get("single") is not None:
                if item["single"] is not True and not (isinstance(item["single"], str) and item["single"].strip()):
                    bad.append(f'{at}: "single" is true, or a sentence that says why only he can answer')
                one["single"] = item["single"]
            if item.get("size") is None and isinstance(item.get("parts"), dict):
                sized = [p.get("size") for p in item["parts"].get("list") or [] if isinstance(p, dict)]
                if sized and all(is_size(s) for s in sized):
                    item["size"] = round(sum(sized), 1)
            if item.get("size") is not None:
                if not is_size(item["size"]):
                    bad.append(f'{at}: "size" must be a number, with the unit in "unit"')
                else:
                    one["size"] = item["size"]
                    if u := text(item, "unit", at) or unit:
                        one["unit"] = u
            one["options"] = options(item.get("options", sec.get("options")), at)
            one["recommended"] = item.get("recommended", sec.get("recommended"))
            names = [o["name"] for o in one["options"]]
            if not one["recommended"]:
                bad.append(f'{at}: "recommended" is missing. Every item needs a recommendation')
            elif names and one["recommended"] not in names:
                bad.append(f'{at}: recommended "{one["recommended"]}" is not one of its options ({", ".join(names)})')
            if item.get("parts") is not None:
                parts(item["parts"], one, names, at)
            for key, kind, allowed in (("pictures", "picture", PICTURES), ("sounds", "sound", SOUNDS)):
                if item.get(key) is None:
                    continue
                if not isinstance(item[key], list) or not item[key]:
                    bad.append(f'{at}: "{key}" needs a list of files')
                    continue
                one[key] = []
                for pic in item[key]:
                    pic = {"src": pic} if isinstance(pic, str) else pic if isinstance(pic, dict) else {}
                    unknown(pic, {"src", "label"}, f"{at}, {kind}")
                    new_pic = {"src": picture(pic.get("src"), at, kind, allowed)}
                    if label := text(pic, "label", f"{at}, {kind}"):
                        new_pic["label"] = label
                    one[key].append(new_pic)
            new["items"].append(one)
        if sec.get("total") is not None:
            total = sec["total"]
            if not isinstance(total, dict):
                bad.append(f'{where}: "total" must be an object with option and label')
            else:
                unknown(total, {"option", "label"}, f"{where}, total")
                option, label = (text(total, k, f"{where}, total", True) for k in ("option", "label"))
                if option and not any(o["name"] == option for i in new["items"] for o in i["options"]):
                    bad.append(f'{where}: the total counts "{option}", which no item has as an option')
                units = {i.get("unit", "") for i in new["items"] if "size" in i}
                if len(units) > 1:
                    bad.append(f"{where}: a total needs one unit, found {', '.join(sorted(units))}")
                new["total"] = {"option": option, "label": label, "unit": next(iter(units), "")}
        data["sections"].append(new)
    if bad:
        raise Problems(bad)
    return data


def script_json(data):
    """JSON that is safe inside a <script>: no text in it can close the tag or open a comment."""
    out = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    for char in "<>&\u2028\u2029":
        out = out.replace(char, f"\\u{ord(char):04x}")
    return out


def file_slots(data):
    """Every place that names a picture or a sound."""
    for sec in data["sections"]:
        for item in sec["items"]:
            for pic in item.get("pictures", []) + item.get("sounds", []):
                yield pic, "src"
            for opt in item["options"]:
                if "picture" in opt:
                    yield opt, "picture"


def published_commit():
    """The commit on origin/main whose panel code equals the local one, or None."""
    def git(*args):
        return subprocess.run(["git", "-C", str(HERE), *args], capture_output=True, text=True, encoding="utf-8", check=False)
    files = ["review-panel/panel.js", "review-panel/panel.css"]
    if git("diff", "--quiet", "origin/main", "--", *files).returncode:
        return None
    sha = git("log", "-1", "--format=%H", "origin/main", "--", *files).stdout.strip()
    return sha if re.fullmatch(r"[0-9a-f]{40}", sha) else None


def fingerprint(data):
    """Six characters that change with any text, option or picture, so an answer names the list it was given on."""
    mark = hashlib.sha256(json.dumps(data, sort_keys=True, default=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()).encode())
    return mark.hexdigest()[:6]


def inline(data, sha):
    """The fragment for show_widget. The code comes from the public repository, so the chat sends only the items."""
    css, js = ((KIT / n).read_text(encoding="utf-8") for n in ("panel.css", "panel.js"))
    if sha:
        base = CDN.format(sha=sha)
        style, code = f'<link rel="stylesheet" href="{base}panel.css">', f'<script src="{base}panel.js"></script>'
    else:
        style, code = f"<style>{css}</style>", f"<script>{js}</script>"
    return (f'{style}\n<h2 class="sr-only">{html.escape(data["title"])}</h2>\n'
            '<div id="review-panel">The panel did not load. Ask for the page version.</div>\n'
            f"<script>window.REVIEW_PANEL={script_json(data)}</script>\n{code}\n")


def page(data):
    parts = {
        "TITLE": html.escape(data["title"]),
        "TEXT": f'<p>{html.escape(data["text"])}</p>' if data.get("text") else "",
        "BASE": (KIT / "base.css").read_text(encoding="utf-8"),
        "CSS": (KIT / "panel.css").read_text(encoding="utf-8"),
        "JS": (KIT / "panel.js").read_text(encoding="utf-8"),
        "DATA": script_json(data),
    }
    return re.sub(r"@@([A-Z]+)@@", lambda m: parts[m[1]], (KIT / "page.html").read_text(encoding="utf-8"))


def build(path, sha):
    """Write the page and, without pictures or sounds, the inline fragment. Returns what the chat needs."""
    data = load(path)
    data["code"] = fingerprint(data)
    out = Path(path).resolve().parent / "out"
    for folder in ("pictures", "sounds"):
        if (out / folder).is_dir():
            for old in (out / folder).iterdir():
                old.unlink()
    out.mkdir(exist_ok=True)
    files, names = [("index.html", out / "index.html")], {}
    for slot, key in file_slots(data):
        source = slot[key]
        if source not in names:
            suffix = source.suffix.lower()
            names[source] = f"{'sounds' if suffix in SOUNDS else 'pictures'}/{len(names) + 1}{suffix}"
            (out / names[source]).parent.mkdir(exist_ok=True)
            shutil.copyfile(source, out / names[source])
            files.append((names[source], out / names[source]))
        slot[key] = names[source]
    (out / "index.html").write_text(page(data), encoding="utf-8", newline="\n")
    fragment = out / "inline.html"
    fragment.unlink(missing_ok=True)
    if not names:
        fragment.write_text(inline(data, sha), encoding="utf-8", newline="\n")
    return {"data": data, "files": files, "inline": None if names else fragment}


def main():
    parser = argparse.ArgumentParser(description="Check a review item file and make the panel.")
    parser.add_argument("items", help="the item file, .work/review-panels/<date>-<name>/items.json")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        result = build(args.items, published_commit())
    except Problems as exc:
        print("The item file has faults, nothing was made:", file=sys.stderr)
        for line in exc.lines:
            print(f"- {line}", file=sys.stderr)
        return 1
    data = result["data"]
    count = sum(len(s["items"]) for s in data["sections"])
    print(f'OK: "{data["title"]}", {len(data["sections"])} sections, {count} items, {len(result["files"]) - 1} pictures or sounds. Panel code {data["code"]}.')
    print("\nShow the page and give him its link: call publish_files of the claude-artifacts server with")
    print(json.dumps({"title": data["title"], "icon": "checklist",
                      "files": [{"as": name, "path": str(file)} for name, file in result["files"]]}, ensure_ascii=False, indent=1))
    if result["inline"]:
        print(f"\nInside the chat, only while he sits at it: read {result['inline'].as_posix()} and send its whole text, unchanged, as widget_code of show_widget.")
    else:
        print("\nIt has pictures or sounds, so there is no version for inside the chat.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

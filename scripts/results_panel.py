#!/usr/bin/env python3
"""Check a results file and make the panel that shows finished visual work. The sister of review_panel.py.

Run: scripts/py.sh scripts/results_panel.py <results.json>
Writes <folder of results.json>/out/ and prints what the chat does next. Needs Pillow.
The format is in the results-panel skill, a filled example in scripts/results-panel/example/results.json.
"""
import argparse
import hashlib
import html
import json
import re
import shutil
import struct
import sys
from pathlib import Path

from review_panel import KIT as SHARED, PICTURES, Check, Problems, read_json, script_json

KIT = Path(__file__).resolve().parent / "results-panel"
MOVES = {"idle": "Idle", "move": "Walk", "attack": "Attack", "defend": "Defend", "retreat": "Retreat", "death": "Death"}
STATES = {
    "passed": "Passed review. Not in the mod and not seen in the game yet.",
    "in the mod": "In the mod. Not seen in the game yet.",
    "seen in the game": "In the mod and seen in the game.",
    "finished": "Finished. Not online yet.",
    "online": "Online.",
}
# kind: (pictures in the order they are shown with their label, which of them are needed, other fields)
KINDS = {
    "model": ([("reference", "Reference"), ("finished", "Finished model")], {"reference", "finished"}, {"map", "model", "sheets"}),
    "portrait": ([("original", "Original"), ("restored", "Restored"), ("final", "Final")], {"original", "restored", "final"}, set()),
    "icons": ([], set(), {"icons"}),
    "window": ([("target", "Target picture"), ("result", "Real result")], {"target", "result"}, {"prototype"}),
    "picture": ([("before", "Before"), ("result", "After")], {"result"}, set()),
}
MOST_ICONS = 24
VIEW, FULL = 1100, 3200  # the longest side on the page and in full screen


def glb_head(file):
    """The description at the start of a GLB file, or None. A file that is not there was reported already."""
    try:
        raw = file.read_bytes()
        size, kind = struct.unpack("<II", raw[12:20])
        return json.loads(raw[20:20 + size]) if raw[:4] == b"glTF" and kind == 0x4E4F534A else None
    except (AttributeError, OSError):
        return {}
    except (struct.error, ValueError):
        return None


def load(path):
    """Read and check a results file. Raises Problems with every fault found."""
    path = Path(path)
    raw, check = read_json(path), Check(path.parent)
    bad = check.bad
    if not isinstance(raw, dict):
        raise Problems([f"{path.name}: the file must hold one object with title and items"])
    check.unknown(raw, {"title", "text", "items"}, "file")
    data = {"title": check.text(raw, "title", "file", True), "items": []}
    if intro := check.text(raw, "text", "file"):
        data["text"] = intro
    items = raw.get("items")
    if not isinstance(items, list) or not items:
        raise Problems(bad + ['file: "items" needs a list with at least one item'])
    seen = set()
    for number, item in enumerate(items, 1):
        at = f"item {number}"
        if not isinstance(item, dict):
            bad.append(f"{at}: is not an object")
            continue
        one = {k: check.text(item, k, at, True) for k in ("id", "kind", "name", "text", "state")}
        at = f'item "{one["id"] or number}"'
        if one["id"] and not re.fullmatch(r"[A-Za-z0-9._-]{1,40}", one["id"]):
            bad.append(f"{at}: the id may hold letters, digits, dot, dash and underscore, at most 40")
        if (one["id"] or "").lower() in seen:
            bad.append(f"{at}: the id is used twice")
        seen.add((one["id"] or f"item {number}").lower())
        if one["state"] and one["state"] not in STATES:
            bad.append(f'{at}: "state" is one of {", ".join(STATES)}')
        one["state"] = STATES.get(one["state"])
        if one["kind"] not in KINDS:
            if one["kind"]:
                bad.append(f'{at}: "kind" is one of {", ".join(KINDS)}')
            continue
        shown, needed, others = KINDS[one["kind"]]
        check.unknown(item, {"id", "kind", "name", "text", "state"} | {k for k, _ in shown} | others, at)
        one["pictures"] = []
        for key, label in shown:
            if item.get(key) is not None:
                one["pictures"].append({"file": check.file(item[key], at, key), "label": label})
            elif key in needed:
                bad.append(f'{at}: "{key}" is missing. A {one["kind"]} is shown with {", ".join(sorted(needed))}')
        if one["kind"] == "picture" and len(one["pictures"]) == 1:
            one["pictures"][0].update(label="Picture", alone=True)
        if "map" in others and item.get("map") is not None:
            one["map"] = {"file": check.file(item["map"], at, "map picture")}
        if "model" in others and item.get("model") is not None:
            one["model"] = check.file(item["model"], at, "model", {".glb"})
            head = glb_head(one["model"])
            if head is None:
                bad.append(f'{at}: {item["model"]} is not a GLB model')
                head = {}
            have = [a.get("name") for a in head.get("animations", [])]
            one["moves"] = [{"move": k, "label": v} for k, v in MOVES.items() if k in have]
            one["frames"] = head.get("asset", {}).get("extras", {}).get("frames", {})
        if "sheets" in others and item.get("sheets") is not None:
            sheets = item["sheets"] if isinstance(item["sheets"], dict) else {}
            if not sheets:
                bad.append(f'{at}: "sheets" is an object such as {{"idle": "idle.png"}}')
            check.unknown(sheets, set(MOVES), f"{at}, sheets")
            one["sheets"] = [{"file": check.file(sheets[k], at, "review sheet"), "name": v, "label": f"Review sheet, {v.lower()}"} for k, v in MOVES.items() if k in sheets]
        if "icons" in others:
            icons = item.get("icons")
            if not isinstance(icons, list) or not icons:
                bad.append(f'{at}: "icons" needs a list of files')
                icons = []
            if len(icons) > MOST_ICONS:
                bad.append(f"{at}: {len(icons)} icons. Show a small set of at most {MOST_ICONS}, never a whole family")
            one["icons"] = []
            for icon in icons:
                icon = {"src": icon} if isinstance(icon, str) else icon if isinstance(icon, dict) else {}
                check.unknown(icon, {"src", "name"}, f"{at}, icon")
                file = check.file(icon.get("src"), at, "icon")
                one["icons"].append({"file": file, "label": check.text(icon, "name", f"{at}, icon") or (file.stem.replace("_", " ") if file else "")})
        if "prototype" in others and (proto := check.text(item, "prototype", at)):
            one["prototype"] = proto if re.match(r"https?://", proto) else check.file(proto, at, "prototype", {".html"})
        data["items"].append(one)
    if bad:
        raise Problems(bad)
    return data


def figure_box(image):
    """The part of a picture with a figure on an even ground, with a small edge. The whole picture if the ground is not even."""
    from PIL import Image, ImageChops
    small = image.convert("RGB")
    corners = [small.getpixel(p) for p in ((2, 2), (small.width - 3, 2), (2, small.height - 3), (small.width - 3, small.height - 3))]
    ground = tuple(sum(c[i] for c in corners) // 4 for i in range(3))
    if max(abs(c[i] - ground[i]) for c in corners for i in range(3)) > 14:
        return None
    apart = ImageChops.difference(small, Image.new("RGB", small.size, ground)).convert("L").point(lambda v: 255 if v > 30 else 0)
    box = apart.getbbox()
    if not box:
        return None
    edge = round(max(box[2] - box[0], box[3] - box[1]) * 0.05)
    return max(0, box[0] - edge), max(0, box[1] - edge), min(small.width, box[2] + edge), min(small.height, box[3] + edge)


class Files:
    """Copies pictures beside the page: a quick one for the page, a sharp one for full screen. Saved anew, so no hidden notes of a picture tool travel along."""

    def __init__(self, out):
        self.out, self.list, self.item = out, [("index.html", out / "index.html")], ""
        for folder in ("pictures", "models", "prototypes"):
            if (out / folder).is_dir():
                shutil.rmtree(out / folder)

    def name(self, folder, role, suffix):
        name = f"{folder}/{self.item}-{role}{suffix}"  # the same name on every run, so an update sends only what changed
        (self.out / folder).mkdir(parents=True, exist_ok=True)
        self.list.append((name, self.out / name))
        return name

    def copy(self, source, folder, role):
        name = self.name(folder, role, source.suffix.lower())
        shutil.copyfile(source, self.out / name)
        return name

    def save(self, image, role, exact):
        name = self.name("pictures", role, ".webp")
        image.save(self.out / name, "WEBP", lossless=exact, quality=100 if exact else 88, method=4)
        return name

    def picture(self, slot, role, figure=False, exact=False, small=True):
        from PIL import Image
        source = slot.pop("file")
        if source.suffix.lower() == ".svg":
            size = re.search(r'viewBox="[\d.\-]+ [\d.\-]+ ([\d.]+) ([\d.]+)"', source.read_text(encoding="utf-8"))
            w, h = (round(float(x)) for x in size.groups()) if size else (800, 600)
            slot["src"] = slot["full"] = self.copy(source, "pictures", role)
            slot.update(w=w, h=h, fw=w, fh=h)
            return
        with Image.open(source) as opened:
            image = opened.convert("RGBA" if opened.mode in ("RGBA", "LA", "P", "PA") else "RGB")
        full = image.copy()
        full.thumbnail((FULL, FULL), Image.LANCZOS)
        view = image.crop(box) if figure and (box := figure_box(image)) else image.copy()
        view.thumbnail((VIEW, VIEW), Image.LANCZOS)
        if not small:
            view = full
        slot["full"] = self.save(full, role + "-large" * (view.size != full.size), exact)
        slot["src"] = slot["full"] if view.size == full.size else self.save(view, role, exact)
        slot.update(w=view.width, h=view.height, fw=full.width, fh=full.height)


def fingerprint(data):
    """Six characters that change with any text or picture, so a message names the panel it was sent from."""
    return hashlib.sha256(json.dumps(data, sort_keys=True, default=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()).encode()).hexdigest()[:6]


def build(path):
    data = load(path)
    data["code"] = fingerprint(data)
    out = Path(path).resolve().parent / "out"
    out.mkdir(exist_ok=True)
    files = Files(out)
    for item in data["items"]:
        files.item = item["id"]
        for slot in item["pictures"]:
            files.picture(slot, slot["label"].split()[0].lower(), figure=item["kind"] == "model")
        for slot in item.get("sheets", []):
            files.picture(slot, "sheet-" + slot["name"].lower(), small=False)
        for number, slot in enumerate(item.get("icons", []), 1):
            files.picture(slot, str(number), exact=True)
        if item.get("icons"):  # enlarged to about 160 pixels, by whole steps
            item["times"] = max(2, min(4, round(160 / max(max(i["w"], i["h"]) for i in item["icons"]))))
        if "map" in item:  # drawn at twice its size for sharp screens
            files.picture(item["map"], "map", exact=True, small=False)
            item["map"].update(w=item["map"]["w"] // 2, h=item["map"]["h"] // 2)
        for key, folder in (("model", "models"), ("prototype", "prototypes")):
            if isinstance(item.get(key), Path):
                item[key] = files.copy(item[key], folder, key)
        if item["kind"] in ("window", "picture") and len(item["pictures"]) == 2:
            a, b = (p["w"] / p["h"] for p in item["pictures"])
            item["compare"] = abs(a / b - 1) < 0.02  # a slider over two shapes would compare the wrong places
    parts = {
        "TITLE": html.escape(data["title"]),
        "TEXT": f'<p>{html.escape(data["text"])}</p>' if data.get("text") else "",
        "BASE": (SHARED / "base.css").read_text(encoding="utf-8"),
        "CSS": (KIT / "panel.css").read_text(encoding="utf-8"),
        "JS": (KIT / "panel.js").read_text(encoding="utf-8"),
        "DATA": script_json(data),
    }
    page = re.sub(r"@@([A-Z]+)@@", lambda m: parts[m[1]], (KIT / "page.html").read_text(encoding="utf-8"))
    (out / "index.html").write_text(page, encoding="utf-8", newline="\n")
    return {"data": data, "files": files.list}


def main():
    parser = argparse.ArgumentParser(description="Check a results file and make the panel.")
    parser.add_argument("results", help="the results file, .work/results-panels/<date>-<name>/results.json")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        result = build(args.results)
    except Problems as exc:
        print("The results file has faults, nothing was made:", file=sys.stderr)
        for line in exc.lines:
            print(f"- {line}", file=sys.stderr)
        return 1
    data, files = result["data"], result["files"]
    size = sum(f.stat().st_size for _, f in files) / 1e6
    print(f'OK: "{data["title"]}", {len(data["items"])} items, {len(files) - 1} files, {size:.1f} MB. Panel code {data["code"]}.')
    print("\nLook at out/index.html at 390 and 1200 pixels. Then call publish_files of the claude-artifacts server with these arguments.")
    print("For a panel that has a link already, add its slug and base_version, and send only index.html and the files of new or changed items.")
    print(f'title: {data["title"]}, icon: gallery, files:')
    for name, file in files:
        print(json.dumps({"as": name, "path": file.as_posix()}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

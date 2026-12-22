#!/usr/bin/env python3
"""Tests for scripts/results_panel.py. Run: scripts/py.sh scripts/test_results_panel.py
All pictures are invented and drawn here. Needs Pillow, and Node for the message of the page."""
import copy
import json
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import results_panel as m  # noqa: E402
from PIL import Image, ImageDraw, PngImagePlugin  # noqa: E402

EVIL = '</script><img src=x onerror=alert(1)><!-- "q"'


def item(kind, **fields):
    return {"id": kind, "kind": kind, "name": "Name", "text": "One line.", "state": "passed", **fields}


class Case(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        figure = Image.new("RGB", (600, 600), (190, 190, 190))
        ImageDraw.Draw(figure).rectangle((250, 100, 349, 499), fill=(90, 40, 20))
        figure.save(self.dir / "figure.png")
        Image.new("RGB", (400, 300), (10, 80, 90)).save(self.dir / "wide.png")
        Image.new("RGB", (800, 600), (90, 80, 10)).save(self.dir / "wide2.png")
        Image.new("RGBA", (64, 64), (200, 10, 10, 128)).save(self.dir / "icon.png")
        head = json.dumps({"asset": {"version": "2.0", "extras": {"frames": {"idle": [0, 1, 0, 1, 1]}}}, "animations": [{"name": "idle"}]}).encode()
        head += b" " * (-len(head) % 4)
        (self.dir / "unit.glb").write_bytes(struct.pack("<III", 0x46546C67, 2, 20 + len(head)) + struct.pack("<II", len(head), 0x4E4F534A) + head)
        self.good = {"title": "T", "items": [
            item("model", reference="figure.png", finished="figure.png", map="wide.png", model="unit.glb", sheets={"idle": "wide.png", "death": "wide.png"}),
            item("portrait", original="figure.png", restored="figure.png", final="figure.png"),
            item("icons", icons=["icon.png", {"src": "icon.png", "name": "Red"}]),
            item("window", target="wide.png", result="wide2.png", prototype="https://example.org/"),
            item("picture", result="wide.png")]}

    def write(self, data):
        file = self.dir / "results.json"
        file.write_text(json.dumps(data), encoding="utf-8")
        return file

    def test_each_kind_reaches_the_page(self):
        made = m.build(self.write(self.good))
        model, portrait, icons, window, picture = made["data"]["items"]
        self.assertEqual([p["label"] for p in portrait["pictures"]], ["Original", "Restored", "Final"])
        self.assertEqual([s["name"] for s in model["sheets"]], ["Idle", "Death"])
        self.assertEqual([x["move"] for x in model["moves"]], ["idle"])  # only what the model holds gets a button
        self.assertEqual((model["map"]["w"], model["map"]["fw"]), (200, 400))
        self.assertEqual((icons["times"], icons["icons"][1]["label"]), (2, "Red"))
        self.assertTrue(window["compare"])
        self.assertTrue(picture["pictures"][0]["alone"])
        self.assertNotIn("compare", picture)
        for name, file in made["files"]:
            self.assertTrue(file.is_file(), name)
        self.assertEqual(len({n for n, _ in made["files"]}), len(made["files"]))
        self.assertIn("not seen in the game", model["state"])

    def test_a_figure_is_cut_from_its_even_ground_and_stays_whole_in_full_screen(self):
        shown = m.build(self.write(self.good))["data"]["items"][0]["pictures"][0]
        self.assertEqual((shown["w"], shown["h"], shown["fw"]), (140, 440, 600))

    def test_different_shapes_get_no_slider(self):
        self.good["items"][3]["result"] = "figure.png"
        self.assertFalse(m.build(self.write(self.good))["data"]["items"][3]["compare"])

    def test_hidden_notes_of_a_picture_tool_are_left_behind(self):
        notes = PngImagePlugin.PngInfo()
        notes.add_text("prompt", "a private prompt")
        Image.new("RGB", (90, 90)).save(self.dir / "wide.png", pnginfo=notes)
        for name, file in m.build(self.write(self.good))["files"]:
            self.assertNotIn(b"private prompt", file.read_bytes(), name)

    def test_names_stay_the_same_and_old_files_go(self):
        before = [n for n, _ in m.build(self.write(self.good))["files"]]
        del self.good["items"][2]
        after = [n for n, _ in m.build(self.write(self.good))["files"]]
        self.assertEqual(after, [n for n in before if "icons" not in n])
        self.assertFalse(list((self.dir / "out/pictures").glob("icons*")))

    def test_each_fault_is_named(self):
        cases = [
            (0, {"state": "done"}, '"state" is one of passed, in the mod'),
            (0, {"kind": "tank"}, '"kind" is one of model'),
            (0, {"reference": None}, '"reference" is missing'),
            (0, {"finished": "no.png"}, "finished not found: no.png"),
            (0, {"model": "wide.png"}, "is not one of .glb"),
            (0, {"sheets": {"dance": "wide.png"}}, 'unknown field "dance"'),
            (1, {"restored": None}, '"restored" is missing'),
            (1, {"id": "MODEL"}, "the id is used twice"),
            (2, {"icons": ["icon.png"] * 25}, "never a whole family"),
            (3, {"prototype": "no.html"}, "prototype not found"),
            (4, {"text": " "}, '"text" is empty'),
        ]
        for index, change, words in cases:
            data = copy.deepcopy(self.good)
            data["items"][index].update(change)
            with self.subTest(words), self.assertRaises(m.Problems) as caught:
                m.load(self.write(data))
            self.assertIn(words, "\n".join(caught.exception.lines))

    def test_no_text_can_leave_the_script(self):
        self.good["title"] = self.good["items"][0]["name"] = EVIL
        m.build(self.write(self.good))
        page = (self.dir / "out/index.html").read_text(encoding="utf-8")
        self.assertNotIn("<img src=x", page)
        self.assertEqual(page.count("</script>"), 2)
        self.assertNotIn("innerHTML", page)

    def test_the_example_is_valid(self):
        self.assertEqual({i["kind"] for i in m.load(m.KIT / "example/results.json")["items"]}, set(m.KINDS) - {"model"})

    def test_the_message_names_item_and_panel(self):
        code = f'const p=require({json.dumps(str(m.KIT / "panel.js"))});console.log(p.wrongText({{title:"Units",code:"ab12cd"}},{{id:"levy",name:"The\\nlevy"}}))'
        said = subprocess.run(["node", "-e", code], capture_output=True, text=True, encoding="utf-8", check=True).stdout
        self.assertEqual(said, 'Something is wrong with "The levy" [levy] in the results panel "Units" (panel ab12cd): \n')


if __name__ == "__main__":
    unittest.main()

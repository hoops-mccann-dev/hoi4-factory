#!/usr/bin/env python3
"""Tests for scripts/review_panel.py and its panel code. Run: scripts/py.sh scripts/test_review_panel.py
The answer text is tested in the real panel.js, so Node must be installed."""
import copy
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import review_panel as m  # noqa: E402

GOOD = {"title": "T", "sections": [{"title": "S", "options": ["Delete", "Keep"], "recommended": "Delete", "unit": "GB", "lost": "Nothing.",
        "total": {"option": "Delete", "label": "Freed"},
        "items": [{"id": "a", "name": "Alpha", "text": "One.", "size": 2.25},
                  {"id": "b", "name": "Beta", "text": "Two.", "size": 1, "recommended": "Keep"},
                  {"id": "c", "name": "Gamma", "text": "Three."}]}]}
EVIL = '</script><img src=x onerror=alert(1)><!-- & "q" \u2028'


class Case(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)

    def write(self, data):
        file = self.dir / "items.json"
        file.write_text(data if isinstance(data, str) else json.dumps(data), encoding="utf-8")
        return file

    def faults(self, change):
        data = copy.deepcopy(GOOD)
        change(data["sections"][0], data)
        with self.assertRaises(m.Problems) as caught:
            m.load(self.write(data))
        return "\n".join(caught.exception.lines)


class ItemCheck(Case):
    def test_defaults_of_the_section_reach_the_items(self):
        data = m.load(self.write(GOOD))
        first, second = data["sections"][0]["items"][:2]
        self.assertEqual((first["recommended"], first["unit"], second["recommended"]), ("Delete", "GB", "Keep"))
        self.assertEqual(data["id"], self.dir.resolve().name)

    def test_the_example_is_valid(self):
        self.assertEqual(len(m.load(m.KIT / "example/items.json")["sections"]), 3)

    def test_each_fault_is_named(self):
        def item(**new):
            return lambda s, d: s["items"][0].update(new)
        cases = [
            (lambda s, d: s.pop("recommended"), 'item "a" in section "S": "recommended" is missing'),
            (item(recommended="Burn"), 'recommended "Burn" is not one of its options (Delete, Keep)'),
            (item(text="  "), '"text" is empty'),
            (item(id="b"), "the id is used twice"),
            (item(id="a b"), "the id may hold letters"),
            (item(pictures=["no.png"]), "picture not found: no.png"),
            (item(pictures=["items.json"]), "is not one of"),
            (item(sounds=["no.wav"]), "sound not found: no.wav"),
            (item(sounds=["items.json"]), "is not one of .mp3, .wav"),
            (item(size="2 GB"), '"size" must be a number'),
            (item(options=["Only"]), "at least two answers"),
            (item(options=["X", "X"], recommended="X"), "is there twice"),
            (lambda s, d: s.pop("lost"), '"lost" is missing'),
            (item(single=""), '"single" is true, or a sentence'),
            (item(parts={"option": "Burn", "list": ["x", "y"]}, size=None), 'the parts belong to "Burn"'),
            (item(parts={"option": "Delete", "list": ["x"]}), "at least two parts"),
            (item(parts={"option": "Delete", "list": [{"name": "x", "size": 1}, {"name": "y", "size": 5}]}), "add up to 6.0"),
            (item(parts={"option": "Delete", "list": ["x", "x"]}, size=None), "two parts have the same name"),
            (item(command=" "), '"command" is empty'),
            (item(note="x"), 'unknown field "note"'),
            (item(unit="MB"), "a total needs one unit"),
            (lambda s, d: s["total"].update(option="Burn"), 'the total counts "Burn"'),
            (lambda s, d: s.update(items=[]), "at least one item"),
            (lambda s, d: d.pop("title"), 'file: "title" is missing'),
        ]
        for change, want in cases:
            with self.subTest(want):
                self.assertIn(want, self.faults(change))

    def test_all_faults_come_at_once(self):
        text = self.faults(lambda s, d: (s["items"][0].update(text=""), s["items"][1].update(recommended="No")))
        self.assertEqual(len(text.splitlines()), 2)

    def test_broken_json_is_refused(self):
        with self.assertRaises(m.Problems):
            m.load(self.write("{"))


class Output(Case):
    def test_no_text_can_leave_the_script(self):
        data = copy.deepcopy(GOOD)
        data["title"] = data["text"] = data["sections"][0]["items"][0]["name"] = EVIL
        built = m.build(self.write(data), "a" * 40)
        for name in ("index.html", "inline.html"):
            text = (self.dir / "out" / name).read_text(encoding="utf-8")
            self.assertNotIn("<img", text)
            self.assertNotIn("<!-- &", text)
            raw = text.split("window.REVIEW_PANEL=", 1)[1].split("</script>", 1)[0]
            self.assertEqual(json.loads(raw)["sections"][0]["items"][0]["name"], EVIL.strip())
        self.assertIsNotNone(built["inline"])

    def test_inline_sends_the_items_and_not_the_code(self):
        text = m.inline(m.load(self.write(GOOD)), "a" * 40)
        self.assertIn("@" + "a" * 40 + "/scripts/review-panel/panel.js", text)
        self.assertLess(len(text), 1500)
        self.assertIn("function answerText", m.inline(m.load(self.write(GOOD)), None))

    def test_pictures_go_beside_the_page_and_never_inline(self):
        data = copy.deepcopy(GOOD)
        (self.dir / "x.png").write_bytes(b"png")
        data["sections"][0]["items"][0]["pictures"] = ["x.png", {"src": "x.png", "label": "Again"}]
        built = m.build(self.write(data), None)
        self.assertEqual([n for n, _ in built["files"]], ["index.html", "pictures/1.png"])
        self.assertIsNone(built["inline"])
        self.assertNotIn(self.dir.name + "/x.png", built["files"][0][1].read_text(encoding="utf-8"))

    def test_sounds_go_beside_the_page_and_never_inline(self):
        data = copy.deepcopy(GOOD)
        data["accept"] = "All good"
        (self.dir / "x.wav").write_bytes(b"wav")
        data["sections"][0]["items"][0]["sounds"] = [{"src": "x.wav", "label": "Short"}]
        built = m.build(self.write(data), None)
        self.assertEqual([n for n, _ in built["files"]], ["index.html", "sounds/1.wav"])
        self.assertIsNone(built["inline"])
        self.assertEqual((built["data"]["accept"], built["data"]["sections"][0]["items"][0]["sounds"]), ("All good", [{"src": "sounds/1.wav", "label": "Short"}]))

    def test_the_code_changes_with_the_list_and_its_pictures(self):
        data = copy.deepcopy(GOOD)
        (self.dir / "x.png").write_bytes(b"one")
        data["sections"][0]["items"][0]["pictures"] = ["x.png"]
        codes = [m.build(self.write(data), None)["data"]["code"] for _ in range(2)]
        (self.dir / "x.png").write_bytes(b"two")
        codes.append(m.build(self.write(data), None)["data"]["code"])
        data["sections"][0]["items"][1]["text"] = "Other."
        codes.append(m.build(self.write(data), None)["data"]["code"])
        self.assertEqual(codes[0], codes[1])
        self.assertEqual(len(set(codes)), 3)

    def test_the_panel_code_never_writes_markup(self):
        code = (m.KIT / "panel.js").read_text(encoding="utf-8")
        for word in ("innerHTML", "insertAdjacentHTML", "outerHTML", "document.write", "eval("):
            self.assertNotIn(word, code)


class AnswerText(Case):
    def run_js(self, script, source=GOOD):
        data = {**m.load(self.write(source)), "code": "abc123"}
        code = f"const p=require({json.dumps(str(m.KIT / 'panel.js'))});const d={json.dumps(data)};{script}"
        done = subprocess.run(["node", "-e", code], capture_output=True, text=True, encoding="utf-8", timeout=30, check=True)
        return done.stdout

    def test_answers_notes_and_open_items(self):
        got = self.run_js("process.stdout.write(p.answerText(d,{answers:{a:'Delete',b:'Keep'},notes:{b:'only\\n this year'},general:' Thanks '}))")
        self.assertEqual(got, 'My answers from the review panel "T" (panel abc123, 2 of 3 answered):\n\nS\n- Delete: Alpha [a]\n- Keep: Beta [b]\n\n'
                              "Notes\n- Beta [b]: only this year\n\nLeft open (1): Gamma [c]\n\nGeneral note: Thanks")

    def test_items_with_their_own_options_get_a_line_each(self):
        got = self.run_js("d.sections[0].items[0].options=[{name:'5'},{name:'9'}];process.stdout.write(p.answerText(d,{answers:{a:'9',b:'Keep',c:'Keep'},notes:{},general:''}))")
        self.assertIn("\n\nS\n- Alpha [a]: 9\n- Beta [b]: Keep\n- Gamma [c]: Keep", got)

    def test_accept_fills_open_items_and_keeps_his_answers(self):
        got = json.loads(self.run_js("const s={answers:{a:'Keep'},notes:{},general:''};const r=p.accept(d.sections[0].items,s);console.log(JSON.stringify([r,s.answers]))"))
        self.assertEqual(got, [{"filled": 2, "kept": 1, "single": 0}, {"a": "Keep", "b": "Keep", "c": "Delete"}])

    def test_accept_leaves_a_loss_for_good_open(self):
        got = json.loads(self.run_js("d.sections[0].items[0].single=true;const s={answers:{},notes:{},general:''};const r=p.accept(d.sections[0].items,s);console.log(JSON.stringify([r,s.answers]))"))
        self.assertEqual(got, [{"filled": 2, "kept": 0, "single": 1}, {"b": "Keep", "c": "Delete"}])

    def test_a_group_names_what_was_picked_and_counts_only_that(self):
        data = copy.deepcopy(GOOD)
        data["sections"][0]["items"][0].update(size=None, parts={"option": "Delete", "list": [{"name": "Map", "size": 3}, {"name": "Song", "size": 1.5}]})
        got = json.loads(self.run_js("const s={answers:{a:'Delete',b:'Keep'},notes:{},off:{a:['Song']},general:''};console.log(JSON.stringify([d.sections[0].items[0].size,p.totals(d,s)[0].value,p.answerText(d,s),p.clean(d,{off:{a:['Song','Gone']}}).off]))", data))
        self.assertEqual((got[0], got[1], got[3]), (4.5, 3, {"a": ["Song"]}))
        self.assertIn("- Delete: Alpha [a] (Map; not chosen: Song)\n- Keep: Beta [b]", got[2])

    def test_total_counts_only_the_named_option(self):
        got = json.loads(self.run_js("console.log(JSON.stringify(p.totals(d,{answers:{a:'Delete',b:'Keep'}})))"))
        self.assertEqual(got, [{"label": "Freed", "unit": "GB", "value": 2.25}])

    def test_old_marks_that_no_longer_fit_are_dropped(self):
        got = json.loads(self.run_js("console.log(JSON.stringify(p.clean(d,{answers:{a:'Burn',b:'Keep',z:'Keep'},notes:{z:'x'},general:3})))"))
        self.assertEqual(got, {"answers": {"b": "Keep"}, "notes": {}, "off": {}, "general": ""})


if __name__ == "__main__":
    unittest.main()

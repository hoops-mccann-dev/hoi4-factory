"""Tests for handoff_check.py. Run: scripts/py.sh -m unittest scripts/test_handoff_check.py. Fixtures live in a temporary folder."""
import contextlib
import io
import os
import sys
import tempfile
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import handoff_check  # noqa: E402

GOOD = """# Coordinator state

Pointers: `OPEN-LIST.md`.

## Lanes

| Lane | Id | Model | Owes |
|---|---|---|---|
| setup-3 | `local_x` | Opus | scenarios |
| Mac | "coordinator 9" | | list |

## Dated lines (newest last)

- 10 Dec 17:35 (clock): one.
- 10 Dec 17:40 (clock): two.
"""


class HandoffCheck(unittest.TestCase):
    def run_on(self, text, mtime=None, extra=("OPEN-LIST.md",)):
        d = tempfile.mkdtemp()
        for name in extra:
            open(os.path.join(d, name), "w").close()
        p = os.path.join(d, "STATE.md")
        with open(p, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        if mtime is None:
            mtime = time.mktime((2026, 12, 10, 18, 0, 0, 0, 0, -1))
        os.utime(p, (mtime, mtime))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = handoff_check.check(p)
        return code, out.getvalue()

    def note(self, d, name, days_before):
        path = os.path.join(d, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w").close()
        old = time.mktime((2026, 12, 10, 18, 0, 0, 0, 0, -1)) - days_before * 86400
        os.utime(path, (old, old))

    def test_an_old_note_named_nowhere_is_stale(self):
        # 17 Dec 2026: the folder had grown to 50 entries of replaced briefs and reports.
        d = tempfile.mkdtemp()
        self.note(d, "BRIEF-old.md", 3)
        self.note(d, "BRIEF-new.md", 1)
        self.note(d, "wsl-root-log.md", 30)
        p = os.path.join(d, "STATE.md")
        with open(p, "w", encoding="utf-8", newline="\n") as f:
            f.write(GOOD.replace("`OPEN-LIST.md`", "the open list"))
        when = time.mktime((2026, 12, 10, 18, 0, 0, 0, 0, -1))
        os.utime(p, (when, when))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = handoff_check.check(p)
        self.assertEqual(code, 1)
        self.assertIn("stale: BRIEF-old.md", out.getvalue())
        self.assertNotIn("BRIEF-new.md", out.getvalue())
        self.assertNotIn("wsl-root-log", out.getvalue())
        with open(p, "a", encoding="utf-8", newline="\n") as f:
            f.write("\nReader of BRIEF-old.md: the 3D lane.\n")
        os.utime(p, (when, when))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(handoff_check.check(p), 0)

    def test_a_pointer_to_an_archived_file_resolves(self):
        d = tempfile.mkdtemp()
        self.note(d, os.path.join("archive", "PLAN-OLD.md"), 1)
        p = os.path.join(d, "STATE.md")
        with open(p, "w", encoding="utf-8", newline="\n") as f:
            f.write(GOOD.replace("`OPEN-LIST.md`", "`PLAN-OLD.md`"))
        when = time.mktime((2026, 12, 10, 18, 0, 0, 0, 0, -1))
        os.utime(p, (when, when))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(handoff_check.check(p), 0)

    def test_a_lane_resume_with_an_old_head_is_warned(self):
        # 17 Dec 2026: three lanes had a RESUME head a week old.
        d = tempfile.mkdtemp()
        for name, head in (("old", "# Lane\n\nFinish list of 2 Dec.\n"), ("new", "# Lane\n\nNext step, 9 Dec.\n")):
            os.makedirs(os.path.join(d, name))
            with open(os.path.join(d, name, "RESUME.md"), "w", encoding="utf-8") as f:
                f.write(head)
        lanes = "| a | `local_a` | `old/RESUME.md` | x |\n| b | `local_b` | `new/RESUME.md` | x |\n"
        p = os.path.join(d, "STATE.md")
        with open(p, "w", encoding="utf-8", newline="\n") as f:
            f.write(GOOD.replace("`OPEN-LIST.md`", "the open list").replace("| Mac |", lanes + "| Mac |"))
        when = time.mktime((2026, 12, 10, 18, 0, 0, 0, 0, -1))
        os.utime(p, (when, when))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = handoff_check.check(p)
        self.assertEqual(code, 0, out.getvalue())
        self.assertIn("warning: old/RESUME.md", out.getvalue())
        self.assertNotIn("new/RESUME.md", out.getvalue())

    def test_good_file_is_ready(self):
        code, out = self.run_on(GOOD)
        self.assertEqual(code, 0, out)
        self.assertTrue(out.startswith("READY"))

    def test_too_long(self):
        code, out = self.run_on(GOOD + "x\n" * 130)
        self.assertEqual(code, 1)
        self.assertIn("length:", out)

    def test_too_many_dated_lines(self):
        extra = "".join(f"- 10 Dec 17:4{i} (clock): more.\n" for i in range(1, 6))
        code, out = self.run_on(GOOD + extra)
        self.assertIn("dated lines: 7", out)

    def test_hour_after_mtime(self):
        code, out = self.run_on(GOOD.replace("17:40", "19:40"))
        self.assertIn("later than the file's mtime", out)

    def test_out_of_order(self):
        code, out = self.run_on(GOOD.replace("17:40", "17:30"))
        self.assertIn("out of order", out)

    def test_lane_without_id(self):
        code, out = self.run_on(GOOD.replace("| setup-3 | `local_x` |", "| setup-3 |  |"))
        self.assertIn("lane row without an id: setup-3", out)

    def test_dead_pointer(self):
        code, out = self.run_on(GOOD.replace("`OPEN-LIST.md`", "`MISSING.md`"))
        self.assertIn("pointer does not resolve: MISSING.md", out)

    def test_unreadable_file(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(handoff_check.check(os.path.join(tempfile.mkdtemp(), "none.md")), 2)


if __name__ == "__main__":
    unittest.main()

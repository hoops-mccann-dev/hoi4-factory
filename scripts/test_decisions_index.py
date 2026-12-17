#!/usr/bin/env python3
"""Regression tests for scripts/decisions_index.py. Run: scripts/py.sh scripts/test_decisions_index.py"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import decisions_index as m  # noqa: E402


def fake(rows):
    lines = ["## In force", "", "| ID | Since | In short | Full entry |", "|---|---|---|---|"] + rows
    return {"x": {"lines": lines, "secs": m.split_sections("\n".join(lines))}}


class TableShape(unittest.TestCase):
    def test_good_rows_pass(self):
        data = fake(["| D-1 | 2026-11-01 | A rule. | [below](#decisions) |", "| **Group** | | | |"])
        self.assertEqual(m.table_problems(data), [])

    def test_short_row_is_reported(self):
        data = fake(["| D-198 | 2026-11-29 | A rule with no link cell. |"])
        problems = m.table_problems(data)
        self.assertEqual(len(problems), 1)
        self.assertIn("3 cells, header has 4", problems[0])

    def test_extra_pipe_is_reported(self):
        data = fake(["| D-2 | 2026-11-01 | A rule with a | pipe | [below](#decisions) |"])
        self.assertEqual(len(m.table_problems(data)), 1)

    def test_real_tables_are_well_formed(self):
        self.assertEqual(m.table_problems(m.load()), [])


class EveryDecisionHasARule(unittest.TestCase):
    def test_entry_without_a_rule_is_reported(self):
        anchors = {"D-1": ("x", "d-1"), "D-2": ("x", "d-2"), "D-3": ("x", "d-3")}
        self.assertEqual(m.unruled([{"ids": ["D-1"]}], anchors, {"D-3": []}), ["D-2"])

    def test_real_entries_all_have_one(self):
        records, _replaced, anchor_of, state, _amended = m.build(m.load())
        self.assertEqual(m.unruled(records, anchor_of, state), [])


if __name__ == "__main__":
    unittest.main()

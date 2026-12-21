"""The whole chain once, on invented data: records emitted by the client library, sent over HTTP to the Worker (run
locally on the node:sqlite stand-in for D1), pulled with the read secret, grouped, an issue drafted (never filed), a
fix marked, and the rate checked on the fixed version. Needs Node 22 or newer.

The Worker stamps the real receipt day. To give the store a history of several days, the test moves each round's
rows to an invented day in the database file between rounds. That is the only step that does not go through HTTP.
"""
import json
import shutil
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(ROOT / "lib"))
sys.path.insert(0, str(ROOT / "loop"))
import loop  # noqa: E402
import usage_record as ur  # noqa: E402

TOOL, CODE = "hoi4_focus_rewrite", "FOCUS_GAMEPLAY_REFERENCE_MISSING"
SECRET = "test-read-secret-not-real"
AGENT_TOOLS = "hoops-mccann-dev/hoi4-agent-tools"


def free_port():
	with socket.socket() as s:
		s.bind(("127.0.0.1", 0))
		return s.getsockname()[1]


@unittest.skipUnless(shutil.which("node"), "Node is not installed")
class EndToEnd(unittest.TestCase):
	def setUp(self):
		self.tmp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
		self.dir = Path(self.tmp.name)
		self.db = self.dir / "store.sqlite"
		self.port = free_port()
		self.url = f"http://127.0.0.1:{self.port}/v1/records"
		env = {"READ_SECRET": SECRET, "PATH": __import__("os").environ.get("PATH", ""),
			"SystemRoot": __import__("os").environ.get("SystemRoot", "")}
		self.server = subprocess.Popen(["node", str(ROOT / "worker" / "serve-local.mjs"), str(self.port), str(self.db)],
			env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
		for _ in range(100):
			try:
				socket.create_connection(("127.0.0.1", self.port), timeout=0.2).close()
				break
			except OSError:
				time.sleep(0.1)
		self.real_day = datetime.now(timezone.utc).strftime("%Y-%m-%d")

	def tearDown(self):
		self.server.kill()
		self.server.wait(timeout=10)
		for _ in range(20):  # Windows releases the database file a moment after the process ends
			self.tmp.cleanup()
			if not self.dir.exists():
				break
			time.sleep(0.2)

	def install(self, name, answer=True):
		home = self.dir / "homes" / name
		home.mkdir(parents=True)
		if answer is not None:
			ur.set_consent(answer, home)
		return home

	def round(self, homes, day, version, hit_homes=(), note_home=None, workspace=None):
		"""Each install finishes one task, emits and sends. Then the round's rows move to the invented day."""
		for home in homes:
			hit = home in hit_homes
			record = ur.make_record("agent_tools", version, home=home, task_category="focus_tree", request_shape="fix",
				outcome="failed" if hit else "worked", agent_client="claude_code", model_family="sonnet",
				known_tools=[TOOL, "hoi4_focus_render"], tools_used=[TOOL, "my_private_tool"],
				faults=[{"tool": TOOL, "code": CODE}] if hit else [], counts={"tool_calls": 5, "retries": 1 if hit else 0})
			ur.emit(record, home)
			result = ur.send(home, endpoint=self.url)
			self.assertEqual(result["status"], "ok" if ur.consent(home) else "off", result)
		if note_home is not None:
			for note in ("The user wanted rivers drawn from a reference picture.", "Velmora needs a river tool."):
				ur.emit(ur.make_record("kit", "2.4.0", home=note_home, task_category="map", missing_capability=True,
					note=note, workspace=workspace), note_home)
			ur.send(note_home, endpoint=self.url)
		with sqlite3.connect(self.db) as con:
			con.execute("UPDATE records SET received_day = ? WHERE received_day = ?", (day, self.real_day))

	def test_the_whole_chain(self):
		workspace = self.dir / "velmora_mod"
		workspace.mkdir()
		(workspace / "descriptor.mod").write_text('name="Kingdom of Velmora"\n', encoding="utf-8")
		hitters = [self.install(f"hit{i}") for i in range(8)]
		clean = [self.install(f"clean{i}") for i in range(12)]
		silent = self.install("not_asked", answer=None)
		refused = self.install("said_no", answer=False)
		writer = self.install("note_writer")

		# 1. Three days on version 4.23.0: 8 of 20 installs hit the fault.
		for day in ("2027-01-01", "2027-01-02", "2027-01-03"):
			self.round(hitters + clean + [silent, refused], day, "4.23.0", hit_homes=hitters, note_home=writer, workspace=workspace)

		# Nothing left the machines that did not say yes. sent.jsonl shows the user what left.
		for home in (silent, refused):
			self.assertFalse((home / "usage-data" / "sent.jsonl").exists())
		self.assertEqual(len(ur._read_lines(hitters[0] / "usage-data" / "sent.jsonl")), 3)

		# 2. The store refuses a read without the secret.
		with self.assertRaises(urllib.error.HTTPError) as caught:
			urllib.request.urlopen(urllib.request.Request(self.url + "?after=0"), timeout=5)
		self.assertEqual(caught.exception.code, 401)

		# 3. Pull and check what the store holds.
		rows = loop.pull(self.url, SECRET)
		self.assertEqual(len(rows), 3 * 20 + 3 * 2)
		dump = json.dumps([r.record for r in rows])
		self.assertNotIn("Velmora", dump)
		self.assertNotIn("my_private_tool", dump)
		self.assertIn("rivers drawn from a reference picture", dump)

		# 4. The loop drafts one issue for the fault, in the tool's repository, without any note text.
		drafts = self.dir / "drafts"
		gh = loop.DraftGitHub(None, drafts)
		summary = loop.run_loop(rows, gh, "2027-01-04")
		gh.save()
		created = [a for a in gh.actions if a["action"] == "create"]
		fault = [a for a in created if a["repo"] == AGENT_TOOLS]
		self.assertEqual(len(fault), 1)
		self.assertIn("8 of 20 installs", fault[0]["body"])
		self.assertNotIn("rivers", json.dumps(gh.actions))
		self.assertTrue((drafts / "actions.json").is_file())

		# 5. A release fixes it. The releasing agent marks the issue and the next run writes the baseline.
		issue = gh.find(AGENT_TOOLS, f"fault|{TOOL}|{CODE}")
		issue.state = "closed"
		gh.comment(issue, "Fixed in the release. loop-fixed-in: agent_tools@4.23.1", "2027-01-20")
		loop.run_loop(loop.pull(self.url, SECRET), gh, "2027-01-21")
		self.assertIn("loop-baseline: share=0.4000 users=20 hits=8", issue.comment_text())

		# 6. Three days on the fixed version: the same installs, one still hits.
		for day in ("2027-02-01", "2027-02-02", "2027-02-03"):
			self.round(hitters + clean, day, "4.23.1", hit_homes=hitters[:1])
		summary = loop.run_loop(loop.pull(self.url, SECRET), gh, "2027-02-04")
		self.assertEqual(summary["judged"], {"validated": 1})
		self.assertIn("loop-validated", issue.labels)
		self.assertIn("now 5.0% of 20 users", issue.comment_text())

		# 7. A reset deletes that install's records from the store.
		before = len(loop.pull(self.url, SECRET))
		ur.reset(clean[0], endpoint=self.url)
		self.assertEqual(len(loop.pull(self.url, SECRET)), before - 6)

		self.evidence = {"first_run": {k: v for k, v in summary.items()}, "issue_comments": issue.comment_text()}
		print(json.dumps({"drafted_issue_title": fault[0]["title"], "verdict_labels": issue.labels,
			"fix_check": issue.comments[-1]["body"]}, indent=2))

	def wish_round(self, homes, day, workspace):
		"""Each install's kit finishes a task the user missed a feature in, and names the tool the feature belongs to."""
		for home in homes:
			ur.emit(ur.make_record("kit", "2.5.0", home=home, task_category="portraits", enhancement_for="imagegen",
				note="The user wanted portraits in the style of a reference picture.", workspace=workspace), home)
			self.assertEqual(ur.send(home, endpoint=self.url)["sent"], 1)
		with sqlite3.connect(self.db) as con:
			con.execute("UPDATE records SET received_day = ? WHERE received_day = ?", (day, self.real_day))

	def test_enhancements_become_one_issue_in_the_named_tools_repository(self):
		workspace = self.dir / "velmora_mod"
		workspace.mkdir()
		(workspace / "descriptor.mod").write_text('name="Kingdom of Velmora"\n', encoding="utf-8")
		askers = [self.install(f"asker{i}") for i in range(3)]
		for day in ("2027-01-01", "2027-01-02", "2027-01-03"):
			self.wish_round(askers, day, workspace)
		rows = loop.pull(self.url, SECRET)
		self.assertEqual({json.dumps(r.record["enhancement"], sort_keys=True) for r in rows},
			{json.dumps({"client": "imagegen", "ask": "picture_portrait_reference_style"}, sort_keys=True)})
		gh = loop.DraftGitHub(None, self.dir / "drafts")
		loop.run_loop(rows, gh, "2027-01-04")
		created = [a for a in gh.actions if a["action"] == "create"]
		self.assertEqual([(a["repo"], a["labels"]) for a in created],
			[("hoops-mccann-dev/hoi4-imagegen-mcp", ["loop", "loop-unverified", "enhancement"])])
		self.assertIn("3 installs asked for this", created[0]["body"])
		self.assertNotIn("in the style of", json.dumps(gh.actions))

		# A fourth install asks the same on the next days. The issue gets the new count, and no second issue.
		late = self.install("asker_late")
		for day in ("2027-01-05", "2027-01-06", "2027-01-07"):
			self.wish_round([late], day, workspace)
		gh.actions.clear()
		loop.run_loop(loop.pull(self.url, SECRET), gh, "2027-01-11")
		self.assertNotIn("create", [a["action"] for a in gh.actions])
		self.assertIn("4 installs asked for this", gh.issues[0].comments[-1]["body"])
		print(json.dumps({"enhancement_issue": created[0]["title"], "labels": gh.issues[0].labels,
			"count_comment": gh.issues[0].comments[-1]["body"].splitlines()[0]}, indent=2))


if __name__ == "__main__":
	unittest.main()

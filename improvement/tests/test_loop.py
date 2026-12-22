"""Tests of the weekly loop on invented records: grouping, the trust rule, one issue per problem, and the fix check."""
import json
import sys
import tempfile
import unittest
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "loop"))
import loop  # noqa: E402

TOOL, CODE = "hoi4_focus_rewrite", "FOCUS_GAMEPLAY_REFERENCE_MISSING"
SECRET_NOTE = "The user wanted rivers drawn from a reference picture."


def rec(install, version="4.23.0", hit=False, client="agent_tools", category="focus_tree", outcome="worked",
		missing=False, tools=(TOOL,), checks=(), wish=None, note=SECRET_NOTE):
	record = {"schema": "usage-record/1", "record_id": str(uuid.uuid4()), "install_id": install, "client": client,
		"client_version": version, "os": "windows", "agent_client": "claude_code", "model_family": "sonnet",
		"task_category": category, "request_shape": "fix", "autonomy": "interactive", "outcome": outcome,
		"tools_used": list(tools)}
	if hit:
		record["faults"] = [{"tool": TOOL, "code": CODE}]
	if missing:
		record["missing_capability"] = True
		if note:
			record["note"] = note
	if wish:
		record["missing_capability"] = True
		record["enhancement"] = {"client": wish[0], "ask": wish[1]}
	if checks:
		record["failed_checks"] = list(checks)
	return record


def history(installs, days=("2027-01-01", "2027-01-02", "2027-01-03"), **kw):
	"""Each install sends one record on each day."""
	return [loop.Row(day, rec(i, **kw)) for i in installs for day in days]


def ids(n, prefix):
	return [str(uuid.uuid5(uuid.NAMESPACE_DNS, f"{prefix}{k}")) for k in range(n)]


class LoopTests(unittest.TestCase):
	def setUp(self):
		self.tmp = tempfile.TemporaryDirectory()
		self.drafts = Path(self.tmp.name)

	def tearDown(self):
		self.tmp.cleanup()

	def gh(self):
		return loop.DraftGitHub(None, self.drafts)

	def test_three_trusted_installs_make_one_issue_without_user_text(self):
		rows = history(ids(3, "a"), hit=True, missing=True) + history(ids(5, "b"))
		gh = self.gh()
		summary = loop.run_loop(rows, gh, "2027-01-04")
		created = [a for a in gh.actions if a["action"] == "create"]
		# The missed feature came from Agent Tools records, so it is an enhancement of Agent Tools, beside the fault.
		self.assertEqual(sorted(a["repo"] for a in created), ["hoops-mccann-dev/hoi4-agent-tools", "hoops-mccann-dev/hoi4-agent-tools"])
		fault = next(a for a in created if "fault|" in a["body"])
		self.assertIn("bug", fault["labels"])
		self.assertNotIn("enhancement", fault["labels"])
		self.assertIn(f"loop-signature: fault|{TOOL}|{CODE}", fault["body"])
		self.assertIn("3 of 8 installs", fault["body"])
		self.assertIn("loop-unverified", fault["labels"])
		everything = json.dumps(gh.actions) + json.dumps(summary)
		self.assertNotIn(SECRET_NOTE, everything)
		for install in ids(3, "a") + ids(5, "b"):
			self.assertNotIn(install, everything)

	def test_two_installs_are_not_enough(self):
		gh = self.gh()
		loop.run_loop(history(ids(2, "a"), hit=True) + history(ids(5, "b")), gh, "2027-01-04")
		self.assertEqual(gh.actions, [])

	def test_fresh_ids_do_not_count_until_seen_on_three_days(self):
		gh = self.gh()
		rows = history(ids(50, "flood"), days=("2027-01-01", "2027-01-02"), hit=True)
		summary = loop.run_loop(rows, gh, "2027-01-04")
		self.assertEqual((summary["trusted"], gh.actions), (0, []))

	def test_second_run_confirms_and_updates_without_a_duplicate(self):
		rows = history(ids(3, "a"), hit=True)
		gh = self.gh()
		loop.run_loop(rows, gh, "2027-01-04")
		gh.actions.clear()
		summary = loop.run_loop(rows, gh, "2027-01-11")
		kinds = [a["action"] for a in gh.actions]
		self.assertNotIn("create", kinds)
		self.assertEqual((summary["confirmed"], summary["updated"]), (1, 1))
		self.assertNotIn("loop-unverified", gh.issues[0].labels)
		self.assertEqual(gh.issues[0].labels, ["loop", "bug"])
		self.assertIn("Weekly count: 3 of 3 installs", gh.issues[0].comments[-1]["body"])

	def test_a_users_fault_report_with_the_signature_is_adopted_not_duplicated(self):
		rows = history(ids(3, "a"), hit=True)
		probe = self.gh()
		loop.run_loop(rows, probe, "2027-01-04")
		key = loop.SIGNATURE_MARK.search(probe.issues[0].body).group(1)
		gh = self.gh()
		gh.issues.append(loop.Issue(probe.issues[0].repo, 12, "open", [], f"A report.\n\nloop-signature: {key}", []))
		summary = loop.run_loop(rows, gh, "2027-01-04")
		self.assertNotIn("create", [a["action"] for a in gh.actions])
		self.assertEqual(summary["adopted"], 1)
		self.assertIn("loop", gh.issues[0].labels)
		self.assertNotIn("loop-unverified", gh.issues[0].labels)

	def test_failing_category_and_missing_feature(self):
		rows = history(ids(4, "bad"), category="map", outcome="abandoned", tools=(), missing=True) + history(ids(6, "ok"), category="map", tools=())
		gh = self.gh()
		loop.run_loop(rows, gh, "2027-01-04")
		titles = sorted(a["title"] for a in gh.actions if a["action"] == "create")
		self.assertEqual(titles, ["[loop] Enhancement for agent_tools: drawn picture reference river",
			"[loop] Tasks in map often fail or are abandoned"])
		feature = next(a for a in gh.actions if a.get("title", "").startswith("[loop] Enhancement"))
		self.assertEqual(feature["labels"], ["loop", "loop-unverified", "enhancement"])
		category = next(a for a in gh.actions if a.get("title", "").startswith("[loop] Tasks"))
		self.assertIn("bug", category["labels"])

	def test_enhancement_report_creates_one_issue_in_the_named_tools_repository(self):
		# The records come from the kit, but the user's wish names hoi4-imagegen, so the issue goes there.
		wish = ("imagegen", "portrait_reference_style")
		rows = history(ids(3, "e"), client="kit", tools=(), wish=wish) + history(ids(4, "q"), client="kit", tools=())
		gh = self.gh()
		summary = loop.run_loop(rows, gh, "2027-01-04")
		created = [a for a in gh.actions if a["action"] == "create"]
		self.assertEqual(len(created), 1)
		issue = created[0]
		self.assertEqual(issue["repo"], "hoops-mccann-dev/hoi4-imagegen-mcp")
		self.assertEqual(issue["labels"], ["loop", "loop-unverified", "enhancement"])
		self.assertNotIn("bug", issue["labels"])
		self.assertEqual(issue["title"], "[loop] Enhancement for imagegen: portrait reference style")
		self.assertIn("loop-signature: enhancement|imagegen|portrait_reference_style", issue["body"])
		self.assertIn("3 installs asked for this", issue["body"])
		self.assertIn("loop-count: installs=3 users=0", issue["body"])
		self.assertIn("never starts work on it by itself", issue["body"])
		self.assertEqual(summary["enhancements"], 1)
		everything = json.dumps(gh.actions)
		for install in ids(3, "e") + ids(4, "q"):
			self.assertNotIn(install, everything)

	def test_a_second_request_like_it_joins_the_issue_and_raises_the_count(self):
		wish = ("agent_tools", "drawn_picture_reference_river")
		first = history(ids(3, "e"), client="kit", tools=(), wish=wish)
		gh = self.gh()
		loop.run_loop(first, gh, "2027-01-04")
		self.assertEqual(len(gh.issues), 1)
		# Two more installs ask the same, one through a newer client and one through an older client's note.
		more = history(ids(1, "new"), client="kit", tools=(), wish=wish)
		more += history(ids(1, "old"), client="agent_tools", tools=(), missing=True,
			note="Rivers should be drawn from reference pictures, please.")
		gh.actions.clear()
		summary = loop.run_loop(first + more, gh, "2027-01-11")
		self.assertNotIn("create", [a["action"] for a in gh.actions])
		self.assertEqual(len(gh.issues), 1)
		issue = gh.issues[0]
		self.assertEqual(issue.repo, "hoops-mccann-dev/hoi4-agent-tools")
		self.assertIn("5 installs asked for this", issue.comments[-1]["body"])
		self.assertEqual((summary["confirmed"], summary["updated"]), (1, 1))
		self.assertEqual(issue.labels, ["loop", "enhancement"])
		# Nothing new the week after: no comment.
		gh.actions.clear()
		loop.run_loop(first + more, gh, "2027-01-18")
		self.assertEqual([a for a in gh.actions if a["action"] == "comment"], [])

	def test_a_users_written_request_is_adopted_counted_and_never_a_bug(self):
		draft, problems = loop.usage_record.enhancement_request("setup", "Let the user pick a dark theme for the app.")
		self.assertEqual(problems, [])
		gh = self.gh()
		user_issue = loop.Issue(draft["repo"], 40, "open", ["enhancement", "bug"], draft["body"], [])
		gh.issues.append(user_issue)
		key = draft["signature"]
		gh.comment(user_issue, loop.usage_record.also_asked_comment(key), "2027-01-02")
		gh.comment(user_issue, loop.usage_record.also_asked_comment("enhancement|setup|other_thing"), "2027-01-02")
		rows = history(ids(3, "s"), client="setup", tools=(), wish=("setup", key.split("|")[2]))
		gh.actions.clear()
		summary = loop.run_loop(rows, gh, "2027-01-04")
		self.assertNotIn("create", [a["action"] for a in gh.actions])
		self.assertEqual(summary["adopted"], 1)
		self.assertIn("loop", user_issue.labels)
		self.assertIn("enhancement", user_issue.labels)
		self.assertNotIn("bug", user_issue.labels)
		count = user_issue.comments[-1]["body"]
		self.assertIn("3 installs asked for this in the anonymous usage records, and 2 users asked on this issue", count)
		self.assertIn("In all 5 asked", count)

	def test_an_old_clients_note_alone_is_an_enhancement(self):
		# Older clients send only missing_capability and a note. Two wordings of one wish meet in one issue, and a
		# record without a usable note joins the issue of its task category.
		rows = history(ids(2, "o"), client="kit", category="map", tools=(), missing=True)
		rows += history(ids(1, "p"), client="kit", category="map", tools=(), missing=True,
			note="Rivers should be drawn from reference pictures, please.")
		rows += history(ids(3, "n"), client="kit", category="events", tools=(), missing=True, note=None)
		gh = self.gh()
		loop.run_loop(rows, gh, "2027-01-04")
		created = sorted((a["title"], a["repo"]) for a in gh.actions if a["action"] == "create")
		self.assertEqual(created, [
			("[loop] Enhancement for kit: drawn picture reference river", "hoops-mccann-dev/Agentic-HOI4-Modding"),
			("[loop] Enhancement: users miss a capability in events", "hoops-mccann-dev/Agentic-HOI4-Modding")])
		for action in gh.actions:
			self.assertIn("enhancement", action["labels"])
			self.assertNotIn(SECRET_NOTE, action["body"])
			self.assertNotIn("please", action["body"])

	def test_a_note_that_breaks_the_filter_never_names_an_issue(self):
		# The store refuses such a note, but the loop repeats the check before any word of a note reaches a title.
		rows = history(ids(3, "x"), client="kit", category="map", tools=(), missing=True,
			note="Rivers from C:/maps/secretproject picture")
		gh = self.gh()
		loop.run_loop(rows, gh, "2027-01-04")
		titles = [a["title"] for a in gh.actions if a["action"] == "create"]
		self.assertEqual(titles, ["[loop] Enhancement: users miss a capability in map"])
		self.assertNotIn("secretproject", json.dumps(gh.actions))

	def test_signatures_match_exactly(self):
		gh = self.gh()
		gh.issues.append(loop.Issue("r", 1, "open", [], "loop-signature: fault|t|CODE_LONGER", []))
		self.assertIsNone(gh.find("r", "fault|t|CODE"))
		self.assertIsNotNone(gh.find("r", "fault|t|CODE_LONGER"))

	def test_category_below_thirty_percent_is_not_a_problem(self):
		rows = history(ids(2, "bad"), category="map", outcome="failed", tools=()) + history(ids(8, "ok"), category="map", tools=())
		gh = self.gh()
		loop.run_loop(rows, gh, "2027-01-04")
		self.assertEqual(gh.actions, [])

	def fixed_issue(self, before_rows):
		gh = self.gh()
		loop.run_loop(before_rows, gh, "2027-01-04")
		issue = gh.find("hoops-mccann-dev/hoi4-agent-tools", f"fault|{TOOL}|{CODE}")
		issue.state = "closed"
		gh.comment(issue, "Released. loop-fixed-in: agent_tools@4.23.1", "2027-01-05")
		loop.run_loop(before_rows, gh, "2027-01-06")  # writes the baseline
		self.assertRegex(issue.text(), r"loop-baseline: share=0\.4000 users=20 hits=8")
		return gh, issue

	def before(self):
		return history(ids(8, "hit"), hit=True) + history(ids(12, "clean"))

	def after_days(self):
		return ("2027-02-01", "2027-02-02", "2027-02-03")

	def test_fix_is_validated_when_the_rate_falls(self):
		gh, issue = self.fixed_issue(self.before())
		after = history(ids(20, "hit") [:1] + ids(19, "new"), days=self.after_days(), version="4.23.1")
		after += history(ids(1, "still"), days=self.after_days(), version="4.23.1", hit=True)
		loop.run_loop(self.before() + after, gh, "2027-02-04")
		self.assertIn("loop-validated", issue.labels)
		self.assertIn("Verdict: validated", issue.text())

	def test_fix_is_regressed_when_the_rate_stays(self):
		gh, issue = self.fixed_issue(self.before())
		after = history(ids(8, "h2"), days=self.after_days(), version="4.23.1", hit=True) + history(ids(12, "c2"), days=self.after_days(), version="4.23.1")
		loop.run_loop(self.before() + after, gh, "2027-02-04")
		self.assertIn("loop-regressed", issue.labels)
		self.assertEqual(issue.state, "open")

	def test_fix_is_partial_when_the_rate_falls_a_little(self):
		gh, issue = self.fixed_issue(self.before())
		after = history(ids(5, "h3"), days=self.after_days(), version="4.23.1", hit=True) + history(ids(15, "c3"), days=self.after_days(), version="4.23.1")
		loop.run_loop(self.before() + after, gh, "2027-02-04")
		self.assertIn("loop-partial", issue.labels)

	def test_vanishing_use_is_not_a_validated_fix(self):
		gh, issue = self.fixed_issue(self.before())
		# Users stopped calling the tool: few use it, many installs are active without it.
		after = history(ids(13, "u"), days=self.after_days(), version="4.23.1")
		after += history(ids(40, "away"), days=self.after_days(), version="4.23.1", tools=("hoi4_event_write",))
		loop.run_loop(self.before() + after, gh, "2027-02-04")
		self.assertNotIn("loop-validated", issue.labels)

	def test_too_little_traffic_waits_then_says_low_traffic(self):
		gh, issue = self.fixed_issue(self.before())
		after = history(ids(3, "few"), days=self.after_days(), version="4.23.1")
		loop.run_loop(self.before() + after, gh, "2027-02-04")
		self.assertFalse([l for l in issue.labels if l.startswith("loop-") and l not in ("loop-unverified",)])
		loop.run_loop(self.before() + after, gh, "2027-04-10")
		self.assertIn("loop-low-traffic", issue.labels)

	def test_validated_fix_that_returns_is_reopened(self):
		gh, issue = self.fixed_issue(self.before())
		clean_after = history(ids(20, "n"), days=self.after_days(), version="4.23.1")
		loop.run_loop(self.before() + clean_after, gh, "2027-02-04")
		self.assertIn("loop-validated", issue.labels)
		later = history(ids(15, "back"), days=("2027-03-01", "2027-03-02", "2027-03-03"), version="4.24.0", hit=True)
		loop.run_loop(self.before() + clean_after + later, gh, "2027-03-04")
		self.assertIn("loop-regressed", issue.labels)
		self.assertNotIn("loop-validated", issue.labels)
		self.assertEqual(issue.state, "open")

	def test_version_order(self):
		self.assertLess(loop.version_key("4.23.1-beta.1"), loop.version_key("4.23.1"))
		self.assertLess(loop.version_key("4.9.0"), loop.version_key("4.23.0"))

	def test_pull_pages_until_the_end(self):
		pages = {0: {"records": [{"seq": 1, "received_day": "d", "record": {"a": 1}}], "next": 1},
			1: {"records": [{"seq": 2, "received_day": "d", "record": {"a": 2}}], "next": 2},
			2: {"records": [], "next": 2}}
		seen = []

		def fetch(url, token):
			seen.append(token)
			return pages[int(url.split("after=")[1].split("&")[0])]
		self.assertEqual(len(loop.pull("http://s/v1/records", "t", fetch)), 2)
		self.assertEqual(set(seen), {"t"})

	def test_gh_commands_have_the_expected_shape(self):
		calls = []

		def run(args):
			calls.append(args)
			if args[:3] == ["gh", "issue", "list"]:
				return "[]"
			if args[:3] == ["gh", "issue", "create"]:
				return "https://github.com/hoops-mccann-dev/hoi4-agent-tools/issues/77\n"
			return ""
		gh = loop.GhGitHub(run)
		loop.run_loop(history(ids(3, "a"), hit=True), gh, "2027-01-04")
		create = next(c for c in calls if c[:3] == ["gh", "issue", "create"])
		self.assertIn("hoops-mccann-dev/hoi4-agent-tools", create)
		self.assertEqual(gh.issues[0].number, 77)

	def test_recent_counts_show_a_fresh_fault_in_fixed_words_only(self):
		def setup(install, day, outcome, version="1.0.0"):
			record = rec(install, client="setup", category="install_setup", outcome=outcome, version=version, tools=())
			record["request_shape"] = "detailed_spec"
			return loop.Row(day, record)
		rows = [setup(i, "2027-01-04", "worked") for i in ids(4, "ok")]
		rows += [setup(i, "2027-01-03", "failed") for i in ids(3, "bad")]
		rows += [setup(i, "2027-01-04", "failed", "0.9.8") for i in ids(2, "few")]
		rows += [setup(i, "2027-01-02", "failed", "0.9.7") for i in ids(5, "old")]
		rows += [loop.Row("2027-01-04", rec(i, version="4.0.0-secret.name", hit=True, missing=True)) for i in ids(3, "odd")]
		found = loop.recent_counts(rows, "2027-01-04")
		line = lambda result, installs: {"client": "setup", "version": "1.0.0", "run": "install", "result": result, "installs": installs}
		self.assertEqual([l for l in found if l["client"] == "setup"], [line("any", 7), line("failed", 3), line("worked", 4)])
		self.assertIn({"client": "agent_tools", "version": "other", "run": "task", "result": "fault:other", "installs": 3}, found)
		text = json.dumps(found)
		for private in ("secret", CODE, TOOL, "rivers", rows[0].record["install_id"]):
			self.assertNotIn(private, text)


if __name__ == "__main__":
	unittest.main()

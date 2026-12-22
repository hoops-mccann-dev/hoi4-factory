"""Tests of the shared client library: the schema, the note filter (paths, tokens, workspace names) and consent."""
import copy
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "lib"))
os.environ["HOI4_USAGE_ENDPOINT"] = "http://store/v1/records"  # never the real store
import usage_record as ur  # noqa: E402

FIXTURES = json.loads((HERE / "fixtures" / "records.json").read_text(encoding="utf-8"))
SCHEMA = json.loads((HERE.parent / "schema" / "usage-record-1.json").read_text(encoding="utf-8"))


def from_fixture(case):
	record = copy.deepcopy(FIXTURES["valid"][0])
	record.update(copy.deepcopy(case.get("patch", {})))
	if "remove" in case:
		record.pop(case["remove"])
	return record


class AddressTests(unittest.TestCase):
	def test_the_default_address_is_the_projects_own_domain(self):
		def default(**extra):
			env = {key: value for key, value in os.environ.items() if key != "HOI4_USAGE_ENDPOINT"}
			return subprocess.run([sys.executable, "-B", "-c", "import usage_record; print(usage_record.ENDPOINT)"],
				cwd=HERE.parent / "lib", env={**env, **extra}, capture_output=True, text=True, check=True).stdout.strip()

		self.assertEqual(default(), "https://records.hoi4factory.app/v1/records")
		self.assertEqual(default(HOI4_USAGE_ENDPOINT=""), "", "an empty value switches sending off")

	def test_without_an_address_nothing_is_sent_and_the_records_stay(self):
		def no_network(*_):
			raise AssertionError("nothing may be posted")

		with tempfile.TemporaryDirectory() as folder:
			home = Path(folder)
			ur.set_consent(True, home)
			self.assertTrue(ur.emit(copy.deepcopy(FIXTURES["valid"][0]), home))
			self.assertEqual(ur.send(home, endpoint="", http=no_network), {"sent": 0, "refused": 0, "kept": 1, "status": "no address"})
			self.assertEqual(len(ur._read_lines(ur._outbox(home))), 1)
			ur.reset(home, endpoint="", http=no_network)


class SchemaTests(unittest.TestCase):
	def test_valid_fixtures_pass(self):
		for record in FIXTURES["valid"]:
			self.assertEqual(ur.validate(record), [], record["record_id"])

	def test_invalid_fixtures_fail(self):
		for case in FIXTURES["invalid"]:
			self.assertTrue(ur.validate(from_fixture(case)), case["why"])

	def test_library_lists_match_the_schema_file(self):
		props = SCHEMA["properties"]
		for key, values in ur.ENUMS.items():
			self.assertEqual(list(values), props[key]["enum"], key)
		self.assertEqual(sorted(ur.REQUIRED), sorted(SCHEMA["required"]))
		self.assertEqual(sorted(ur.REQUIRED + ur.OPTIONAL), sorted(props))
		self.assertEqual(list(ur.CORRECTIONS), list(props["corrections"]["properties"]))
		self.assertEqual(list(ur.COUNTS), list(props["counts"]["properties"]))
		self.assertEqual(ur.NAME.pattern, SCHEMA["$defs"]["name"]["pattern"])
		self.assertEqual(ur.UUID4.pattern, SCHEMA["$defs"]["uuid"]["pattern"])
		self.assertEqual(ur.SEMVER.pattern, props["client_version"]["pattern"])
		self.assertEqual(list(ur.CLIENTS), props["enhancement"]["properties"]["client"]["enum"])
		self.assertEqual(ur.ASK.pattern.replace("(?:", "("), props["enhancement"]["properties"]["ask"]["pattern"])
		self.assertEqual(ur.ASK_MAX, props["enhancement"]["properties"]["ask"]["maxLength"])
		self.assertEqual(sorted(ur.REPOSITORIES), sorted(ur.CLIENTS))

	def test_oversized_record_is_refused(self):
		record = copy.deepcopy(FIXTURES["valid"][0])
		record["tools_used"] = ["t" * 60 + str(i) for i in range(30)]
		record["failed_checks"] = ["c" * 60 + str(i) for i in range(10)]
		record["faults"] = [{"tool": "x" * 64, "code": "y" * 64} for _ in range(10)]
		self.assertIn(f"the record is over {ur.MAX_BYTES} bytes", ur.validate(record))


class NoteFilterTests(unittest.TestCase):
	def setUp(self):
		self.tmp = tempfile.TemporaryDirectory()
		root = Path(self.tmp.name) / "velmora_reborn"
		(root / "common" / "country_tags").mkdir(parents=True)
		(root / "events").mkdir()
		(root / "common" / "national_focus").mkdir(parents=True)
		(root / "descriptor.mod").write_text('version="1.0"\nname="Kingdom of Velmora"\n', encoding="utf-8")
		(root / "common" / "country_tags" / "01_velmora.txt").write_text("VLM = \"countries/Velmora.txt\"\n", encoding="utf-8")
		(root / "common" / "country_tags" / "00_countries.txt").write_text("GER = \"countries/Germany.txt\"\n", encoding="utf-8")
		(root / "events" / "velmora.txt").write_text("add_namespace = velmora_court\n", encoding="utf-8")
		(root / "common" / "national_focus" / "vlm.txt").write_text("focus_tree = {\n\tid = vlm_crown_tree\n}\n", encoding="utf-8")
		self.root = root

	def tearDown(self):
		self.tmp.cleanup()

	def test_generic_notes_pass(self):
		for note in FIXTURES["notes_ok"]:
			ok, problems = ur.filter_note(note, self.root)
			self.assertTrue(ok, (note, problems))

	def test_pattern_cases_refused(self):
		for case in FIXTURES["notes_refused_by_pattern"]:
			ok, problems = ur.filter_note(case["note"], self.root)
			self.assertFalse(ok, case["why"])

	def test_workspace_names_refused(self):
		for note in ("The user wanted Velmora to get a second focus branch.",
				"The user wanted the kingdom of velmora flag redone.",
				"The user asked why VLM cannot justify war.",
				"Events in velmora_court did not fire.",
				"The vlm_crown_tree layout overlapped.",
				"The velmora reborn mod needed more events.",
				"The user wanted KingdomofVelmora in the title."):
			ok, problems = ur.filter_note(note, self.root)
			self.assertFalse(ok, note)
			self.assertIn("a name from the workspace", problems, note)

	def test_base_game_tags_are_not_private(self):
		self.assertNotIn("GER", ur.workspace_words(self.root))
		ok, _ = ur.filter_note("The user wanted GER to get a naval focus branch.", self.root)
		self.assertTrue(ok)

	def test_extra_words_refused(self):
		ok, _ = ur.filter_note("Ask Morgan about the river tool.", None, extra_words=["Morgan"])
		self.assertFalse(ok)

	def test_refused_note_is_dropped_and_record_kept(self):
		record = ur.make_record("kit", "2.4.0", note="Velmora needs rivers from a picture.", workspace=self.root,
			missing_capability=True)
		self.assertNotIn("note", record)
		self.assertTrue(record["missing_capability"])
		self.assertEqual(ur.validate(record), [])

	def test_ask_key_groups_wordings_of_one_wish(self):
		self.assertEqual(ur.ask_key("The user wanted rivers drawn from a reference picture."), "drawn_picture_reference_river")
		self.assertEqual(ur.ask_key("Rivers should be drawn from reference pictures, please."), "drawn_picture_reference_river")
		self.assertIsNone(ur.ask_key("The user wanted it to be able to."))
		long = ur.ask_key("rivers lakes mountains forests deserts swamps plains hills")
		self.assertEqual(len(long.split("_")), 6)
		self.assertTrue(ur.ASK.match(long))
		self.assertEqual(ur.ask_key("Draw C:/maps/x 1234567 rivers"), "draw_map_river")  # letters only, always

	def test_enhancement_record_names_the_tool_and_its_ask(self):
		record = ur.make_record("kit", "2.5.0", task_category="map", enhancement_for="agent_tools",
			note="The user wanted rivers drawn from a reference picture.", workspace=self.root)
		self.assertEqual(record["enhancement"], {"client": "agent_tools", "ask": "drawn_picture_reference_river"})
		self.assertTrue(record["missing_capability"])
		self.assertEqual(ur.validate(record), [])
		with self.assertRaises(ValueError):
			ur.make_record("kit", "2.5.0", enhancement_for="my_own_server", ask="rivers")

	def test_enhancement_ask_with_a_workspace_name_is_dropped(self):
		for ask in ("Velmora rivers from a picture", "A velmora court tool for rivers", "Rivers for VLM"):
			record = ur.make_record("kit", "2.5.0", enhancement_for="kit", ask=ask, workspace=self.root)
			self.assertNotIn("enhancement", record, ask)
			self.assertTrue(record["missing_capability"], ask)
			self.assertEqual(ur.validate(record), [])

	def test_old_clients_payload_stays_valid(self):
		record = ur.make_record("kit", "2.4.0", note="The user wanted rivers drawn from a reference picture.",
			missing_capability=True)
		self.assertNotIn("enhancement", record)
		self.assertEqual(ur.validate(record), [])

	def test_user_written_request_is_an_enhancement_issue_draft(self):
		draft, problems = ur.enhancement_request("agent_tools", "Draw rivers from a reference picture.",
			detail="The map tool takes provinces/definition.csv but has no way to read a river picture.", workspace=self.root)
		self.assertEqual(problems, [])
		self.assertEqual(draft["repo"], "hoops-mccann-dev/hoi4-agent-tools")
		self.assertEqual(draft["labels"], ["enhancement"])
		self.assertEqual(draft["signature"], "enhancement|agent_tools|draw_picture_reference_river")
		self.assertIn("loop-signature: enhancement|agent_tools|draw_picture_reference_river\n", draft["body"])
		self.assertIn("loop-request: user", draft["body"])
		self.assertIn("never", draft["body"])
		self.assertEqual(ur.also_asked_comment(draft["signature"]).splitlines()[-1],
			"loop-also-asked: enhancement|agent_tools|draw_picture_reference_river")

	def test_user_written_request_refuses_private_text(self):
		cases = [("kit", "Velmora needs a river tool.", ""), ("kit", "Rivers from C:\\Users\\someone\\map", ""),
			("kit", "Rivers from a picture.", "See https://example.com/thread."),
			("kit", "Rivers from a picture.", "The VLM tag needs it."), ("vscode", "Rivers from a picture.", ""),
			("kit", "Please, it would be able to.", "")]
		for client, ask, detail in cases:
			draft, problems = ur.enhancement_request(client, ask, detail=detail, workspace=self.root)
			self.assertIsNone(draft, (ask, detail))
			self.assertTrue(problems, (ask, detail))

	def test_report_allows_relative_paths_and_length(self):
		report = ("Reproduction: create common/ideas/abc_ideas.txt with one idea `abc_example_idea` and a modifier "
			"block, then run hoi4_idea_write on events/example_events.txt. The tool answers blocked with "
			"IDEA_SCOPE_UNKNOWN although the scope is valid. Expected: the idea is written. " * 2)
		ok, problems = ur.filter_report(report, self.root)
		self.assertTrue(ok, problems)
		self.assertTrue(ur.filter_report("Edit common/national_focus/abc_focus_tree_2024_v3.txt then render.", self.root)[0])

	def test_report_refuses_everything_private(self):
		for text in ("Failed on C:\\Users\\someone\\mods\\x", "The file /home/someone/mod/events was missing.",
				"Open ~/Documents/mod first.", "See https://example.com/thread.", "Mail a.person@example.org.",
				"Asked by @someone.", "The key sk-abcdef1234567890 was rejected.", "Token ghp_ABCDEFGHIJ0123456789.",
				"Value Zq81mXv0LpT6rWs3NbY29kQ was wrong.", "The VLM tag broke in common/ideas/vlm_ideas.txt.",
				"Velmora events in events/example.txt did not fire.", "Share \\\\server\\share\\mod."):
			ok, problems = ur.filter_report(text, self.root)
			self.assertFalse(ok, text)

	def test_unknown_tool_names_become_other(self):
		record = ur.make_record("agent_tools", "4.23.0", known_tools=["hoi4_focus_rewrite"],
			tools_used=["hoi4_focus_rewrite", "my_private_server_tool"],
			faults=[{"tool": "my_private_server_tool", "code": "E_BAD"}])
		self.assertEqual(record["tools_used"], ["hoi4_focus_rewrite", "other"])
		self.assertEqual(record["faults"], [{"tool": "other", "code": "E_BAD"}])


class FakeStore:
	def __init__(self, status=200, refuse=()):
		self.status, self.refuse, self.calls = status, set(refuse), []

	def __call__(self, method, url, body):
		self.calls.append((method, url, json.loads(body) if body else None))
		if self.status != 200:
			return self.status, {}
		if method == "DELETE":
			return 200, {"deleted": 2}
		records = json.loads(body)
		return 200, {"accepted": len(records) - len(self.refuse),
			"refused": [{"index": i, "problems": ["x"]} for i in self.refuse if i < len(records)]}


class ConsentTests(unittest.TestCase):
	def setUp(self):
		self.tmp = tempfile.TemporaryDirectory()
		self.home = Path(self.tmp.name)

	def tearDown(self):
		self.tmp.cleanup()

	def record(self):
		return ur.make_record("kit", "2.4.0", home=self.home, task_category="events", outcome="worked")

	def outbox(self):
		return ur._read_lines(ur._outbox(self.home))

	def test_nothing_is_written_before_the_user_answers(self):
		self.assertIsNone(ur.consent(self.home))
		self.assertFalse(ur.emit(self.record(), self.home))
		self.assertFalse((self.home / "usage-data").exists())
		store = FakeStore()
		self.assertEqual(ur.send(self.home, http=store)["status"], "off")
		self.assertEqual(store.calls, [])

	def test_no_means_nothing_written(self):
		ur.set_consent(False, self.home)
		self.assertFalse(ur.emit(self.record(), self.home))
		self.assertIsNone(ur.install_id(self.home))

	def test_yes_makes_an_id_and_writes(self):
		ur.set_consent(True, self.home)
		self.assertRegex(ur.install_id(self.home), ur.UUID4)
		record = self.record()
		self.assertEqual(record["install_id"], ur.install_id(self.home))
		self.assertTrue(ur.emit(record, self.home))
		self.assertEqual(len(self.outbox()), 1)

	def test_other_settings_are_kept(self):
		path = self.home / "settings.json"
		path.write_text(json.dumps({"report_tool_faults_automatically": True, "chaosx_member_salt": "s"}), encoding="utf-8")
		ur.set_consent(True, self.home)
		ur.set_consent(False, self.home)
		ur.reset(self.home, endpoint="http://store/v1/records", http=FakeStore())
		kept = json.loads(path.read_text(encoding="utf-8"))  # other clients keep their own keys here (ChaosX's salt)
		self.assertTrue(kept["report_tool_faults_automatically"])
		self.assertEqual(kept["chaosx_member_salt"], "s")

	def test_off_empties_the_outbox(self):
		ur.set_consent(True, self.home)
		ur.emit(self.record(), self.home)
		ur.set_consent(False, self.home)
		self.assertEqual(self.outbox(), [])

	def test_invalid_record_is_not_written(self):
		ur.set_consent(True, self.home)
		record = self.record()
		record["task_category"] = "secret"
		self.assertFalse(ur.emit(record, self.home))

	def test_send_moves_accepted_to_sent_and_drops_refused(self):
		ur.set_consent(True, self.home)
		for _ in range(3):
			ur.emit(self.record(), self.home)
		result = ur.send(self.home, http=FakeStore(refuse=[1]))
		self.assertEqual((result["sent"], result["refused"], result["kept"]), (2, 1, 0))
		self.assertEqual(len(ur._read_lines(ur._sent(self.home))), 2)
		self.assertEqual(self.outbox(), [])

	def test_store_down_keeps_the_outbox(self):
		ur.set_consent(True, self.home)
		ur.emit(self.record(), self.home)
		result = ur.send(self.home, http=FakeStore(status=0))
		self.assertEqual(result["kept"], 1)
		self.assertEqual(result["status"], "store unreachable")
		self.assertEqual(len(self.outbox()), 1)

	def test_outbox_is_capped(self):
		ur.set_consent(True, self.home)
		old = {"queued": "2000-01-01", "record": self.record()}
		ur._write_lines(ur._outbox(self.home), [old] + [{"queued": "2999-01-01", "record": self.record()}] * (ur.OUTBOX_MAX_RECORDS + 5))
		ur.emit(self.record(), self.home)
		rows = self.outbox()
		self.assertEqual(len(rows), ur.OUTBOX_MAX_RECORDS)
		self.assertNotIn("2000-01-01", {r["queued"] for r in rows})

	def test_reset_empties_outbox_deletes_old_and_makes_new_id(self):
		ur.set_consent(True, self.home)
		old = ur.install_id(self.home)
		ur.emit(self.record(), self.home)
		store = FakeStore()
		result = ur.reset(self.home, endpoint="http://store/v1/records", http=store)
		self.assertEqual(store.calls[0][:2], ("DELETE", "http://store/v1/records?install_id=" + old))
		self.assertNotEqual(result["install_id"], old)
		self.assertEqual(self.outbox(), [])


if __name__ == "__main__":
	unittest.main()

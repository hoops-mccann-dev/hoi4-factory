"""The weekly improvement loop: pull usage records, find recurring problems, file or update one issue each, and check
whether each shipped fix made its signature's rate fall. Contract section 4: docs/02-architecture/improvement-loop-contract.md.

	READ_SECRET=... python loop.py --store https://<worker>/v1/records            # file issues with gh
	python loop.py --records sample.json --drafts out/ --issues issues.json      # dry run, writes drafts only

It prints only aggregate counts. Record contents, notes and install ids never go into an issue, a log or the state file.
A fault, failed check or failing category is filed as a `bug`. A missed feature is an `enhancement`, grouped by the tool it
names and its ask key, and filed in that tool's repository (contract section 4a). The fixer never takes an enhancement.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import urllib.request
from collections import defaultdict
from dataclasses import dataclass, field
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from typing import Callable, Dict, Iterable, List, Optional, Sequence, Set, Tuple

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import usage_record  # noqa: E402  the shared library: the repositories and the ask key of an enhancement

REPOSITORIES = usage_record.REPOSITORIES
MIN_INSTALLS = 3          # distinct installs that show a problem before it becomes an issue
MIN_DAYS = 3              # days the store saw an install before it counts
CATEGORY_RATE = 0.30      # failed or abandoned share that makes a category a problem
CATEGORY_INSTALLS = 10
VALIDATED_RATIO = 0.25    # the share must fall to a quarter or less
MIN_EXPECTED_HITS = 5     # decide only once the baseline predicts this many hits on the fixed versions
USE_KEEP = 0.5            # the tool's use on the fixed versions must be at least half of before
LOW_TRAFFIC_DAYS = 90
RECENT_DAYS = 28         # the fixed versions are judged on the last four weeks, so a fault that returns shows
LABELS = ("loop", "loop-unverified", "loop-feature", "loop-validated", "loop-partial", "loop-regressed", "loop-low-traffic",
	"loop-in-progress", "loop-needs-info", "loop-needs-maintainer")  # the last three are set by the fixer (improvement/fixer/PROMPT.md)
# The kind of each issue, as GitHub's standard labels with their standard colours. A fault, a failed check or a failing
# category is a bug. A missed feature is an enhancement and never a bug. These are created only where missing, so a
# repository's own colours stay. `loop-feature` stays in LABELS for issues filed before enhancements had their own kind.
KIND_LABELS = {"bug": ("d73a4a", "Something isn't working"), "enhancement": ("a2eeef", "New feature or request")}

SIGNATURE_MARK = re.compile(r"loop-signature: (\S+)")
ALSO_ASKED_MARK = re.compile(r"^loop-also-asked: (\S+)\s*$", re.MULTILINE)
USER_REQUEST_MARK = re.compile(r"^loop-request: user\s*$", re.MULTILINE)
COUNT_MARK = re.compile(r"loop-count: installs=(\d+) users=(\d+)")
FIXED_MARK = re.compile(r"^\s*(?:\S.*\s)?loop-fixed-in: ([a-z_]+)@(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)\s*$", re.MULTILINE)
BASELINE_MARK = re.compile(r"loop-baseline: share=([0-9.]+) users=(\d+) hits=(\d+) faults_per_user=([0-9.]+) use=([0-9.]+) day=(\S+)")


def version_key(text: str) -> Tuple:
	match = re.match(r"^(\d+)\.(\d+)\.(\d+)(?:-(.+))?$", text or "")
	if not match:
		return (-1,)
	major, minor, patch, pre = match.groups()
	# A pre-release sorts before its release.
	return (int(major), int(minor), int(patch), 0 if pre else 1, pre or "")


@dataclass
class Row:
	day: str
	record: dict


@dataclass
class Signature:
	key: str
	kind: str
	client: str
	title: str
	tool: Optional[str] = None
	category: Optional[str] = None
	hits: Set[str] = field(default_factory=set)
	users: Set[str] = field(default_factory=set)

	@property
	def repo(self) -> str:
		return REPOSITORIES.get(self.client, REPOSITORIES["kit"])

	@property
	def kind_label(self) -> str:
		return "enhancement" if self.kind == "enhancement" else "bug"


def enhancement_of(record: dict) -> Optional[Tuple[str, str]]:
	"""The tool and the group of a missed feature, or None. A record with `enhancement` names both. An older record
	with only `missing_capability` and a note is treated as an enhancement of the client that sent it (ChaosX speaks
	for the kit), grouped by the ask key of its note. Without a usable note it is grouped by its task category, as
	`in:<category>`. The note itself never leaves this function."""
	wish = record.get("enhancement")
	if isinstance(wish, dict) and wish.get("client") in REPOSITORIES and isinstance(wish.get("ask"), str):
		return wish["client"], wish["ask"]
	if record.get("missing_capability") is not True:
		return None
	client = record["client"] if record["client"] in REPOSITORIES and record["client"] != "chaosx" else "kit"
	note = record.get("note")
	key = ask_key_of_note(note) if isinstance(note, str) else None
	return client, key or f"in:{record['task_category']}"


def ask_key_of_note(note: str) -> Optional[str]:
	"""The ask key of an older client's note. A note that breaks the pattern filter gives no key, so the store's
	checks are repeated here before any word of it can reach a title."""
	return None if usage_record.note_pattern_problems(note) else usage_record.ask_key(note)


def trusted_installs(rows: Sequence[Row]) -> Set[str]:
	"""Installs the store saw on at least MIN_DAYS different days. Fresh ids made in bulk do not count yet."""
	days: Dict[str, Set[str]] = defaultdict(set)
	for row in rows:
		days[row.record["install_id"]].add(row.day)
	return {install for install, seen in days.items() if len(seen) >= MIN_DAYS}


def _tools(record: dict) -> Set[str]:
	return set(record.get("tools_used", [])) | {f["tool"] for f in record.get("faults", [])}


def hits_of(key: str, record: dict) -> bool:
	kind, _, rest = key.partition("|")
	if kind == "fault":
		tool, _, code = rest.partition("|")
		return any(f["tool"] == tool and f["code"] == code for f in record.get("faults", []))
	if kind == "check":
		return rest in record.get("failed_checks", [])
	if kind == "category":
		return record["task_category"] == rest and record["outcome"] in ("failed", "abandoned")
	if kind == "enhancement":
		client, _, ask = rest.partition("|")
		return enhancement_of(record) == (client, ask)
	if kind == "feature":  # issues filed before enhancements had their own kind
		return record["task_category"] == rest and record.get("missing_capability") is True
	return False


def uses(key: str, record: dict) -> bool:
	"""Whether the record had a chance to hit the signature: the denominator of its rate."""
	kind, _, rest = key.partition("|")
	if kind == "fault":
		return rest.partition("|")[0] in _tools(record)
	if kind == "check":
		return record["client"] == "kit"
	if kind == "enhancement":
		client = rest.partition("|")[0]
		wish = enhancement_of(record)
		return record["client"] == client or (wish is not None and wish[0] == client)
	return record["task_category"] == rest


def find_signatures(rows: Sequence[Row], trusted: Set[str]) -> List[Signature]:
	found: Dict[str, Signature] = {}
	category_users: Dict[str, Set[str]] = defaultdict(set)
	category_bad: Dict[str, Set[str]] = defaultdict(set)

	def get(key: str, **kw) -> Signature:
		if key not in found:
			found[key] = Signature(key=key, **kw)
		return found[key]

	for row in rows:
		r, install = row.record, row.record["install_id"]
		if install not in trusted:
			continue
		for fault in r.get("faults", []):
			if fault["tool"] == "other":
				continue
			get(f"fault|{fault['tool']}|{fault['code']}", kind="fault", client=r["client"], tool=fault["tool"],
				title=f"{fault['tool']} fails with {fault['code']}").hits.add(install)
		for check in r.get("failed_checks", []):
			get(f"check|{check}", kind="check", client="kit", title=f"The check {check} fails often").hits.add(install)
		category_users[r["task_category"]].add(install)
		if r["outcome"] in ("failed", "abandoned"):
			category_bad[r["task_category"]].add(install)
		wish = enhancement_of(r)
		if wish is not None:
			client, ask = wish
			category = ask[3:] if ask.startswith("in:") else None
			title = (f"Enhancement: users miss a capability in {category}" if category
				else f"Enhancement for {client}: {usage_record.ask_words(ask)}")
			get(usage_record.enhancement_signature(client, ask), kind="enhancement", client=client, category=category,
				title=title).hits.add(install)
	for category, users in category_users.items():
		bad = category_bad[category]
		if len(users) >= CATEGORY_INSTALLS and len(bad) / len(users) >= CATEGORY_RATE:
			sig = get(f"category|{category}", kind="category", client="kit", category=category,
				title=f"Tasks in {category} often fail or are abandoned")
			sig.hits |= bad
	for sig in found.values():
		sig.users = {row.record["install_id"] for row in rows if row.record["install_id"] in trusted and uses(sig.key, row.record)}
	return sorted((s for s in found.values() if len(s.hits) >= MIN_INSTALLS), key=lambda s: (-len(s.hits), s.key))


def share(rows: Iterable[Row], key: str, trusted: Set[str], client: str, version_ok: Callable[[str], bool]) -> Tuple[float, int, int, float, float]:
	"""On the versions version_ok accepts: share of users that hit the signature, users, hits, the tool's faults per
	user, and its use (users of the signature among all active installs of the client)."""
	users: Set[str] = set()
	hits: Set[str] = set()
	active: Set[str] = set()
	faults = 0
	tool = key.split("|")[1] if key.startswith("fault|") else None
	for row in rows:
		r = row.record
		if r["install_id"] not in trusted or r["client"] != client or not version_ok(r["client_version"]):
			continue
		active.add(r["install_id"])
		if uses(key, r):
			users.add(r["install_id"])
			if tool:
				faults += sum(1 for f in r.get("faults", []) if f["tool"] == tool)
		if hits_of(key, r):
			hits.add(r["install_id"])
	n = len(users)
	return (len(hits) / n if n else 0.0, n, len(hits), faults / n if n else 0.0, n / len(active) if active else 0.0)


def judge(baseline: Tuple[float, int, int, float, float], after: Tuple[float, int, int, float, float], fixed_day: str, today: str) -> Optional[str]:
	"""validated, partial, regressed, low-traffic, or None when there is not enough data yet."""
	b_share, _, _, b_faults, b_use = baseline
	a_share, a_users, _, a_faults, a_use = after
	if b_share * a_users < MIN_EXPECTED_HITS:
		age = (date.fromisoformat(today) - date.fromisoformat(fixed_day)).days
		return "low-traffic" if age >= LOW_TRAFFIC_DAYS else None
	if a_share >= b_share:
		return "regressed"
	if a_share <= b_share * VALIDATED_RATIO and a_faults <= b_faults and a_use >= b_use * USE_KEEP:
		return "validated"
	return "partial"


# GitHub: real (gh) or a draft store for dry runs and tests. Both keep the same issue shape.
@dataclass
class Issue:
	repo: str
	number: int
	state: str
	labels: List[str]
	body: str
	comments: List[dict]  # {"body": str, "day": "YYYY-MM-DD"}

	def text(self) -> str:
		return "\n".join([self.body] + [c["body"] for c in self.comments])

	def comment_text(self) -> str:
		"""Only comments: markers are set and read there, never in the body, which explains them."""
		return "\n".join(c["body"] for c in self.comments)


class DraftGitHub:
	"""Keeps issues in a JSON file and writes every action as a draft. Files nothing anywhere."""

	def __init__(self, issues_path: Optional[Path], drafts: Path):
		self.path, self.drafts = issues_path, drafts
		raw = json.loads(issues_path.read_text(encoding="utf-8")) if issues_path and issues_path.is_file() else []
		self.issues = [Issue(**i) for i in raw]
		self.actions: List[dict] = []

	def find(self, repo: str, key: str) -> Optional[Issue]:
		# An exact match, so `fault|t|CODE` never finds the issue of `fault|t|CODE_LONGER`.
		for issue in self.issues:
			if issue.repo == repo and key in SIGNATURE_MARK.findall(issue.body):
				return issue
		return None

	def watched(self) -> List[Issue]:
		return [i for i in self.issues if "loop" in i.labels]

	def create(self, repo: str, title: str, body: str, labels: List[str]) -> Issue:
		issue = Issue(repo, 1 + max([i.number for i in self.issues if i.repo == repo] or [0]), "open", list(labels), body, [])
		self.issues.append(issue)
		self.actions.append({"action": "create", "repo": repo, "number": issue.number, "title": title, "labels": labels, "body": body})
		return issue

	def comment(self, issue: Issue, body: str, today: str) -> None:
		issue.comments.append({"body": body, "day": today})
		self.actions.append({"action": "comment", "repo": issue.repo, "number": issue.number, "body": body})

	def labels(self, issue: Issue, add: Sequence[str] = (), remove: Sequence[str] = ()) -> None:
		if not add and not remove:
			return
		issue.labels = [l for l in issue.labels if l not in remove] + [l for l in add if l not in issue.labels]
		self.actions.append({"action": "labels", "repo": issue.repo, "number": issue.number, "add": list(add), "remove": list(remove)})

	def reopen(self, issue: Issue) -> None:
		issue.state = "open"
		self.actions.append({"action": "reopen", "repo": issue.repo, "number": issue.number})

	def save(self) -> None:
		self.drafts.mkdir(parents=True, exist_ok=True)
		(self.drafts / "actions.json").write_text(json.dumps(self.actions, indent=2) + "\n", encoding="utf-8", newline="\n")
		(self.drafts / "issues.json").write_text(json.dumps([i.__dict__ for i in self.issues], indent=2) + "\n", encoding="utf-8", newline="\n")


class GhGitHub(DraftGitHub):
	"""Files through the gh CLI, signed in as the loop's GitHub App token (GH_TOKEN)."""

	def __init__(self, run: Callable[[List[str]], str] = None):
		self.run = run or (lambda args: subprocess.run(args, check=True, capture_output=True, text=True, encoding="utf-8").stdout)
		self.actions, self.issues, self.drafts, self.path = [], [], None, None
		for repo in REPOSITORIES.values():
			for label in LABELS:  # gh refuses an issue whose label does not exist yet
				self.run(["gh", "label", "create", label, "--repo", repo, "--force", "--color", "5319e7",
					"--description", "Improvement loop"])
			present = {item["name"] for item in json.loads(self.run(["gh", "label", "list", "--repo", repo, "--limit", "500",
				"--json", "name"]) or "[]")}
			for label, (color, description) in KIND_LABELS.items():
				if label not in present:
					self.run(["gh", "label", "create", label, "--repo", repo, "--color", color, "--description", description])
			out = self.run(["gh", "issue", "list", "--repo", repo, "--state", "all", "--label", "loop", "--limit", "500",
				"--json", "number,state,labels,body,comments"])
			# Open fault reports that users' agents filed with a signature line but no loop label yet.
			reports = self.run(["gh", "issue", "list", "--repo", repo, "--state", "open", "--search", '"loop-signature" in:body',
				"--limit", "200", "--json", "number,state,labels,body,comments"])
			seen = {issue.number for issue in self.issues if issue.repo == repo}
			for item in json.loads(out or "[]") + json.loads(reports or "[]"):
				if item["number"] in seen:
					continue
				seen.add(item["number"])
				self.issues.append(Issue(repo, item["number"], item["state"].lower(), [l["name"] for l in item["labels"]],
					item["body"], [{"body": c["body"], "day": c["createdAt"][:10]} for c in item.get("comments", [])]))

	def create(self, repo, title, body, labels):
		issue = super().create(repo, title, body, labels)
		url = self.run(["gh", "issue", "create", "--repo", repo, "--title", title, "--body", body, *sum((["--label", l] for l in labels), [])]).strip()
		issue.number = int(url.rstrip("/").split("/")[-1])
		return issue

	def comment(self, issue, body, today):
		super().comment(issue, body, today)
		self.run(["gh", "issue", "comment", str(issue.number), "--repo", issue.repo, "--body", body])

	def labels(self, issue, add=(), remove=()):
		if not add and not remove:
			return
		super().labels(issue, add, remove)
		args = ["gh", "issue", "edit", str(issue.number), "--repo", issue.repo]
		args += sum((["--add-label", l] for l in add), []) + sum((["--remove-label", l] for l in remove), [])
		self.run(args)

	def reopen(self, issue):
		super().reopen(issue)
		self.run(["gh", "issue", "reopen", str(issue.number), "--repo", issue.repo])

	def save(self):
		pass


def counts_text(sig: Signature, rows: Sequence[Row], trusted: Set[str]) -> str:
	versions: Dict[str, int] = defaultdict(int)
	for row in rows:
		if row.record["install_id"] in sig.hits and hits_of(sig.key, row.record):
			versions[row.record["client_version"]] += 1
	top = ", ".join(f"{v} ({n})" for v, n in sorted(versions.items(), key=lambda x: version_key(x[0]), reverse=True)[:5])
	return (f"{len(sig.hits)} of {len(sig.users)} installs that used it hit this signature. Versions with hits: {top}. "
		"Counts come from anonymous usage records. No user text is included.")


def asked_counts(sig: Signature, issue: Optional[Issue]) -> Tuple[int, int]:
	"""How many asked for an enhancement: trusted installs in the usage records, and users on the issue (the one who
	filed it through a client, and each `loop-also-asked` comment with this signature)."""
	users = 0
	if issue is not None:
		users = (1 if USER_REQUEST_MARK.search(issue.body) else 0) + ALSO_ASKED_MARK.findall(issue.comment_text()).count(sig.key)
	return len(sig.hits), users


def asked_text(installs: int, users: int) -> str:
	on_issue = f", and {users} {'user' if users == 1 else 'users'} asked on this issue" if users else ""
	return (f"{installs} installs asked for this in the anonymous usage records{on_issue}. In all {installs + users} asked. "
		f"Counts come from anonymous usage records and this issue. No user text is included.\n\n"
		f"loop-count: installs={installs} users={users}")


def issue_body(sig: Signature, counts: str) -> str:
	if sig.kind == "enhancement":
		what = (f"Several users wanted something no tool or skill does, in `{sig.category}`." if sig.category else
			f"Several users asked `{sig.client}` for the same thing that no tool or skill does yet: "
			f"{usage_record.ask_words(sig.key.split('|', 2)[2])}.")
		return (f"{what}\n\nThis is an enhancement, not a fault. It waits for the maintainer, and the loop fixer never "
			f"starts work on it by itself.\n\n{counts}\n\nWhen a release adds it, comment "
			f"`loop-fixed-in: {sig.client}@<version>` and the loop checks that fewer users ask for it.\n\n"
			f"<!-- loop-signature: {sig.key} -->\nloop-signature: {sig.key}\n")
	what = {"fault": f"The tool call `{sig.tool}` fails with the code in the title for several users.",
		"check": "This check fails for many users of the kit.",
		"category": f"Tasks of the kind `{sig.category}` end failed or abandoned unusually often."}[sig.kind]
	return (f"{what}\n\n{counts}\n\nWhen a release fixes this, comment `loop-fixed-in: {sig.client}@<version>` and the "
		f"loop checks that the rate falls.\n\n<!-- loop-signature: {sig.key} -->\nloop-signature: {sig.key}\n")


def run_loop(rows: Sequence[Row], gh: DraftGitHub, today: str) -> dict:
	trusted = trusted_installs(rows)
	signatures = find_signatures(rows, trusted)
	summary = {"records": len(rows), "installs": len({r.record["install_id"] for r in rows}), "trusted": len(trusted),
		"signatures": len(signatures), "created": 0, "enhancements": 0, "updated": 0, "confirmed": 0, "adopted": 0,
		"judged": defaultdict(int)}
	for sig in signatures:
		issue = gh.find(sig.repo, sig.key)
		enhancement = sig.kind == "enhancement"
		counts = asked_text(*asked_counts(sig, issue)) if enhancement else counts_text(sig, rows, trusted)
		if issue is None:
			gh.create(sig.repo, f"[loop] {sig.title}", issue_body(sig, counts), ["loop", "loop-unverified", sig.kind_label])
			summary["created"] += 1
			if enhancement:
				summary["enhancements"] += 1
			continue
		# An enhancement is never a bug, and every issue carries its kind.
		wrong = [l for l in issue.labels if enhancement and l == "bug"]
		if "loop" not in issue.labels:
			# A report or request filed by a user's agent (the kit's report_fault.py) carries the same signature line. The
			# store's counts confirm it now, so it joins the loop as a confirmed issue instead of getting a duplicate.
			gh.labels(issue, add=["loop", sig.kind_label], remove=[l for l in issue.labels if l == "loop-unverified"] + wrong)
			summary["adopted"] += 1
		elif "loop-unverified" in issue.labels:
			gh.labels(issue, add=[l for l in (sig.kind_label,) if l not in issue.labels], remove=["loop-unverified"] + wrong)
			summary["confirmed"] += 1
		elif sig.kind_label not in issue.labels or wrong:
			gh.labels(issue, add=[l for l in (sig.kind_label,) if l not in issue.labels], remove=wrong)
		if FIXED_MARK.search(issue.comment_text()) or issue.state != "open":
			continue
		if enhancement:
			# The count is posted when it changed, so an enhancement nobody new asked for stays quiet.
			last = COUNT_MARK.findall(issue.text())
			if last and tuple(int(n) for n in last[-1]) == asked_counts(sig, issue):
				continue
		gh.comment(issue, f"Weekly count: {counts}", today)
		summary["updated"] += 1
	for issue in gh.watched():
		check_fix(issue, rows, trusted, gh, today, summary)
	summary["judged"] = dict(summary["judged"])
	return summary


def check_fix(issue: Issue, rows: Sequence[Row], trusted: Set[str], gh: DraftGitHub, today: str, summary: dict) -> None:
	text = issue.comment_text()
	sig_match, fixes = SIGNATURE_MARK.search(issue.body), FIXED_MARK.findall(text)
	if not sig_match or not fixes:
		return
	key, (client, version) = sig_match.group(1), fixes[-1]  # the latest fix counts
	fixed_key = version_key(version)
	baselines = [m for m in BASELINE_MARK.finditer(text) if f"before {client}@{version}:" in text[max(0, m.start() - 200):m.start()]]
	baseline_match = baselines[-1] if baselines else None
	if not baseline_match:
		b = share(rows, key, trusted, client, lambda v: version_key(v) < fixed_key)
		gh.comment(issue, f"Baseline before {client}@{version}: {b[2]} of {b[1]} users hit this signature.\n\n"
			f"loop-baseline: share={b[0]:.4f} users={b[1]} hits={b[2]} faults_per_user={b[3]:.4f} use={b[4]:.4f} day={today}", today)
		return
	baseline = (float(baseline_match.group(1)), int(baseline_match.group(2)), int(baseline_match.group(3)),
		float(baseline_match.group(4)), float(baseline_match.group(5)))
	since = (date.fromisoformat(today) - timedelta(days=RECENT_DAYS)).isoformat()
	after = share([r for r in rows if r.day >= since], key, trusted, client, lambda v: version_key(v) >= fixed_key)
	verdict = judge(baseline, after, baseline_match.group(6), today)
	if verdict is None:
		return
	label = f"loop-{verdict}"
	current = [l for l in issue.labels if l in ("loop-validated", "loop-partial", "loop-regressed", "loop-low-traffic")]
	if current == [label]:
		return
	summary["judged"][verdict] += 1
	gh.comment(issue, f"Fix check for {client}@{version}: before {baseline[0]:.1%} of {baseline[1]} users, now "
		f"{after[0]:.1%} of {after[1]} users ({after[2]} hits). Verdict: {verdict}.", today)
	gh.labels(issue, add=[label], remove=[l for l in current if l != label])
	if verdict == "regressed" and issue.state != "open":
		gh.reopen(issue)


PLAIN_VERSION = re.compile(r"^\d{1,3}\.\d{1,3}\.\d{1,3}$")
FAULT_CODE = re.compile(r"^(?:timeout|exit_\d{1,3})$")
SETUP_RUNS = {"detailed_spec": "install", "continue": "update", "fix": "repair"}  # what HOI4 Agentic Setup sends for each run


def recent_counts(rows: Sequence[Row], today: str) -> List[dict]:
	"""What the last two received days show, before any install can be trusted: installs per client, version and result.
	For the log only. It files nothing, prints fixed words only, everything else as `other`, and a line needs MIN_INSTALLS
	installs. A sender can make up fresh ids, so a line is a reason to look and never proof."""
	since = (date.fromisoformat(today) - timedelta(days=1)).isoformat()
	seen: Dict[Tuple[str, str, str, str], Set[str]] = defaultdict(set)
	for row in rows:
		if row.day < since:
			continue
		r = row.record
		client = r["client"] if r["client"] in REPOSITORIES else "other"
		version = r["client_version"] if PLAIN_VERSION.match(r["client_version"]) else "other"
		task = SETUP_RUNS.get(r["request_shape"], "other") if client == "setup" else "task"
		results = {"any", r["outcome"] if r["outcome"] in usage_record.OUTCOMES else "other"}
		for fault in r.get("faults", []):
			results.add(f"fault:{fault['code'] if FAULT_CODE.match(fault['code']) else 'other'}")
		for result in results:
			seen[(client, version, task, result)].add(r["install_id"])
	return [{"client": c, "version": v, "run": t, "result": o, "installs": len(ids)}
		for (c, v, t, o), ids in sorted(seen.items()) if len(ids) >= MIN_INSTALLS]


def pull(store: str, secret: str, fetch: Callable[[str, str], dict] = None) -> List[Row]:
	def default_fetch(url: str, token: str) -> dict:
		request = urllib.request.Request(url, headers={"authorization": f"Bearer {token}", "user-agent": "hoi4-improvement-loop"})
		with urllib.request.urlopen(request, timeout=30) as response:
			return json.loads(response.read())
	fetch = fetch or default_fetch
	rows: List[Row] = []
	after = 0
	while True:
		page = fetch(f"{store}?after={after}&limit=1000", secret)
		rows += [Row(item["received_day"], item["record"]) for item in page["records"]]
		if not page["records"] or page["next"] == after:
			return rows
		after = page["next"]


def main(argv: Optional[Sequence[str]] = None) -> int:
	parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
	parser.add_argument("--store", help="the Worker's /v1/records URL. The read secret comes from READ_SECRET")
	parser.add_argument("--records", type=Path, help="a JSON list of {received_day, record}, instead of the store")
	parser.add_argument("--drafts", type=Path, help="write drafts here and file nothing")
	parser.add_argument("--issues", type=Path, help="with --drafts: the issues the draft run starts from")
	parser.add_argument("--state", type=Path, help="write the aggregate summary here (counts only)")
	parser.add_argument("--today", default=datetime.now(timezone.utc).strftime("%Y-%m-%d"))
	args = parser.parse_args(argv)
	if args.records:
		rows = [Row(i["received_day"], i["record"]) for i in json.loads(args.records.read_text(encoding="utf-8"))]
	elif args.store and os.environ.get("READ_SECRET"):
		rows = pull(args.store, os.environ["READ_SECRET"])
	else:
		parser.error("give --records, or --store with READ_SECRET set")
	gh = DraftGitHub(args.issues, args.drafts) if args.drafts else GhGitHub()
	summary = run_loop(rows, gh, args.today)
	gh.save()
	text = json.dumps({"day": args.today, **summary}, indent=2, sort_keys=True)
	print(text)
	print("last two days, untrusted installs included:")
	for line in recent_counts(rows, args.today):
		print(json.dumps(line))
	if args.state:
		args.state.write_text(text + "\n", encoding="utf-8", newline="\n")
	return 0


if __name__ == "__main__":
	sys.exit(main())

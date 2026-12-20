"""The weekly improvement loop: pull usage records, find recurring problems, file or update one issue each, and check
whether each shipped fix made its signature's rate fall. Contract section 4: docs/02-architecture/improvement-loop-contract.md.

	READ_SECRET=... python loop.py --store https://<worker>/v1/records            # file issues with gh
	python loop.py --records sample.json --drafts out/ --issues issues.json      # dry run, writes drafts only

It prints only aggregate counts. Record contents, notes and install ids never go into an issue, a log or the state file.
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

REPOSITORIES = {
	"kit": "klimPaskov/Agentic-HOI4-Modding",
	"agent_tools": "klimPaskov/hoi4-agent-tools",
	"imagegen": "klimPaskov/hoi4-imagegen-mcp",
	"live_tools": "klimPaskov/HOI4-Live-Tools",
	"setup": "klimPaskov/HOI4-Mod-Setup",
	"chaosx": "klimPaskov/chaosx-discord-bot",
}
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

SIGNATURE_MARK = re.compile(r"loop-signature: (\S+)")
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
	if kind == "feature":
		return record["task_category"] == rest and record.get("missing_capability") is True
	return False


def uses(key: str, record: dict) -> bool:
	"""Whether the record had a chance to hit the signature: the denominator of its rate."""
	kind, _, rest = key.partition("|")
	if kind == "fault":
		return rest.partition("|")[0] in _tools(record)
	if kind == "check":
		return record["client"] == "kit"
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
		if r.get("missing_capability") is True:
			get(f"feature|{r['task_category']}", kind="feature", client="kit", category=r["task_category"],
				title=f"Users miss a capability in {r['task_category']}").hits.add(install)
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
		for issue in self.issues:
			if issue.repo == repo and f"loop-signature: {key}" in issue.body:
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


def issue_body(sig: Signature, counts: str) -> str:
	what = {"fault": f"The tool call `{sig.tool}` fails with the code in the title for several users.",
		"check": "This check fails for many users of the kit.",
		"category": f"Tasks of the kind `{sig.category}` end failed or abandoned unusually often.",
		"feature": f"Several users wanted something no tool or skill does, in `{sig.category}`. The loop agent reads the "
			"generic notes in the store and adds the capability here in its own words."}[sig.kind]
	return (f"{what}\n\n{counts}\n\nWhen a release fixes this, comment `loop-fixed-in: {sig.client}@<version>` and the "
		f"loop checks that the rate falls.\n\n<!-- loop-signature: {sig.key} -->\nloop-signature: {sig.key}\n")


def run_loop(rows: Sequence[Row], gh: DraftGitHub, today: str) -> dict:
	trusted = trusted_installs(rows)
	signatures = find_signatures(rows, trusted)
	summary = {"records": len(rows), "installs": len({r.record["install_id"] for r in rows}), "trusted": len(trusted),
		"signatures": len(signatures), "created": 0, "updated": 0, "confirmed": 0, "adopted": 0, "judged": defaultdict(int)}
	for sig in signatures:
		counts = counts_text(sig, rows, trusted)
		issue = gh.find(sig.repo, sig.key)
		if issue is None:
			labels = ["loop", "loop-unverified"] + (["loop-feature"] if sig.kind == "feature" else [])
			gh.create(sig.repo, f"[loop] {sig.title}", issue_body(sig, counts), labels)
			summary["created"] += 1
			continue
		if "loop" not in issue.labels:
			# A fault report filed by a user's agent (the kit's report_fault.py) carries the same signature line. The store's
			# counts confirm it now, so it joins the loop as a confirmed issue instead of getting a duplicate.
			gh.labels(issue, add=["loop"], remove=["loop-unverified"])
			summary["adopted"] += 1
		elif "loop-unverified" in issue.labels:
			gh.labels(issue, remove=["loop-unverified"])
			summary["confirmed"] += 1
		if not FIXED_MARK.search(issue.comment_text()) and issue.state == "open":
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
	if args.state:
		args.state.write_text(text + "\n", encoding="utf-8", newline="\n")
	return 0


if __name__ == "__main__":
	sys.exit(main())

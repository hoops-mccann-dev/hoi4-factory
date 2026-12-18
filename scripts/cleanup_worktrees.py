"""Automatic worktree and branch cleanup (D-335). Plain Python, runs on Windows and macOS. On Windows watch.sh runs it hourly.
Test: sh scripts/test_cleanup_worktrees.sh.

Removes a worktree only when all hold: clean (no uncommitted or untracked file), branch tip equals the head of a MERGED
pull request, not locked, no slot or process uses its path. Extra guards so active work is never touched: untouched for
IDLE_MIN minutes, no junction or symlink inside, no ignored file that is not a build output, and the folder can be
renamed (Windows refuses while a process works inside). Everything it does goes to cleanup.log. Everything else is only
listed in cleanup-list.txt. `--dry-run` changes nothing.
Tests: CLEANUP_PROJECTS, CLEANUP_REPOS (names, comma separated), CLEANUP_PR_JSON ({branch: head sha}), CLEANUP_STATE,
CLEANUP_IDLE_MIN.
"""
import datetime
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
FACTORY = HERE.parent
PROJECTS = Path(os.environ.get("CLEANUP_PROJECTS") or FACTORY.parent).resolve()
REPOS = (os.environ.get("CLEANUP_REPOS") or
         "agentic-hoi4-modding,ai-video-editor,hoi4-agent-tools,hoi4-factory,hoi4-imagegen-mcp,hoi4-live-tools,hoi4-mod-setup").split(",")
STATE = Path(os.environ.get("CLEANUP_STATE") or (FACTORY / ".work" / "machine-watch" if (FACTORY / ".work" / "machine-watch").is_dir() else FACTORY / ".work"))
IDLE_MIN = int(os.environ.get("CLEANUP_IDLE_MIN") or 120)
DRY = "--dry-run" in sys.argv
BUILD_DIRS = {"target", "node_modules", "__pycache__", ".pytest_cache", "dist"}
KEEP_EXT = {".mesh", ".anim", ".dds", ".glb", ".blend", ".md", ".png", ".jpg", ".env"}
OLD_S = 3 * 86400
ANCESTOR_IDLE_MIN = int(os.environ.get("CLEANUP_ANCESTOR_IDLE_MIN") or 360)
ANCESTOR_AGE_S = int(os.environ.get("CLEANUP_ANCESTOR_AGE_S") or 86400)

listed = []
LINK_OK = ("node_modules",)
RESUME_TEXT = ""


def log(text, logfile=None):
    line = f"{datetime.datetime.now():%F %T} {'DRY ' if DRY else ''}{text}"
    with open(STATE / (logfile or "cleanup.log"), "a", encoding="utf-8", newline="\n") as f:
        f.write(line + "\n")
    print(line)


def run(args, cwd=None, timeout=180):
    return subprocess.run(args, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)


def git(path, *args, crlf="false"):
    return run(["git", "--no-optional-locks", "-c", f"core.autocrlf={crlf}", "-c", "core.longpaths=true", "-C", str(path), *args])


def worktrees(repo):
    out = git(repo, "worktree", "list", "--porcelain")
    items, cur = [], {}
    for line in out.stdout.splitlines() + [""]:
        if not line:
            if cur:
                items.append(cur)
            cur = {}
            continue
        key, _, value = line.partition(" ")
        cur[key] = value
    return items


def slug(repo):
    url = git(repo, "remote", "get-url", "origin").stdout.strip()
    return url.removesuffix(".git").split("github.com")[-1].strip(":/")


def gh_json(args):
    for attempt in range(4):  # GitHub answers 504 now and then
        r = run(["gh", *args])
        if r.returncode == 0:
            break
        time.sleep(10 * (attempt + 1))
    if r.returncode != 0:
        raise RuntimeError("gh failed: " + r.stderr.strip()[:200])
    return json.loads(r.stdout)


def merged_heads(repo, branch):
    fake = os.environ.get("CLEANUP_PR_JSON")
    if fake:
        head = json.loads(Path(fake).read_text(encoding="utf-8")).get(branch)
        return {head} if head else set()
    prs = gh_json(["pr", "list", "--repo", slug(repo), "--state", "merged", "--head", branch, "--json", "headRefOid", "--limit", "30"])
    return {p["headRefOid"] for p in prs}


def default_ref(repo):
    r = git(repo, "symbolic-ref", "--short", "refs/remotes/origin/HEAD").stdout.strip()
    return r or "origin/main"


def in_default(repo, sha):
    """The commit is already part of origin's default branch (a plain merge, a fast-forward or a rebase of every commit)."""
    return git(repo, "merge-base", "--is-ancestor", sha, default_ref(repo)).returncode == 0


def old_commit(repo, sha):
    stamp = git(repo, "log", "-1", "--format=%ct", sha).stdout.strip()
    return bool(stamp) and time.time() - int(stamp) > ANCESTOR_AGE_S


def resume_text():
    """Names in a RESUME or state file changed in the last day: a lane that names a worktree or branch still works there."""
    parts = []
    cut = time.time() - 86400
    for pattern in ("RESUME*.md", "STATE*.md", "STATUS*.md"):
        for f in (FACTORY / ".work").glob(f"**/{pattern}" if os.environ.get("CLEANUP_DEEP") else f"*/{pattern}"):
            try:
                if f.stat().st_mtime > cut:
                    parts.append(f.read_text(encoding="utf-8", errors="replace"))
            except OSError:
                pass
    return "\n".join(parts).lower()


def process_lines():
    if os.name == "nt":
        cmd = "Get-CimInstance Win32_Process | ForEach-Object { $_.CommandLine }"
        r = run(["powershell", "-NoProfile", "-Command", cmd])
    else:
        r = run(["ps", "-axo", "command"])
    if r.returncode != 0 or not r.stdout.strip():
        raise RuntimeError("could not read the process list")
    return r.stdout.lower().replace("\\", "/")


def slot_text():
    base = FACTORY / ".work" / "tripo-round4"
    parts = []
    for f in [*base.glob("slots/s*/owner"), base / "hold"]:
        if f.is_file():
            parts.append(f.read_text(encoding="utf-8", errors="replace"))
    return "\n".join(parts).lower()


def inside(child, parent):
    return child != parent and parent in child.parents


def is_link(p):
    return os.path.islink(p) or getattr(os.path, "isjunction", lambda _p: False)(p)


def find_link(root, allowed=()):
    """First junction or symlink inside root. Links whose folder name is in `allowed` are skipped, and not followed."""
    stack = [str(root)]
    while stack:
        with os.scandir(stack.pop()) as it:
            for e in it:
                if is_link(e.path):
                    if e.name in allowed:
                        continue
                    return e.path
                if e.is_dir(follow_symlinks=False):
                    stack.append(e.path)
    return None


def unlink_allowed(root, allowed=("node_modules",)):
    """Remove the links named in `allowed` (never what they point to), so a worktree holding only such a link can go."""
    stack, done = [str(root)], []
    while stack:
        with os.scandir(stack.pop()) as it:
            for e in it:
                if is_link(e.path):
                    if e.name in allowed:
                        (os.rmdir if os.path.isdir(e.path) and not os.path.islink(e.path) else os.unlink)(e.path)
                        done.append(e.path)
                elif e.is_dir(follow_symlinks=False):
                    stack.append(e.path)
    return done


def ignored_blocker(path):
    out = git(path, "ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z")
    if out.returncode != 0:
        return "ignored files could not be listed"
    for entry in filter(None, out.stdout.split("\0")):
        parts = entry.rstrip("/").split("/")
        if BUILD_DIRS & set(parts) or entry.endswith((".pyc", ".log")) or entry == ".claude/settings.local.json":
            continue
        if parts[0] == ".work":
            full = path / entry
            files = [full] if full.is_file() else (f for f in full.rglob("*") if f.is_file())
            kept = next((f for f in files if f.suffix.lower() in KEEP_EXT or f.name.startswith(".env")), None)
            if kept is None:
                continue
            return f"keeps {kept.relative_to(path).as_posix()}"
        return f"ignored file or folder {entry}"
    return None


def idle_minutes(path):
    gitdir = Path(git(path, "rev-parse", "--absolute-git-dir").stdout.strip())
    stamps = [f.stat().st_mtime for f in (gitdir / "index", gitdir / "HEAD", gitdir / "logs" / "HEAD") if f.is_file()]
    stamps.append(path.stat().st_mtime)
    return (time.time() - max(stamps)) / 60


def why_keep(repo, wt, procs, slots):
    """Return (reason to keep, clean autocrlf setting). Reason None means remove."""
    path = Path(wt["worktree"]).resolve()
    if "locked" in wt:
        return "locked", None
    if "prunable" in wt or not path.is_dir():
        return "folder is missing", None
    if "branch" not in wt:
        return "detached head", None
    branch = wt["branch"].removeprefix("refs/heads/")
    if branch in ("main", "master"):
        return "default branch", None
    if not inside(path, PROJECTS):
        return "outside the Projects folder", None
    if any(path == PROJECTS / r or inside(PROJECTS / r / ".work" / "3d-library", path) for r in REPOS):
        return "repository root or 3d library", None
    idle = idle_minutes(path)
    if idle < IDLE_MIN:
        return f"changed {idle:.0f} min ago", None
    crlf = "false"
    status = git(path, "status", "--porcelain", "--untracked-files=all", crlf=crlf)
    if status.returncode == 0 and status.stdout.strip():
        crlf = "true"
        status = git(path, "status", "--porcelain", "--untracked-files=all", crlf=crlf)
    if status.returncode != 0 or status.stdout.strip():
        return "uncommitted or untracked files", None
    by_pr = wt["HEAD"] in merged_heads(repo, branch)
    by_main = (not by_pr) and in_default(repo, wt["HEAD"]) and old_commit(repo, wt["HEAD"]) and idle >= ANCESTOR_IDLE_MIN
    if not (by_pr or by_main):
        return "branch tip is not the head of a merged pull request or part of the default branch", None
    name = path.name.lower()
    if path.as_posix().lower() in procs or name in slots:
        return "a process or slot names it", None
    named = RESUME_TEXT or resume_text()
    if name in named or f"/{branch.lower()}" in named or f" {branch.lower()}" in named or f"`{branch.lower()}`" in named:
        return "a RESUME or state file changed today names it", None
    link = find_link(path, allowed=LINK_OK)
    if link:
        return f"junction or symlink inside: {Path(link).relative_to(path).as_posix()}", None
    blocker = ignored_blocker(path)
    if blocker:
        return blocker, None
    return None, crlf


def in_use(path):
    probe = path.with_name(path.name + ".gc-probe")
    if probe.exists():
        return True
    try:
        os.rename(path, probe)
    except OSError:
        return True
    os.rename(probe, path)
    return False


def remove(repo, wt, crlf):
    path = Path(wt["worktree"]).resolve()
    branch = wt["branch"].removeprefix("refs/heads/")
    if DRY:
        log(f"would remove {path} and branch {branch} at {wt['HEAD']}")
        return False
    if in_use(path):
        listed.append(f"{repo.name} | {branch} | {path.name} | kept: a process works inside it")
        return False
    for gone in unlink_allowed(path, LINK_OK):
        log(f"unlinked {gone} (only the link, not its target)")
    r = git(repo, "worktree", "remove", str(path), crlf=crlf)
    if r.returncode != 0:
        log(f"FAILED to remove {path}: {r.stderr.strip()[:300]}")
        return False
    log(f"removed worktree {path}")
    if git(repo, "rev-parse", f"refs/heads/{branch}").stdout.strip() == wt["HEAD"]:
        d = git(repo, "update-ref", "-d", f"refs/heads/{branch}", wt["HEAD"])
        log(f"deleted branch {branch} of {repo.name} at {wt['HEAD']}" if d.returncode == 0 else f"FAILED branch {branch}: {d.stderr.strip()[:200]}")
    return True


def prune_cargo(repo, procs, slots):
    """CLAUDE.md rule: entries of debug deps, build and incremental older than two hours, and target/release when its
    newest change is that old, in target and engine/target. Not while anything builds."""
    if os.name == "nt":
        names = run(["powershell", "-NoProfile", "-Command", "(Get-Process cargo,rustc -ErrorAction SilentlyContinue).Count"]).stdout.strip()
    else:
        names = "1" if run(["pgrep", "-x", "cargo|rustc"]).stdout.strip() else ""
    if not os.environ.get("CLEANUP_ASSUME_IDLE") and (names not in ("", "0") or "cargo" in slots or "rust" in slots):
        log(f"cargo cache of {repo.name} left alone: a build runs")
        return
    cut, count, size = time.time() - 7200, 0, 0

    def weight(e):
        return e.stat().st_size if e.is_file() else sum(f.stat().st_size for f in e.rglob("*") if f.is_file())

    for rel in ("target", "engine/target"):
        target = (repo / rel).resolve()
        if not target.is_dir() or is_link(repo / rel) or not inside(target, repo.resolve()):
            continue
        for sub in ("deps", "build", "incremental"):
            folder = target / "debug" / sub
            if not folder.is_dir():
                continue
            for e in folder.iterdir():
                if is_link(e) or e.stat().st_mtime >= cut or not inside(e.resolve(), target):
                    continue
                bytes_ = weight(e)
                if DRY:
                    count, size = count + 1, size + bytes_
                    continue
                try:
                    e.unlink() if e.is_file() else shutil.rmtree(e)
                except OSError:
                    continue
                count, size = count + 1, size + bytes_
        release = target / "release"
        if release.is_dir() and not is_link(release) and inside(release.resolve(), target):
            newest = max((f.stat().st_mtime for f in release.rglob("*") if f.is_file()), default=0)
            if newest < cut:
                bytes_ = weight(release)
                if DRY:
                    count, size = count + 1, size + bytes_
                    continue
                try:
                    shutil.rmtree(release)
                    count, size = count + 1, size + bytes_
                except OSError:
                    pass
    log(f"cargo cache of {repo.name}: {count} old entries, {size / 1e9:.1f} GB")


BUILD_FOLDERS = ("target", "engine/target", "node_modules", "web/node_modules")


def tree_bytes(folder, limit_s=240):
    """Size of a folder in bytes without following links. Gives up after limit_s and returns what it has counted."""
    total, stop = 0, time.time() + limit_s
    stack = [str(folder)]
    while stack and time.time() < stop:
        try:
            with os.scandir(stack.pop()) as it:
                for e in it:
                    try:
                        if e.is_symlink():
                            continue
                        if e.is_dir(follow_symlinks=False):
                            stack.append(e.path)
                        else:
                            total += e.stat(follow_symlinks=False).st_size
                    except OSError:
                        continue
        except OSError:
            continue
    return total


def prune_builds(repo, wt, procs, slots):
    """Delete the build folders (target, node_modules) of a worktree whose branch tip is a merged pull request head.

    Same tests as removing the worktree, except that ignored files do not matter. The worktree itself stays.
    A build that runs elsewhere does not matter: a merged, clean, idle worktree that no process names has no build of its
    own, and a folder with an open file in it fails the rename probe in_use() and is left."""
    path = Path(wt["worktree"]).resolve()
    if "locked" in wt or "branch" not in wt or not path.is_dir() or not inside(path, PROJECTS):
        return
    branch = wt["branch"].removeprefix("refs/heads/")
    if branch in ("main", "master") or idle_minutes(path) < IDLE_MIN:
        return
    if path.as_posix().lower() in procs or path.name.lower() in slots:
        return
    status = git(path, "status", "--porcelain", "--untracked-files=all")
    if status.returncode != 0 or status.stdout.strip() or wt["HEAD"] not in merged_heads(repo, branch):
        return
    for sub in BUILD_FOLDERS:
        folder = path / sub
        if not folder.is_dir() or is_link(folder) or not inside(folder.resolve(), path) or in_use(folder):
            continue
        size = tree_bytes(folder)
        if DRY:
            log(f"would delete {folder} ({size / 1e9:.1f} GB)")
            continue
        try:
            shutil.rmtree(folder)
            log(f"deleted build folder {folder} ({size / 1e9:.1f} GB) of merged branch {branch}")
        except OSError as err:
            log(f"FAILED build folder {folder}: {str(err)[:200]}")


def snapshot(repo, trees):
    """Sizes of the build folders of one repository, for the growth report."""
    sizes = {}
    for t in trees:
        base = Path(t["worktree"])
        for sub in BUILD_FOLDERS:
            folder = base / sub
            if folder.is_dir() and not is_link(folder):
                sizes[folder.as_posix()] = tree_bytes(folder, 40)
    return sizes


def write_growth(sizes):
    """Compare with the last snapshot and write growth.txt: biggest growth first, then biggest folders."""
    prev_file = STATE / "sizes.json"
    prev = json.loads(prev_file.read_text(encoding="utf-8")) if prev_file.is_file() else {}
    prev_file.write_text(json.dumps(sizes), encoding="utf-8")
    growth = sorted(((sizes[k] - prev.get(k, 0), k) for k in sizes), reverse=True)
    biggest = sorted(((v, k) for k, v in sizes.items()), reverse=True)
    lines = [f"{datetime.datetime.now():%F %T}"]
    lines += [f"grew {g / 1e9:+.1f} GB since the last snapshot: {k}" for g, k in growth[:3] if g > 0]
    lines += [f"largest {v / 1e9:.1f} GB: {k}" for v, k in biggest[:3]]
    (STATE / "growth.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


def sweep_branches(repo, only=None, logfile=None):
    """Delete local and remote branches whose pull request merged at their exact tip. `only` limits the names.

    Kept: the default branch, a branch a worktree has checked out, the head or base of an open pull request, anything
    named for ZIN, a pull request from a fork, one merged under an hour ago, and any tip that differs from the PR head.
    A delete is logged with the PR number and tip, so the branch can be restored."""
    fake = os.environ.get("CLEANUP_PR_JSON")
    remote = {}
    ls = git(repo, "ls-remote", "--heads", "origin")
    if ls.returncode != 0:
        raise RuntimeError("ls-remote failed: " + ls.stderr.strip()[:200])
    for line in ls.stdout.splitlines():
        sha, ref = line.split("\t")
        remote[ref.removeprefix("refs/heads/")] = sha
    refs = git(repo, "for-each-ref", "--format=%(refname:short)%09%(objectname)", "refs/heads").stdout
    local = dict(line.split("\t") for line in refs.splitlines())
    names = set(remote) | set(local)
    if only is not None:
        names &= only
    used = {t["branch"].removeprefix("refs/heads/") for t in worktrees(repo) if "branch" in t}
    default = git(repo, "symbolic-ref", "--short", "refs/remotes/origin/HEAD").stdout.strip().removeprefix("origin/")
    keep = used | {default, "main", "master", "gh-pages"}
    merged = {}
    if fake:
        merged = {b: [{"number": 0, "headRefOid": h}] for b, h in json.loads(Path(fake).read_text(encoding="utf-8")).items()}
    else:
        name = slug(repo)
        for pr in gh_json(["pr", "list", "--repo", name, "--state", "open", "--json", "headRefName,baseRefName", "--limit", "200"]):
            keep |= {pr["headRefName"], pr["baseRefName"]}
        cut = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(hours=1)
        fields = "number,headRefName,headRefOid,isCrossRepository,mergedAt"
        for pr in gh_json(["pr", "list", "--repo", name, "--state", "merged", "--json", fields, "--limit", "2000"]):
            if not pr["isCrossRepository"] and datetime.datetime.fromisoformat(pr["mergedAt"].replace("Z", "+00:00")) < cut:
                merged.setdefault(pr["headRefName"], []).append(pr)
    count = {"local": 0, "remote": 0}
    remote_keep = set()
    for branch in sorted(names - keep):
        if "zin" in branch.lower():
            continue
        heads = {p["headRefOid"]: p["number"] for p in merged.get(branch, [])}
        sides = [(side, tips[branch]) for side, tips in (("remote", remote), ("local", local)) if tips.get(branch) in heads]
        if not sides and branch in local and branch not in remote_keep and in_default(repo, local[branch]) and old_commit(repo, local[branch]):
            sides = [("local", local[branch])]
            heads = {local[branch]: "in main"}
        for side, sha in sides:
            number = heads[sha]
            if DRY:
                count[side] += 1
                log(f"would delete {side} branch | {repo.name} | {branch} | PR #{number} | {sha}", logfile)
                continue
            if not fake and number != "in main":
                now = gh_json(["pr", "view", str(number), "--repo", slug(repo), "--json", "state,headRefOid"])
                if now["state"] != "MERGED" or now["headRefOid"] != sha:
                    continue
            if side == "remote":
                seen = git(repo, "ls-remote", "--heads", "origin", f"refs/heads/{branch}").stdout.split()
                if not seen or seen[0] != sha:
                    continue
                r = git(repo, "push", "origin", "--delete", f"refs/heads/{branch}")
            else:
                r = git(repo, "update-ref", "-d", f"refs/heads/{branch}", sha)
            if r.returncode != 0:
                log(f"FAILED {side} branch | {repo.name} | {branch} | {r.stderr.strip()[:200]}", logfile)
                continue
            count[side] += 1
            log(f"deleted {side} branch | {repo.name} | {branch} | PR #{number} | {sha}", logfile)
    return count


def stale_names(path):
    """The merged-at-tip names in org-lead's STALE.md, per repository folder."""
    import re
    folders = {"kit": "agentic-hoi4-modding", "agent-tools": "hoi4-agent-tools", "imagegen": "hoi4-imagegen-mcp",
               "factory": "hoi4-factory", "setup": "hoi4-mod-setup", "live-tools": "hoi4-live-tools"}
    text = Path(path).read_text(encoding="utf-8").split("## Merged at the tip", 1)[1]
    out = {}
    for line in text.splitlines():
        m = re.match(r"- ([a-z-]+) \((\d+), owner [^)]*\): (.*)", line)
        if m:
            names = set(re.findall(r"`([^`]+)`", m.group(3)))
            print(m.group(1), "listed", len(names), "of", m.group(2))
            out[folders[m.group(1)]] = names
    return out


def list_stale(repo, trees):
    if os.environ.get("CLEANUP_PR_JSON"):
        return
    name = slug(repo)
    now = time.time()
    where = {t["branch"].removeprefix("refs/heads/"): Path(t["worktree"]).name for t in trees if "branch" in t}
    open_prs = gh_json(["pr", "list", "--repo", name, "--state", "open", "--json", "number,headRefName,createdAt,title", "--limit", "100"])
    for p in open_prs:
        age = now - datetime.datetime.fromisoformat(p["createdAt"].replace("Z", "+00:00")).timestamp()
        if age > OLD_S:
            listed.append(f"{repo.name} | {p['headRefName']} | {where.get(p['headRefName'], '-')} | open PR #{p['number']}, {age / 86400:.0f} days: {p['title'][:80]}")
    merged = {p["headRefOid"] for p in gh_json(["pr", "list", "--repo", name, "--state", "merged", "--json", "headRefOid", "--limit", "500"])}
    refs = git(repo, "for-each-ref", "--no-merged=origin/HEAD", "--format=%(refname:short)%09%(objectname)%09%(committerdate:unix)", "refs/heads")
    if refs.returncode != 0:
        listed.append(f"{repo.name} | - | - | unmerged branches could not be listed")
        return
    for line in refs.stdout.splitlines():
        branch, sha, stamp = line.split("\t")
        if sha not in merged and now - int(stamp) > OLD_S:
            listed.append(f"{repo.name} | {branch} | {where.get(branch, '-')} | unmerged branch, last commit {(now - int(stamp)) / 86400:.0f} days ago")


def main():
    if "--stale" in sys.argv:  # one-off: only the names listed in the given record
        logfile = "cleanup-2026-12-10.log"
        total = {"local": 0, "remote": 0}
        for repo_name, names in stale_names(sys.argv[sys.argv.index("--stale") + 1]).items():
            done = sweep_branches(PROJECTS / repo_name, names, logfile)
            print(repo_name, done)
            total = {k: total[k] + done[k] for k in total}
        print("total", total)
        return
    procs, slots = process_lines(), slot_text()
    sizes = {}
    if not DRY:  # first, so that a slow GitHub later cannot stop the growth report
        deadline = time.time() + 300
        for name in REPOS:
            repo = PROJECTS / name
            if (repo / ".git").is_dir() and time.time() < deadline:
                sizes.update(snapshot(repo, worktrees(repo)))
        if sizes:
            write_growth(sizes)
    for name in REPOS:
        repo = PROJECTS / name
        if not (repo / ".git").is_dir():
            continue
        try:
            trees = worktrees(repo)
            removed = False
            for wt in trees[1:]:
                label = f"{repo.name} | {wt.get('branch', '-').removeprefix('refs/heads/')} | {Path(wt['worktree']).name}"
                try:
                    reason, crlf = why_keep(repo, wt, procs, slots)
                    if reason:
                        listed.append(f"{label} | kept: {reason}")
                        prune_builds(repo, wt, procs, slots)
                    else:
                        removed = remove(repo, wt, crlf) or removed
                except Exception as err:  # one bad worktree never stops the rest
                    listed.append(f"{label} | kept: check failed: {err}")
            prune_cargo(repo, procs, slots)
            sweep_branches(repo)
            list_stale(repo, trees)
        except Exception as err:
            log(f"FAILED {name}: {err}")
    head = f"# repository | branch | worktree | why it is still here ({datetime.datetime.now():%F %T})\n"
    with open(STATE / "cleanup-list.txt", "w", encoding="utf-8", newline="\n") as f:
        f.write(head + "".join(x + "\n" for x in listed))


if __name__ == "__main__":
    # one run at a time: two sweeps at once reported each other's deletes as failures (10 Dec)
    lock = STATE / "cleanup.lock"
    if lock.is_dir() and time.time() - lock.stat().st_mtime > 3600:
        lock.rmdir()
    try:
        lock.mkdir()
    except FileExistsError:
        sys.exit("another cleanup runs")
    try:
        main()
    finally:
        lock.rmdir()

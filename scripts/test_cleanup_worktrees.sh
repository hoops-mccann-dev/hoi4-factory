#!/bin/sh
# Stand-in repositories for scripts/cleanup_worktrees.py (Windows and macOS): merged, dirty, unmerged, locked, in-use, extra-commit and fast-forwarded worktrees. Only the merged ones may go.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
base=$(mktemp -d "${TMPDIR:-/tmp}/cleanup-test.XXXXXX") || exit 1
trap 'case "$base" in */cleanup-test.*) rm -rf "$base" ;; esac' EXIT
win() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf "%s" "$1"; fi; }
base=$(CDPATH= cd -- "$base" && pwd -P)
g() { git -c core.autocrlf=false -c user.name=t -c user.email=t@example.invalid "$@"; }
g init -q -b main "$base/repo"
g -C "$base/repo" commit -q --allow-empty -m start
for n in merged dirty unmerged locked mbuild ff extra inuse nmlink; do
  g -C "$base/repo" worktree add -q -b "br-$n" "$base/wt-$n" main
  echo "$n" > "$base/wt-$n/$n.txt"
  g -C "$base/wt-$n" add "$n.txt"
  g -C "$base/wt-$n" commit -q -m "$n"
done
sha() { g -C "$base/repo" rev-parse "br-$1"; }
g init -q --bare "$base/origin.git"
g -C "$base/repo" remote add origin "$base/origin.git"
g -C "$base/repo" push -q origin main br-nmlink br-ff br-extra br-inuse br-merged br-dirty br-unmerged br-locked br-mbuild 2>/dev/null
mkdir -p "$base/nmtarget" && echo keep > "$base/nmtarget/keep.txt"
case "$(uname -s)" in MINGW*|MSYS*) MSYS_NO_PATHCONV=1 cmd /c mklink /J "$(cygpath -w "$base/wt-nmlink/node_modules")" "$(cygpath -w "$base/nmtarget")" >/dev/null ;; *) ln -s "$base/nmtarget" "$base/wt-nmlink/node_modules" ;; esac
g -C "$base/repo" merge -q --no-edit br-ff && g -C "$base/repo" push -q origin main 2>/dev/null
g -C "$base/repo" symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/main
printf '{"br-merged":"%s","br-dirty":"%s","br-locked":"%s","br-mbuild":"%s","br-extra":"%s","br-inuse":"%s","br-nmlink":"%s"}' "$(sha merged)" "$(sha dirty)" "$(sha locked)" "$(sha mbuild)" "$(sha extra)" "$(sha inuse)" "$(sha nmlink)" > "$base/prs.json"
echo later > "$base/wt-extra/later.txt"; g -C "$base/wt-extra" add later.txt; g -C "$base/wt-extra" commit -q -m later
sh -c 'sleep 90; :' "$(win "$base")/wt-inuse" & busy=$!
echo more > "$base/wt-dirty/untracked.txt"
for n in dirty unmerged mbuild; do mkdir -p "$base/wt-$n/target"; echo x > "$base/wt-$n/target/x.bin"; done
echo scratch > "$base/wt-mbuild/scratch.dat"; mkdir -p "$base/repo/.git/info"; echo scratch.dat >> "$base/repo/.git/info/exclude"; echo target/ >> "$base/repo/.git/info/exclude"; echo node_modules >> "$base/repo/.git/info/exclude"
g -C "$base/repo" worktree lock "$base/wt-locked"
export CLEANUP_PROJECTS="$(win "$base")" CLEANUP_REPOS=repo CLEANUP_PR_JSON="$(win "$base/prs.json")"
export CLEANUP_ANCESTOR_IDLE_MIN=0 CLEANUP_ANCESTOR_AGE_S=0 CLEANUP_ASSUME_IDLE=1
export CLEANUP_STATE="$(win "$base")" CLEANUP_IDLE_MIN=0
mkdir -p "$base/repo/engine/target/debug/deps" "$base/repo/target/release"
echo x > "$base/repo/engine/target/debug/deps/old.bin"; echo x > "$base/repo/engine/target/debug/deps/fresh.bin"; echo x > "$base/repo/target/release/app.bin"
touch -d '2026-01-01 00:00' "$base/repo/engine/target/debug/deps/old.bin" "$base/repo/target/release/app.bin"
fail=0
check() { if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi; }
sh "$here/py.sh" "$here/cleanup_worktrees.py" --dry-run
check "dry run keeps old cargo entries" '[ -e "$base/repo/engine/target/debug/deps/old.bin" ]'
check "the test link exists before the run" '[ -f "$base/wt-nmlink/node_modules/keep.txt" ]'
check "dry run removes nothing" '[ -d "$base/wt-merged" ]'
sh "$here/py.sh" "$here/cleanup_worktrees.py"
check "merged and clean is removed" '[ ! -d "$base/wt-merged" ]'
check "its branch is deleted" '! g -C "$base/repo" rev-parse -q --verify br-merged >/dev/null'
check "dirty stays" '[ -f "$base/wt-dirty/untracked.txt" ]'
check "unmerged stays" '[ -d "$base/wt-unmerged" ]'
check "locked stays" '[ -d "$base/wt-locked" ]'
check "merged remote branch is deleted" '! g -C "$base/origin.git" rev-parse -q --verify br-merged >/dev/null'
check "unmerged remote branch stays" 'g -C "$base/origin.git" rev-parse -q --verify br-unmerged >/dev/null'
check "checked-out remote branch stays" 'g -C "$base/origin.git" rev-parse -q --verify br-dirty >/dev/null'
check "merged worktree with ignored scratch stays" '[ -f "$base/wt-mbuild/scratch.dat" ]'
check "its target folder is deleted" '[ ! -d "$base/wt-mbuild/target" ]'
check "dirty keeps its target" '[ -d "$base/wt-dirty/target" ]'
check "unmerged keeps its target" '[ -d "$base/wt-unmerged/target" ]'
check "old cargo entry of engine/target is pruned" '[ ! -e "$base/repo/engine/target/debug/deps/old.bin" ]'
check "fresh cargo entry stays" '[ -e "$base/repo/engine/target/debug/deps/fresh.bin" ]'
check "old target/release is removed" '[ ! -d "$base/repo/target/release" ]'
check "growth report is written" '[ -s "$base/growth.txt" ]'
check "in default branch, no PR: removed" '[ ! -d "$base/wt-ff" ]'
check "in default branch: local branch deleted" '! g -C "$base/repo" rev-parse -q --verify br-ff >/dev/null'
check "extra commit after the merge stays" '[ -f "$base/wt-extra/later.txt" ] && g -C "$base/repo" rev-parse -q --verify br-extra >/dev/null'
check "worktree a process works in stays" '[ -d "$base/wt-inuse" ] && g -C "$base/repo" rev-parse -q --verify br-inuse >/dev/null'
check "worktree with only a node_modules link is removed" '[ ! -d "$base/wt-nmlink" ]'
check "the link target is untouched" '[ -f "$base/nmtarget/keep.txt" ]'
kill $busy 2>/dev/null
cat "$base/cleanup.log"; cat "$base/cleanup-list.txt"
exit $fail

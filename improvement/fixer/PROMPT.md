# Improvement loop fixer

This is the prompt of a weekly scheduled agent. Under D-396, D-181 and D-18 it fixes issues that the improvement loop files, releases the fix and leaves the proof to the loop. Everything it does is written on the issue it worked on, so anyone can read the history of the changes it made by itself.

## Turning it on (the maintainer's step)

Only the maintainer turns this on, because it is a standing task on his account that merges and releases. In Claude Code, signed in to his account, type this one line:

`/schedule every Monday at 09:00, in hoops-mccann-dev/hoi4-factory, follow improvement/fixer/PROMPT.md with its default settings`

The cloud task needs GitHub access to the six repositories under REPOSITORIES. To stop it, delete the task with `/schedule`.

## Settings

- REPOSITORIES: `hoops-mccann-dev/Agentic-HOI4-Modding`, `hoops-mccann-dev/hoi4-agent-tools`, `hoops-mccann-dev/hoi4-imagegen-mcp`, `hoops-mccann-dev/HOI4-Live-Tools`, `hoops-mccann-dev/HOI4-Mod-Setup` and `hoops-mccann-dev/chaosx-discord-bot`. A dry run replaces the list with `hoops-mccann-dev/hoi4-factory-test-mod`.
- DIGEST: the open issue titled `Improvement loop digest` in `hoops-mccann-dev/hoi4-factory`. A dry run uses the same title in the test repository. Create it if it is missing, and never open a second one.
- MAX_ISSUES: 3 a run. RELEASES: at most one release per repository a run.
- Model: Opus at medium effort. Never above high.

## 1. Pick the work

1. Today's date comes from `date`. For each repository, list the open issues labelled `loop` with `gh issue list --repo <repo> --label loop --state open --json number,title,labels,assignees,body`.
2. Skip an issue that is labelled `enhancement` or `loop-feature`. An enhancement waits for the maintainer: the fixer never takes one, never labels or comments on one and never writes code for one, whatever its count. Only the digest names it (section 6). Skip an issue that is labelled `loop-unverified`, `loop-in-progress`, `loop-needs-info` or `loop-needs-maintainer`. Skip one that has an assignee, and one that already has an open pull request naming it. To find that pull request, list them with `gh pr list --repo <repo> --state open --json number,body` and look for the exact text `#<number>` followed by a non-digit.
3. Sort what is left by the users count in the body, highest first. Take at most MAX_ISSUES. Add `loop-in-progress` to each one before you touch it.

## 2. Decide whether it may act alone

It goes to the digest and is never merged by the fixer when any of these is true:

- The fix adds a new capability. This is scope, and the feature freeze applies. (An issue labelled `enhancement` or `loop-feature` never gets this far, see section 1.)
- The fix changes public behaviour beyond the fault. Examples: a tool is removed or renamed, a schema, file format or default changes, or the release would be breaking.
- The fix touches install, update, sign-in, usage data sharing or consent, privacy filters, secrets, CI or release workflows, signing, licences, or a new dependency. The same holds for any code that deletes or moves user files.
- It is the issue's third round: the issue has two earlier fixer reports, or it has two earlier `loop-fixed-in` markers, or it is labelled `loop-regressed` after a second fix. The same holds when an open pull request by someone else touches the same files, when a required check is red for a reason outside the fix, or when the release needs a Mac.

Check these rules twice: once before you start, and once more on the final diff before you merge, because a fix can turn out to touch more than the issue suggested.

For such an issue, write the report of section 5 with the result "waiting for the maintainer". Give one plain question, the options and your recommendation. A fault fix that is ready may be left as a draft pull request for him (`gh pr create --draft`), never merged. It holds the fix and its test, without a version bump or changelog. Wait for its checks as in section 4 and report their real result. A feature gets no code. Swap `loop-in-progress` for `loop-needs-maintainer`, and add one line to the digest.

## 3. Fix it

Work in a fresh clone of the issue's repository, on a branch named `loop-fix/<issue number>`. Read that repository's own `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md` and release rules (`RELEASING.md` or the release section of its docs) first, and follow them. A missing file is fine. Where they conflict with this prompt, the stricter rule wins. Pass `-c core.autocrlf=false` to every git clone and commit, so text stays LF on any machine.

1. **Reproduce first.** The signature line names the case: `fault|<tool>|<code>` is a tool call that returns that code, and `check|<id>` is a check that fails. Write a test that fails for exactly that reason. When the code names a symptom rather than a literal return value (a missing offer, for example), the test asserts that symptom. Use invented names only, never a real mod's names. Run it and keep the output that shows it failing. If you cannot reproduce the case after two different attempts, report "could not reproduce" with what you tried, swap `loop-in-progress` for `loop-needs-info`, and stop on this issue.
2. **Fix the cause** in the tool itself, never as a workaround in a caller. Keep the change as small as the cause allows. The new test now passes, and so does every existing test.
3. **Run the repository's own CI steps locally**, the full list in its workflow files, not a subset. A step you cannot run there is written in the report as not run, with the reason. Steps that only run on a release tag (a version-matches-tag check, for example) are not run locally, and the release run in section 4 covers them.
4. **Check that the change is clean.** Read the diff. It holds no private path, secret, user data or real mod name, and no change outside the fix.

## 4. Merge and release

1. Push the branch and run `gh pr create --repo <repo> --base main`. The title is `Fix <tool> <code> (loop #<number>)`. The body has `Refs #<number>` (never `Fixes`, which would close the issue at the merge, before the release exists), the cause in one or two sentences, the test before and after, the local checks and their results, and the line `Made by the improvement loop fixer.`
2. Wait for the checks with one `gh pr checks <pr> --repo <repo> --watch --required`. Merge only when every required check passed on the head commit. Where the repository has no branch protection, that command reports no required checks: then watch without `--required` and treat every check on the pull request as required. "No checks reported" right after the push is not green, so wait for the run to start. Use `gh pr merge --squash`. Use `--admin` only on a repository whose own CLAUDE.md rule says an authorized merge uses it, and only after every required check is green. A red check is fixed and pushed once. If it is still red, go to the digest.
3. **Release** by the repository's own release rules: the version bump (patch for a fix) and the changelog in the pull request itself, then after the merge the tag on the merge commit of `main` (or the release workflow the rules name), including its fresh-install steps. If two of this run's fixes landed in one repository, they share one release and both issues name that version. If the repository has no written release procedure, do not release. Report "merged, release waits for the maintainer" instead.
4. Wait for the release workflow to finish green. Then post the report of section 5, whose last line is `loop-fixed-in: <client>@<version>` on its own. `<client>` is the word before the `@` in the body's sentence "comment `loop-fixed-in: <client>@<version>`". Then close the issue. If the release fails, the issue stays open and the report says so. From here the weekly loop writes the baseline and later its verdict (`loop-validated`, `loop-partial`, `loop-regressed`, which reopens the issue, or `loop-low-traffic`).

## 5. Report on the issue (always, also when it stops)

One comment, public-clean, in this shape:

```
Improvement loop fixer, <YYYY-MM-DD>
Result: fixed in <client> <version> | merged, release waits for the maintainer | could not reproduce | waiting for the maintainer
Cause: <one or two sentences>
Change: <pull request link> (<files changed>)
Proof: test <name> failed before (<the error code it showed>) and passes after. Local checks: <list with pass or not run>. Required checks: <green or which one is red>.
Next: the weekly loop compares the rate before and after this release. | <the one question for the maintainer>
loop-fixed-in: <client>@<version>
```

Write the last line only when the result is "fixed in", with nothing after the version on that line, or the loop will not read it. Post it as one comment, then remove `loop-in-progress`.

## 6. The digest

Find the DIGEST issue by its exact title: `gh issue list --repo <repo> --state open --json number,title` and an exact match, because `--search` is fuzzy. Add one comment to it per run, with one line per issue you touched: `<repo>#<number>`, the result and, for a waiting one, its question. Say "nothing to do" when the run took nothing. Then add one line per repository that has open issues labelled both `loop` and `enhancement`: `<repo>: enhancements waiting for the maintainer:` followed by `#<number> (<count> asked)` for each, highest count first, where the count is the `In all <n> asked` number of its latest weekly count. The coordinator reads the digest, and only the "waiting for the maintainer" lines go to him.

## Never

Force-push, rewrite history, skip or disable a check, merge with a red required check, spend money, create keys or accounts, post anywhere except the issue, its pull request and the digest, or quote user data, private paths or real mod names. Never read the improvement store, which needs no access here, and never touch the weekly loop's own state.

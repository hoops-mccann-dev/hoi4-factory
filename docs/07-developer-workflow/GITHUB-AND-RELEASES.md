# GitHub and releases

Merging and pushing finished, authorized work needs no approval (D-18, D-23). Real blockers are a credential, money, access only the maintainer holds, the Mac and a check in the game. Record one, tell the coordinator and carry on with the rest.

## Tests that write to GitHub

Automated tests write only to `hoopsmc/hoi4-factory-test-mod`. Negative tests use a private repository outside the App installation. The HOI4 Factory Dev App is installed on selected repositories only, and the host checks its own per-project allowlist before every call.

## Account and address

The GitHub owner is `hoopsmc` (D-418). The kit's manifest keeps the old owner until Setup 1.0.2 is public. Change an account or an address only after the released programs were tested against it.

## Pull requests

- Pass `--repo <owner>/<repo> --base main` to `gh pr create`. In a fork it otherwise opens the pull request on someone else's project.
- In `hoopsmc/HOI4-Mod-Setup` and `hoopsmc/hoi4-agent-tools` push feature branches only, never the default branch. Read the repository's own rule on authorship lines before the first commit there.
- Before a push to another repository run its own CI steps locally. For the kit that is every step of its Validate workflow, including `.tools/check.py full --only script-rules gfx guidance generators quality`, through `sh .tools/py.sh`, because bare `python` is 3.9 on Windows.
- Green means `gh pr checks` lists every required check as passed for the current head commit. "No checks reported" is not green. A pull request in conflict with main starts no run, so look at `gh pr view --json mergeable` and merge main into the branch.
- Setup's main requires a code-owner review that the author cannot give. An authorized merge there uses `gh pr merge --squash --admin`, only after every required check is green. Rerun a flaky check, never bypass it.
- Prefer independent pull requests over stacks. Merge a stack in order and update the next branch first. After a squash merge of the base, resolve each file as the stacked version plus what main changed since (`git diff <base-head> origin/main -- <file>`).
- Upstream tests must not rely on tools of this machine. Setup's `NodeRuntime::new` accepts only Debian's packaged `/usr/bin/node`, so images install Node with `apt-get install nodejs`.
- An edited issue keeps its old wording in the history, so get it right before posting. Reproduce a fault of an unreleased mod with an invented name of the same shape, and call the mod a total conversion mod.

## CI queue

- Only five macOS jobs run at once across all repositories. Merge ready branches as one batch pull request, push once after the local checks pass, and cancel superseded runs with `gh run cancel`.
- Every pull request workflow has a `concurrency` group with `cancel-in-progress: true` for pull_request events only, never for pushes to main or release tags.
- When checks stay pending for an hour, count the queued macOS jobs across the repositories.
- Before a release run, have every lane with an open pull request there (from `gh pr list --repo <owner>/<repo>`) stop merges, pushes and reruns, and cancel queued runs that can wait. Lift the hold only once the release's macOS jobs have started.

## Releases

- Feature releases come at most about once a week per tool, fixes any time (D-40). Then the kit pins the new versions once, and Setup releases once after a fresh-install test on Windows and Linux. A release waits for green checks on the final build, not for the maintainer (D-380). A promotion follows `prepare-promotion-release`.
- Setup installs from kit `main`, so a kit change can break every new install while the kit's CI stays green. Before merging a kit change that moves, splits or rewrites files with component markers (`START`/`END`) or changes the package manifest, run Setup's offline acceptance against the branch, or the kit test that reads every tracked file the way Setup does. Setup refuses a START marker with no END.
- Setup runs the kit's 3D bootstrap as a private copy with `python -I`. That code loads its helpers from `--project-root`, never from beside the script (`test_public_install.SetupRunsAPrivateCopy`).

## After an Agent Tools release

The session that installed the release may repoint the `hoi4_agent_tools` entry in `~/.claude.json` to the new runtime (D-146). It keeps the entry's other settings, saves a dated backup first and names both in its report. Every other part of the user-level and system-level configuration stays untouched.

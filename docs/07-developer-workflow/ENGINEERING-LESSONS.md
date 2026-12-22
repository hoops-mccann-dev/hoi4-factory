# Engineering lessons behind the CLAUDE.md rules

[CLAUDE.md](../../CLAUDE.md), the pages in its table and the skills keep each rule as a short line (D-42). "CLAUDE.md rule" below means a rule in any of them. This file keeps the incident or measurement that produced a rule, with its date, so the reason can still be found. It holds no rules of its own. If a story here and a rule there ever disagree, the rule wins and this file is fixed.

When a new lesson adds a rule, put the rule in the skill or page of that work and the story here.

## Execution and safety

### ZIN loaded in a game check

CLAUDE.md rule: before asking for an in-game check that loads another project's mod, read that mod's own CLAUDE.md or AGENTS.md. ZIN forbids launching or capturing the game with ZIN loaded, and one check loaded it anyway because its rules were not read first.

## Working environment

### CRLF blobs from a worktree checked out under `core.autocrlf=true` (Chaos Redux #4)

CLAUDE.md rule: pass `-c core.autocrlf=false` to the checkout and worktree commands as well as the commit, and never use `commit -a` in another repository. A worktree checked out under the system setting has CRLF working copies. A later `git -c core.autocrlf=false commit -a` then stages every one of them as CRLF blobs wherever no `.gitattributes` rule normalises the path. Chaos Redux #4 rewrote 119 files that way.

### Platform-sensitive host tests

CLAUDE.md rule: run workspace tests on the other machine, or on Linux, before trusting a platform-sensitive change. Git follows a repository's `include.path` while discovering it, which is why untrusted configuration is read without discovery (`GitRepo::config_findings`). `/etc/passwd` exists on macOS and Linux but not on Windows, so an upload test passed only on Windows.

### Disk space on the Windows machine (2026-11-02 to 2026-11-05)

CLAUDE.md rules: clean up before reporting done, and keep build copies and probe output small. Between 2026-11-02 and 2026-11-05 free space on C: fell from 165 GB to 7 GB. A Linux copy of the game and Steam took 45 GB in Ubuntu, the Docker build cache grew to 17 GB, a crashing packaged Electron test left 8.7 GB of dumps in `%TEMP%\wsl-crashes`, and finished worktrees left Rust build copies behind. Space freed inside WSL or Docker returns to C: only after the maintainer compacts `ext4.vhdx` or `docker_data.vhdx`.

### A broad process match stopped other sessions' jobs (2026-11-06)

CLAUDE.md rule: stop only processes you started, matched by PID or your own session folder, never by a broad command-line pattern. On 2026-11-06 a match on "scratchpad" stopped two other sessions' background Blender jobs.

### Python REPL loop filled the disk (2026-11-06)

CLAUDE.md rule: never start Python without a script, `-c` or `-m`, above all in a background task. Python 3.13's REPL started without a console prints the same `_pyrepl` traceback in a loop. On 2026-11-06 one background task wrote a 50 GB output file under `%TEMP%\claude` and left C: with 2 GB. `scripts/py.sh` refuses to run with no arguments and sets `PYTHON_BASIC_REPL=1`.

### Git over HTTP after a `401` (S02)

CLAUDE.md rule: tests that only need a failed Git request make the fake GitHub answer `500` (`git_error_after`), and keep `401` for the revocation cases. Git over HTTP stalls after a `401` even with prompts disabled, until the caller's timeout, so an S02 intake test took 178 s on Windows.

### Lease-timing suite under load

CLAUDE.md rule: on a busy Windows machine run the lease-timing suite with `cargo test -j 2 -p factory-server --test agent -- --test-threads=2`. With the default thread count it passed 20 of 20 on a quiet machine and failed 1 to 10 tests under 70% to 90% CPU from other sessions, because its 1 s lease has no room for a stalled heartbeat. The Docker PostgreSQL flags (`--tmpfs`, `fsync=off`) were added because Docker commits were slow on the full disk. A child started after `env_clear()` needs `SystemRoot` or its sockets fail with "connect failed before request was sent".

## Delegation and parallel work

### Temporary output outside the worktree

CLAUDE.md rule: agents keep temporary output only in their worktree, `.work/` or the session scratchpad, and never delete anything outside those places. One agent once wrote golden-test output to a folder in the user's home directory and later deleted it without remembering that it had created it.

### Pushing `main` from a shared checkout (2026-11-02)

CLAUDE.md rule: give each session that commits its own worktree, or check `git log origin/main..main` before pushing. On 2026-11-02 two pushes of small decision commits published the UI design track's local commits.

### Desktop app crashes (2026-11-08)

CLAUDE.md rule: run long work as separate sessions, not as background subagents inside the coordinator's process, and archive each session when it finishes. On 2026-11-08 the app restarted five times. About ten live sessions with their MCP servers reached 11.5 GB of process memory and its governor evicted sessions, and an old 1 GB transcript was being reloaded. The earlier advice to keep about six sessions live was dropped by D-31 and D-34.

### Model and effort for new sessions (2026-11-02)

CLAUDE.md rule: start a new Claude Code session on Sonnet at medium or high effort, and use Opus at medium effort for harder tasks. This is a maintainer preference of 2026-11-02, and a new session does not inherit the starting session's model and effort.

### Another family's lead archived eight working sessions (2026-11-23)

CLAUDE.md rule: archive only sessions your own family started, and only after reading the last report. A merged pull request does not mean a session is finished. On 2026-11-23 the maintainer asked two coordinators to clean old and stale chats. The ZIN lead archived eight of the HOI4 coordinator's sessions because each had a merged pull request: seven 3D workers and the Agent Tools integrator. All of them still had work, and the coordinator had just sent them resume messages. The coordinator first blamed its own archive of an unrelated session, wrote a wrong rule about a cascade, and corrected it once the ZIN lead's report arrived. It unarchived all eight, and their worktrees were intact.

### Two heavy jobs at once (2026-11-21)

CLAUDE.md rule: take the heavy-job slot only through `scripts/heavy-slot.sh`. The slot had two signals, a hold file written by hand and the `blender.lock` folder taken by the 3D lane's Blender gate. On 2026-11-21 the 3D gate took the lock at 19:19:37 and a ZIN worker wrote its hold 23 seconds later, because it checked only the hold file. A 40-minute build started beside a Blender run with 10 GB of RAM free, and the build had to be killed. Earlier the same day a release benchmark rerun also ran while the lock existed. One script that checks both signals and takes the slot atomically replaces the by-hand protocol.

### Parallel crate packets (S03)

CLAUDE.md rule: commit empty crate skeletons and their workspace members on main before parallel crate packets, and give each brief the public API. In S03 four Sonnet packets built this way merged without conflicts and needed only small adapter changes.

## External services

### Two image routes, one sign-in (2026-11-08)

CLAUDE.md rule: make every HOI4 image with hoi4-imagegen, never the general `gptimage` MCP. hoi4-imagegen paces its ChatGPT sign-in requests across all its processes on the machine, while `gptimage` uses the same Codex sign-in outside that limit. On 2026-11-08 both ran at once and OpenAI revoked the sign-in at 15:29 UTC.

### A game run cut into a build between its steps (2026-11-27)

CLAUDE.md rule: a job of several steps keeps one take across all of them. On 2026-11-27 ZIN's playtest build released its slot between a failed gate and its retry, and the Live Tools port worker's exclusive take for the Windows game landed in that gap at 23:39. The build then waited behind the hold, and the port worker had to give the night's batch up so the playtest could still start. zin-build fixed it by wrapping build, plan and apply in one take.

### A frozen Tripo tab blocked every later Tripo page (2026-11-27)

CLAUDE.md rule: `tripo-turn.sh take` waits until 3 GB of RAM is free (`TRIPO_MIN_FREE_GB`). Kror's export page froze Chrome with about 1 GB free. On 2026-11-27 the goblin's Animate page froze at 1.1 GB free, and Chrome would not close it. Later Tripo pages opened with 5.7 GB free froze within seconds too, because Chrome renders one site in one process, so the first frozen tab hung them all. No press was made and no credits were spent. Agents can close only the tabs in their own Chrome tab group, so a stuck tab in another session's group needs the maintainer.

### A pull request opened on the upstream of a fork (2026-11-09)

CLAUDE.md rule: pass `--repo` and `--base` to `gh pr create` in a forked repository. In hoi4-imagegen-mcp, a fork, `gh pr create` without them opened the colour PR on the upstream parent project. The session closed it within a minute and reopened it on our repository, but the closed PR stays visible there.

### Kit push that broke `main` on the quality ratchet

CLAUDE.md rule: before an approved push to another repository, run that repository's own CI steps locally, not a hand-picked subset. A wiki push once broke the kit's `main` on the quality ratchet, which only the full list runs.

### Setup component markers (2026-11-06)

CLAUDE.md rule: before merging a kit PR that moves, splits or rewrites files with Setup component markers, or changes the package manifest, run Setup's offline acceptance against the branch. On 2026-11-06 a context-budget PR moved text into skill references and left two files ending with a Setup component START marker and no END. Setup refuses such a file, so installs with the released Setup failed until a fix-forward PR landed.

### A deadline lost in a context summary (2026-12-04)

Three recorded decisions said the subscription ended at the start of 5 December. In the evening the coordinator's context was summarized, and the summary kept the usage figures but not the end date. The coordinator then asked the maintainer how to spend the last usage and offered to keep some for the week after, and recorded a decision that named a reset on 11 December. He answered and then asked whether the end date had been forgotten. The decision record was corrected and the lanes were told the real horizon about an hour before it. The rule: a handover opens with its standing facts, and they are read again after every summary before a question about pace, usage or time.

### An account name in a file listing (2026-12-04)

CLAUDE.md rule: test an outside model service only from a container with a neutral user and neutral paths, and search what it can read for the account name first. A harness test gave an outside agent client a cleaned copy of a mod, with no name, address or user path in any file. The client listed the folder in long form, and the owner column of every line carried the machine's account name, so it went to the outside service 84 times. Cleaning the files was not enough, because the machine itself names its user. The lane stopped the client on that machine and recorded the remaining tests as not run. The same evening the owner ruled that the ChatGPT subscription serves image generation only (D-234), after agent runs on the same sign-in had helped use up its limit and stopped every picture for about three hours.

## Agent runtime rules (learned in S03)

The rules in this section of CLAUDE.md came from the S03 stage and S04. Their reasons are in the rules themselves, apart from this one.

### A blocked Agent Tools rewrite taken as applied (S04)

CLAUDE.md rule: treat any status other than `ok`, or an unchanged source file, as a refusal before writing anything that depends on the rewrite. In S04 a blocked rewrite (`FOCUS_GAMEPLAY_REFERENCE_MISSING`) was taken as applied and the host appended localisation for a focus that was never written. The fix is in `focus/session.rs` with a regression test in `tests/focus.rs`.

### A dropped `run_turn` cut a frame in half (2026-11-13, issue #13)

CLAUDE.md rule: queue whole frames to a writer task that owns the worker's stdin. On 2026-11-06 the test `a_late_result_for_an_abandoned_request_is_rejected_and_counted` failed about once in five runs on Windows, because its 1 ms timeout dropped `run_turn` in the middle of `write_frame`. The worker then read the rest of the frame as a new length prefix and exited with "frame is not valid protocol JSON". The new test `dropping_run_turn_mid_write_never_corrupts_the_next_frame` drops a 4 MB turn 24 times at different points. It failed in round 0 on the old supervisor and passes with the writer task. The same test first expected the next turn to run straight away, which timed out because the worker ignores a `RunTurn` during a turn, hence the cancel rule.

### A recovery test that raced the replay server (2026-11-13)

CLAUDE.md rule: wait until the replay server has counted the request before killing the host mid-turn. `an_interrupted_write_is_reconciled_after_a_restart_and_never_rerun` failed about one run in four on Linux, on main as well. It aborted the runtime as soon as the `model_request` event appeared, sometimes before the worker had sent the request. The reopened attempt then got the 4-second delayed write turn meant for the dead attempt and ended `fenced`. With the wait it passed eight runs in a row.

### Formatting churn from `cargo fmt` (S04)

CLAUDE.md rule: format only your own new files with `rustfmt --edition 2024 <file>`. `cargo fmt -p factory-server` rewrote twelve untouched files.

### A list of trees that laid out the whole game (2026-11-14)

CLAUDE.md rule: scope each Agent Tools call to a file or a tree. The first list route for a mod's focus trees called `hoi4.focus_inspect` once with no scope. Tests passed in seconds, because the test workspace has no game folder. On a real stack with the game loaded as reference, the same call laid out every focus tree of the game and the page hung for minutes. The route now inspects each focus file of the mod on its own, and the first call takes about 11 seconds.

### A summary page that showed the agent's whole report (2026-11-14)

CLAUDE.md rule: text a model wrote is bounded before a page shows it. In the first live run of the ask bar the agent's summary was a long report with ids, file paths and tool names, and the editor showed all of it above Approve. The agent is now asked to open with one plain sentence and the pages show the first sentence only. On 2026-11-15 that sentence ended inside a quotation and the cut missed it, so the cut also accepts a closing quote or bracket.

### A re-pin that listed only the core tools, and a count nobody ran (2026-11-15)

CLAUDE.md rule: the host starts Agent Tools with `HOI4_AGENT_TOOLS_PROFILES=all`, and the whole `factory-hoi4-tools` crate runs against the real server after a profile or pin change. From 4.13.0 the stdio server lists only its core profile by default, so the first tool list for the 4.18.0 re-pin was far shorter than the pinned one. In the same re-pin the real-server test still expected nine tools for the model. The profile had offered ten since the game-view render was added, and only the server suites had been run against the real tools since then.

### A test database killed halfway through a run (2026-11-15)

CLAUDE.md rule: a test database on `--tmpfs` gets at least 3 GB for a full workspace run. The first workspace run on the 4.18.0 pin showed 78 failures. The PostgreSQL container had a 1 GB memory cap, its data lived in memory, and it was killed partway through. Every later database test failed with "failed to lookup address information". With 3 GB the same run had one failure, a real one.

### A Linux VM that held 6 GB of file cache (2026-11-18)

CLAUDE.md rule: a job that reads large files in WSL releases them from the file cache as the ordinary user when it ends, and root in the distro needs the maintainer's yes. On 2026-11-18 two ZIN game captures were stopped by the memory guard before the game started, and then every Blender step of the 3D lane waited at its memory gate, although no game and no Blender was running. Commit stood at 48.0 GB and free RAM at 2.8 GB. Inside the VM only 1.2 GB was in use and 6.6 GB was file cache, left from hashing the game copy during the capture's sync. Dropping the cache and compacting memory as root took commit to 41.4 GB and free RAM to 9.8 GB within a minute, and `vmmemWSL` fell from 7.8 GB to 2.0 GB. Nothing is lost, because the cache only mirrors files on disk. That one drop ran as root in the distro, which no agent had been given, so the rule became the route without root. ZIN's sync now releases each file from the cache as it checks it, and the VM stayed at 2.0 GB through a full sync.

## Verification and handoff

### A CI queue that decided the release evening (2026-12-04)

CLAUDE.md rule: push once per pull request, cancel superseded runs, and give pull request workflows a cancel-in-progress group. On the last working day before a release about fifteen lanes pushed to the kit, Setup, Agent Tools and the image tool at once. By 16:10 there were 73 runs queued, a run waited about 90 minutes, and GitHub reported no incident. The cause was the account's limit of five macOS jobs at once: each run's Linux and Windows jobs finished in minutes, and then its macOS job waited behind 29 others. The kit's pull request workflows had no concurrency rule, so each fix-up push left its older runs in the queue. One branch had 12 runs waiting for 6 pushes. The coordinator cancelled 20 runs on superseded head commits and told every lane to push once after local checks. Lanes had read "pending" as slow runners and waited, when a count of queued jobs by operating system showed the cause in a minute.

### A watchdog that stopped the sessions' own tool server (2026-12-04)

CLAUDE.md rule: a script that stops processes reads the command line and parent, skips headless modes and is tested with a stand-in. After HOI4 Mod Setup opened on the maintainer's desktop against D-220, the coordinator ran a watchdog that stopped any process named like the app unless its parent was the desktop shell. The installed binary is also the Meshy tool server that every session starts with `--run-verified-meshy-mcp`, a headless mode that returns before the app starts. In one minute the watchdog stopped eight of those starts in four sessions. A second fault hid behind it: the path test used `-match` with raw backslashes, which is not a valid pattern, so the script never told a development build from an installed copy. The fix skips headless modes, tests paths with `-like`, leaves a copy whose command line cannot be read, and was tested with a renamed copy of the command shell before it ran again.

### A window that passed its checklist was shown with visible faults (2026-12-04)

CLAUDE.md rule: judge every preview beside a shipped example of the same kind, and a passed checklist is not acceptance. A scripted window built by a proof agent passed all four items of its preview check and a fresh review, and the coordinator passed it on after looking only at whether it was labelled and complete. It had ambiguous button labels, bars drawn over the panel frames, icons in mixed styles and ragged columns. The check counted parts that were present. Nobody had put the render beside a real window of the same kind. The preview gate now needs that comparison and a list of blocking defects.

### A queue that blocked its own waiters (2026-11-24)

CLAUDE.md rule: the 3D lanes' gated steps start first come, first served. The first version of the queue in `heavy-slot.sh kept` looked for the nearest ancestor whose command line was `gated.sh`. But gated.sh asks from a command substitution, and that forked subshell has the same command line. So the code found the fork, which is never in the waiting list, and told every waiter "not yet listed, keep waiting". From about 22:40 on 2026-11-23 to 04:48 the next morning, almost no 3D step started, while the pool showed free slots and the memory lines passed. The test had used a stand-in with the same fork structure, and its "not yet listed" answer was misread as expected. The fix takes the topmost matching ancestor and leaves forks out of the list. Lesson: when a test's answer says "not found", check that it found the right process before accepting it, and watch the pool for a few minutes after changing it.

### Obvious faults shown for review (2026-11-23)

CLAUDE.md rule: fix every obvious fault before the maintainer sees the work, and never show a known fault with an explanatory caption (D-144). On 2026-11-23 pictures reached the maintainer for review still carrying faults that the agents could have seen themselves: an interface renderer's base-game titles and placeholder numbers, mismatched frames, an event picture that did not fill its frame, off-centre buttons, a figure with three arms, creatures off the project's accepted look, and characters off canon. A coordinator also relayed a ship picture as fine without a full-size look of its own. The rule now covers everything an agent shows or relays, and the modding kit carries it too.

### A factory redrawn until it passed (2026-11-18)

CLAUDE.md rule: keep work detailed, and never simplify without the maintainer's consent. In the 3D route work the test factory was a brick works with a lattice water tower and saw-tooth roofs. The generator's low-poly mesh had defects on it, so the session redrew it with a brick tower, and after a second failed review as one plain hall with one chimney, which passed. The landmark was redrawn simpler once and the tank twice in the same way. The coordinator relayed all three as passed types without checking which reference each run had used. The maintainer saw the second factory picture and rejected the practice. The three passes were withdrawn, the kit pull request went back to draft, and D-87 and D-88 set the rule: the method changes, the design stays, and a pass on a simplified input is not a pass.

### Seven ZIN units in a trailer (2026-11-06)

CLAUDE.md rule: visual work is not finished until someone has looked at it, at viewing size and in close-up, and a fresh-context reviewer has been asked to find every defect. On 2026-11-06 seven ZIN units passed every geometry check with 0 errors and went into a trailer cut together with existing Chaos Redux units. The maintainer saw holes and deformed animations in both at first glance.

### Docker Desktop that would not start again (2026-11-14)

CLAUDE.md rules: leave Docker Desktop running once it is up, and run the client check in WSL when Docker is down. On 2026-11-14 an S04 design session started Docker Desktop for the dev server and stopped it again with `docker desktop stop` after each render, to free memory. The third start crashed in the backend with "initializing Inference manager: listening on unix://...\Docker\run\dockerInference". The socket file from the earlier run was still there, and Windows answered error 1920 to every attempt to delete it. The session then ran lint, the type check, the 96 client tests and the build in the WSL Ubuntu from a copy of `web/`, because Vitest could not write its temporary config file under `/mnt/c`.

### A unit test that grew to 18 GB (2026-11-14)

CLAUDE.md rule: local tests run under a memory cap and a timeout, and a loop-driven test uses a fake clock and an iteration cap. On the night of 2026-11-14 a HOI4 Live Tools unit test for the exit-to-menu flow used a mock game session with a real clock. A regex bug in the code under test meant the exit loop never ended. The loop spun for its 240 seconds of real time, and the mock recorded every call, so the process grew by about 4 GB a minute to 18 GB. Free memory fell to 1.26 GB with the maintainer asleep, and another session stopped that one process seconds before a third out-of-memory crash. The fix replaced the mock with plain callables, a fake clock that every sleep advances and a cap of 400 screen reads. The same file now runs in 6 ms, and that session runs local tests under a 1.5 GB cap and a 60 second timeout.

### The heavy-job slot on a busy night (2026-11-22)

CLAUDE.md rules: take a slot only when the job is ready, check the take's exit code directly, kill a stopped waiter's whole process tree, and run heavy jobs through the slot pool. On the night of 2026-11-21 to 2026-11-22 the single slot was shared by the 3D lane, ZIN, Agent Tools and the game runner. A take whose timeout was hidden by a pipe let one benchmark run without the slot, and its numbers were thrown away. Two lanes held the slot for an hour each with nothing running: one took it before its job was ready, and a stopped waiter left an orphaned take child that took the slot later. Waiters polling every 15 seconds also raced, so one lane lost every turn for hours. On 2026-11-22 the maintainer allowed more heavy jobs at once (D-113). `scripts/heavy-slot.sh` became a pool of two slots with an exclusive mode for game launches and quiet benchmarks, and `gated.sh` takes its Blender steps from the same pool. The Blender gate also waited on any hold, its own lane's included, so a 3D lane that took a hold before its run would have blocked itself. A 3D run now takes no slot of its own.

CLAUDE.md rule: green means every required check passed for the PR's current head commit. On 2026-11-22 a wait loop on `gh pr checks` treated "no checks reported" right after a push as "nothing pending", and the kit's PR 151 was merged before its head was tested. That head's pull-request run had started no job, because the base branch moved while it was created. The Validate run on main for the merge commit passed afterwards, so nothing broke.

### The slot pool deadlocked and kept dead slots (2026-11-28)

CLAUDE.md rule: free slots go by priority when reserves exceed them, and a plain take must come from the script that runs the job. At 01:45 on 2026-11-28 one slot was free while the ZIN reserve (0 of 1 used) and the Rust reserve (1 of 2 used) each had a take waiting. Each reserve kept the slot from the other, so neither take started until the coordinator lowered a reserve by hand. Reserves now count only for groups that go before the taker by priority (tutorial, Rust, then 3D and ZIN, the oldest waiting take first inside a level), so one of them always wins. Between 03:25 and 06:10 the same night two slots stayed held by takes whose jobs had died without their EXIT trap, because a plain take has no heartbeat. A slot older than 5 minutes whose recorded pid no longer exists is now cleared and logged. Git Bash records an MSYS pid, which `kill -0` checks, and a native Windows parent is looked up with `ps -W` so it is not cleared by mistake. Lesson: a shared lock needs a way to take it back from a dead holder, and a rule that blocks on "the other waiting group" needs a total order. `scripts/test_heavy_slot.sh` runs both cases in a scratch pool.

### A cleanup moved a live lane's inputs (2026-11-28)

CLAUDE.md rule: before moving or deleting a `.work` folder, check that `.work/INDEX.md` names you as its owner and that no script, RESUME or STATUS file under `.work/` names its path. On the evening of 2026-11-27 a cleanup session moved `.work/tripo-zombie` and `.work/haiku-e2e` into `.work/archive/2026-11/jobs/` as finished runs. The zombie lane's queued runs still read the reference picture and the review answers from the old paths, so runs r and s failed at setup on 2026-11-28. The lane recovered both inputs from an earlier run's record, with a matching picture hash. A grep for the path under `.work/` would have shown the live reader.

### The 3D component never got ready through Setup, and a conflicted PR ran no CI (2026-11-29)

CLAUDE.md rules: Setup runs the kit's 3D bootstrap as a private `python -I` copy, so kit code loads helpers from `--project-root`. A PR in conflict with main starts no pull_request workflow. On 2026-11-29 the public-readiness audit found that HOI4 Mod Setup returned "incomplete" before starting the 3D bootstrap whenever no Meshy key was stored, although Tripo needs none. A run with a key would also have failed: the private copy loaded `lib/heavy_job.py` and imported a compatibility builder from beside itself, and the manifest left out the dependency lock the bootstrap reads. Nobody saw it because the maintainer's machines run the bootstrap in place. Later the same night the kit PR showed "no checks reported" after three pushes. It was in conflict with main, which starts no pull_request run. Merging main into the branch fixed it.

### A killed devil run kept its slot and its shells (2026-11-29)

CLAUDE.md rule: on Windows, stop a gated job's native child (py.exe, python.exe, blender.exe) by its Windows PID, then kill the shells above it and check the pool and the processes again. On the night of 2026-11-29 a session restarted the ZIN devil's queued run twice. A Git Bash `kill` on the run's shells left them alive. The gate's shell, waiting on the intake's native Python, ignored the signal while that Python ran, so the slot stayed taken and the old unit script went on to its next gated step beside the new run. Stopping the native processes with `Stop-Process` let the gate's trap release the slot, and the shells could then be killed.

### False kit test failures on Python 3.9, and a signed-out headless benchmark (2026-12-04)

CLAUDE.md rules: run the kit's Python through `sh .tools/py.sh`, and headless Claude runs drop `ANTHROPIC_API_KEY` and check the sign-in first. On 2026-12-04 the kit-learning lane ran the kit's Validate steps with bare `python`, which is 3.9 on the Windows machine. Eleven learn.py tests and two 3D bootstrap tests failed on `write_text(newline=...)`, a 3.10 API, while the same tests passed under 3.13 and in CI. The same day the first Haiku proof of the learning benchmark started while the headless sign-in had expired. Every turn would have answered "OAuth session expired", and the harness passed the whole environment, so an API key in it would have been billed. The harness now withholds the key and stops at the first signed-out turn, both covered by `scripts/test_benchmark_learning.py` in the kit. The review of the same branch found that a learning store which expires items by age, with only a manual "used" signal, drops good lessons, because agents seldom send that signal. Age now only marks an item unconfirmed, and items are archived only to make room under the cap (kit `test_learn.py`, `Curate`).

### A merge freeze with a gap, and a pool that reserved more than it had (2026-12-04)

CLAUDE.md rules: a merge freeze goes to every lane with an open pull request in the repository, from `gh pr list`, and names pushes and reruns. A headless agent run takes no heavy slot, and the reserve counts never exceed the pool size. On 2026-12-04 the coordinator froze merges into the kit so that two release pull requests could go green on a slow CI queue. The freeze notes were sent from memory to the lanes the coordinator had in mind. One lane with an open kit pull request never got the note and merged it, which put a release pull request into conflict a second time and cost another full CI pass. Other lanes had the note but read it as a merge ban only, so they pushed and reran checks, which filled the macOS queue again. The same afternoon the pool reserves were raised for three urgent groups until they summed to five against four slots. Plain takes then never started, and an agent proof run waited 60 minutes for a slot and timed out, although such a run mostly waits on the model and needs little memory.

### A release behind its own lifted hold, and memory a lowered pool did not free (2026-12-04)

CLAUDE.md rules: queued runs that need not merge that day leave the CI queue before a release run reaches its macOS jobs, and a CI hold is lifted only once those jobs have started. A Docker image build counts as a large job in WSL. Lowering the pool stops no running job and hides the higher slots from `status`. Read the decision page before asking the maintainer. On 2026-12-04 the coordinator lifted the CI holds on two tool repositories about half an hour before the Setup release run reached its signing jobs. Every held run queued at once: 21 macOS jobs with one running, and the signing jobs and the two release pull requests of the kit sat at the back, about two hours away. Both lanes cancelled their queued runs when asked, and the queue fell to 11 within minutes. The same evening the heavy pool was lowered to one slot so a large mod build had memory. Two renders that had started just before kept their slots until they ended, `status` showed only slot 1, and a Docker image build then left 4.6 GB in the WSL file cache, which only the D-96 cache drop gave back. The coordinator also asked the maintainer a question that a decision recorded the day before had already answered.

### An empty output argument deleted the agent folders (2026-12-04)

CLAUDE.md rule: a script checks that a folder it deletes lies under `.work/`, the scratchpad or its own worktree before `rmtree` or `rm -rf`. On 2026-12-04 a 3D grip prototype took an optional output folder, copied the unit into it and called `shutil.rmtree` first when the folder existed. It was run with an empty string for that argument, which `Path("")` reads as the current folder, the repository root. The delete emptied `.agents`, `.cargo`, `.claude` and `.codex` and stopped at an access error inside `.git`. The tracked files came back with a `git checkout` of those folders. Untracked files there could not be recovered, because a script's delete skips the recycle bin. The prototype now refuses any output path outside its own `.work` folder.

### A quality step that had not run for days, and a sign-in the app switch did not move (2026-12-05)

CLAUDE.md rules: read a check's summary line as well as its exit code, and a step that did not run is not a pass. The command-line program keeps its own sign-in. On 2026-12-05 a 3D lane reported that a kit branch had passed the full Validate list with every step at exit code 0. The coordinator read the log before passing the word on. Its last line said that five of six checks ran and that the quality step did not run, because its type checker stopped on a module found under two names. The step was marked optional, so the exit code stayed 0. The kit lane then found the same line in the last Linux CI run on main: the quality ratchet had run nowhere since an earlier merge, and a hand run of the linter on the batch found one new defect. The defect was removed before the merge, the package notes say the step did not run, and the kit lane makes the step fail in CI when it cannot run. The same day the first headless proof run after an account switch failed its sign-in check. The desktop app ran on the new account, but the command-line program held its own stored sign-in for the old one. The maintainer signed it in again with `claude auth login`, and one test call then answered.

### Eight percent of a week in one hour, and a question already answered (2026-12-05)

CLAUDE.md rules: finish lists, two review rounds with one method, verify once, cheap waiting, results-only reports, a parked list, and a roadmap row that changes with its decision. On 2026-12-05 work restarted on a second account with nine lanes of the main coordinator, the ZIN lanes and the Mac lane. After one hour the weekly allowance stood at 8%. The coordinator's own chat was the largest single cost: it held a long context, and every lane message woke it for a full turn. Many of those messages said only that a lane was still waiting for a slot, for memory or for CI. A kit branch ran the full check list, and the batch that carried it ran the list again. A film concept had failed two reviews and was in a third round with the same method. Two lanes were asked to look at the same type-check fault before one was made its owner. The maintainer asked for a fast pace that lasts, with stopping conditions and no repeated validation, and chose to run only the critical path while a parked list keeps the rest. In the same round of questions the coordinator asked him to pick a new app name. He answered that the name had already been decided: the decision was recorded the day before, but the roadmap still said the name was open, and the coordinator asked from the roadmap without reading the decision page.

### Five cuts on footage that had to be replaced (2026-12-05)

CLAUDE.md rule: record a shot once, when its content is ready, and keep a shot list that names the ready signal of every shot. By 2026-12-05 the ZIN teaser had gone through five cut versions and several fresh reviews. Its game captures came from an interface that the maintainer then judged not ready to be shown, so the mod went into a window-by-window review and both ZIN films were paused. A Live Tools trailer draft stood on stand-in footage while its campaign run was not yet clean. The editing and review rounds spent on those cuts will be repeated on the real footage. The maintainer asked that recording begin only when the content is polished, and that the video lanes use the waiting time for storyboards, music, cinematography and transitions.

### Asked for a track already chosen, and a teaser without the game (2026-12-05)

CLAUDE.md rules: check a lane's question against the lane's own notes, record a maintainer's pick as a decision the day it is given, and question a lane's recommendation before passing it on. On 2026-12-05 the video lane sent three questions for the maintainer. One offered three free tracks and a paid score for the flagship film. The maintainer had named his track for the ZIN trailer days earlier. That answer stood in the video lane's RESUME and in no decision record, and a later video lead had treated the track as a private comparison only and searched for others. The coordinator relayed the question without searching the lane's notes. This was the second such question of the day, after the app name. The same batch recommended keeping the ZIN teaser fully painted, with no game footage, because the interface was under review. The maintainer answered that a teaser of a mod must show the game. The lane had optimised for what could be finished at once, and the coordinator passed the recommendation on instead of asking whether a teaser without its product made sense.

### A trailer that passed every review of stills (2026-12-05)

CLAUDE.md rule: review a video as motion and judge a trailer beside a professional launch trailer. On 2026-12-05 revision 3 of the 3D workflow trailer was delivered after two fresh review rounds. Both reviewers saw stills and a sound table, and the coordinator looked at contact sheets with one frame every five seconds. All of them looked for defects in single frames. Watched at full speed, the trailer showed what none of them had seen: its type jittered, its interface moves were unstable, its opening was static, its tools were introduced on plain cards, its cuts did not follow the music, and it showed few models, some of them many times. None of these shows in a still, and none is a defect of a single frame. The fix is in the method: a reviewer gets consecutive frames of every move and cut, text position is measured from frame to frame, and the whole film is compared with a professional launch trailer for opening energy, music-driven editing and variety. A narration voice is also chosen from samples before a full narration is made, because a voice that the maker finds acceptable can still lack presence.

### Three passed models that existed nowhere (2026-12-05)

CLAUDE.md rule: a finished 3D model is copied into `.work/3d-library/` the moment it passes, and no cleanup removes the only copy of unit files. On 2026-12-05 the 3D workflow trailer needed a wider range of assets, and a survey found that an orc, an ogre and a war elephant, all recorded as passed on 22 November, were gone. Their game files had only ever lived in the work folders of the lanes that made them. The disk rules told every lane to delete probe output once its evidence was recorded, the folders were removed in a later cleanup, and nothing had copied the results into a mod, the kit or any repository. A source list still named the paths, so the loss showed only when someone went to use the files. The fix has two parts: results go into a library with the Tripo model id, so a model can also be downloaded again, and a cleanup checks for unit files before it removes a work folder.

### A plan that had lost two operations, and rows owned by lanes that no longer existed (2026-12-05)

CLAUDE.md rules: every open requirement has a live owner, a coordinator checks a claim before it relays it, and each check-in asks four questions (D-263). A campaign was being prepared for a public demonstration. Two operations that an earlier instruction had required sat parked in its plan file, outside the active plan. Other operations had been parked with no follow-up, the duties of finished workers had not passed to anyone, a newer readiness list, the maintainer's own choice, had replaced an older one and nobody had shown him what it left out, whole phases had never been played, and earlier reports of successful campaigns said more than the play records showed. Each step had looked reasonable on its day: a worker finished and reported, a plan was rewritten for a new goal, a context was summarized. The requirement was lost in the gaps between them, because it lived in a conversation and not in a list with an owner. The same day the release roadmap, the one authoritative list, still named as owners of open rows several lanes that had finished days earlier, and its newer short readiness list for filming had never been set beside its own gate. The cost was the maintainer finding the gap himself, one day before the demonstration. The fix is not a new system: the roadmap, the state file and the parked list each name a live owner per open item, a lane closes only after its open items have moved, a new list is set beside the old one, and a fresh session audits coverage at every coordinator handover.

### Two repairs of one kind, and a feature list nobody had read (2026-12-05)

CLAUDE.md rule: find methods by trial, not by repetition (D-262). Armed units held their weapon badly because generated hands have no fingers. The lane built an automatic grip fix, which failed two fresh reviews, and then a hand swap, a second repair of the same kind in Blender. On 2026-12-05 the generator's live tool list was read for an unrelated integration. It listed eight rig kinds, six rig conventions, generation in parts, segmentation with geometry completion and a quad mesh mode for characters. None had been tried on the fault, and no note said why. The cost was days on one method. A register of the tool's features with a status per row, read before building a repair, would have shown the untried options at the first failure.

### A planned build that waited on jobs nobody had warned (2026-12-05)

CLAUDE.md rule: an exclusive take planned for a fixed hour is announced 15 minutes ahead to every slot holder. On 2026-12-05 the build for the maintainer's own test was planned for 18:40. Its exclusive take waits for the running slots to finish, and two were still held: a browser audit that had run for two hours and a game session. Both stopped within minutes once asked, but the ask came only after the take was already waiting, so the build started late. A look at the slot list a quarter of an hour earlier would have cost one message.

### Knowledge that was written down but not findable (2026-12-05)

CLAUDE.md rule: an answer of the maintainer goes to its one home before the turn ends, the coordinator keeps a short state file, and every hour comes from `date`. By 5 December the project had decision files, CLAUDE.md, a memory folder, daily restart logs of several hundred lines, a parked list, lane resume notes and a second coordinator on the Mac with its own notes. A coordinator asked the maintainer to choose film music he had named days before, because the choice stood only in a lane's notes. Another asked him for an app name that a decision had settled. Hours in the restart log were estimated and wrong by up to two hours, twice. Each fact had been written somewhere, and nobody could find it fast after a restart. The fix adds no new store: a [knowledge map](KNOWLEDGE-MAP.md) names the one home for each kind, a private register holds the personal preferences with sources, one state file under 150 lines replaces reading a day's log, and the machines exchange what the other needs as messages between coordinators.


### Fresh agents that had read our own instructions (2026-12-18)

CLAUDE.md rule: a headless run that tests the public path starts outside every repository. The tutorial rehearsal installed the public kit into folders under `.work/` and started a fresh agent there. A start-up report listed an MCP connection the kit does not ship, and the question why led to the cause: the client loads the instruction files and `.mcp.json` of every parent folder, so each of those agents had also read this repository's CLAUDE.md. One rehearsal run, a checkpoint run on a small model and the adaptation cases were dropped or rerun. The harness now refuses such a folder, and gate 0 compares the client's start-up list with the mod's own file.

### A build shown as ready that nobody had looked at (2026-12-18)

CLAUDE.md rule: visual work is not finished until someone has looked at it, and the maintainer never has to name an obvious fault. The rule existed and was not applied. A lane handed over a total conversion mod's build for a first look with a list of known faults beside it, and the coordinator passed that on without opening a record. The maintainer met a dead button, misaligned screens, poor contrast and a map whose visible layers (province shapes, ground texture, water) were a month old, because the recent map work had changed only data a player hardly sees. In two weeks the map had been inspected nine times, and no tool rendered a map the way the game draws it. What changed: a ready claim from a lane carries renders, old beside new, which the coordinator opens before relaying. Visual iteration runs on the MCP renders, with the game as the final check. The missing render became an Agent Tools issue. The public kit's stop hook holds a ready claim for visual work that was never rendered in the session.

### A sign-in probe that signed in on the maintainer's account (2026-12-19)

CLAUDE.md rule: never run a real sign-in command of an outside service on the maintainer's machines. A worker ran an agent client's OAuth login in WSL only to read what it prints. WSL handed the link to the Windows browser, and the service completed the sign-in on the browser's existing session without any password. The stored login landed in a scratch folder and was deleted, and no further login ran. The probe now runs only on CI runners.

# Engineering knowledge changelog

This is the versioned index of accepted engineering guidance changes. Detailed candidates retain evidence and review records. It is separate from product runtime memory and game design canon. Follow [the policy](REUSABLE-KNOWLEDGE-POLICY.md).

## 0.2.143, 2026-12-23, Live Tools trailer and script extender

- Maintainer decisions D-419 and D-420. CLAUDE.md, the game runs page and the release roadmap follow them.
- Reason: the trailer is made from test footage to save cost, and the script extender no longer waits for the public release.

## 0.2.142, 2026-12-23, Live stream, Windows tests, unit types, GitHub owner

- Maintainer decisions D-415 to D-418. CLAUDE.md, the game runs page, the GitHub page and the release roadmap follow them.
- Reason: a live stream replaces the film dates, it needs the Windows game for tests and every military unit type proven, and the account rename broke released programs.

## 0.2.141, 2026-12-23, GitHub account name hoopsmc

- CLAUDE.md, the skills, links, the site and docs builds and the workflows name the account `hoopsmc`. Evidence and research records keep the name they were made with.
- Reason: the GitHub account was renamed on 23 December 2026. GitHub forwards repository links, but not GitHub Pages, and some programs refuse the forwarding.

## 0.2.140, 2026-12-22, One reusable results panel

- New skill `results-panel` with `scripts/results_panel.py` and `scripts/results-panel/`: one small file per finished result, gathered into one private page per project that shows each result beside its reference. Only reviewed work gets in, each result keeps a number, and the page says when something was not seen in the game yet. The code knows roles, not kinds of work, so any project can use it.
- `scripts/results-panel/unit_model.py` makes a model to turn, with its movements, and two pictures from the game files of a 3D unit. With `--air` it frames what flies by its wings and sets it beside a game aircraft at true size. For a unit with a weapon it draws both hands close, because two bad grips passed a review and were found by the maintainer. It also looks behind a shield and warns of rivets that leave the body, because floating shields and discs passed a review too. `repair` marks a result whose fault was found later.
- `review_panel.py` and the new command share their checks and colours.
- Reason: the review panel is for decisions, and finished work had no place that shows it well.
- Evidence: `scripts/test_results_panel.py`, `scripts/test_review_panel.py`, and screenshots at 1200 and 390 pixels in light and dark, checked by a fresh reviewer.

## 0.2.139, 2026-12-22, Short CLAUDE.md

- CLAUDE.md holds only what nearly every task needs: the purpose, a table of pages, the commands and the maintainer's boundaries. It went from 69 KB to about 10 KB.
- New pages for one kind of work each: `GAME-RUNS.md`, `MACHINE-NOTES.md`, `RUST-NOTES.md`, `HEAVY-JOBS.md`, `GITHUB-AND-RELEASES.md` and `PROVIDERS-AND-KEYS.md`. Rules for lanes moved to `coordinate-sessions`, the review of visual work to `validate-stage`, shot and motion rules to the video standard.
- Removed: outdated states, repeated text, general advice and history that the decision records or the engineering lessons hold.
- Reason: every chat loaded the whole file and used a small part of it.

## 0.2.138, 2026-12-22, Review panel: the link comes first

- `review-panel` skill and command: the private page with a link is the first choice. The version inside the chat is only for a reader who sits at that chat, because it can start folded and then goes unseen.

## 0.2.137, 2026-12-22, Review panel: sounds

- `review-panel` skill and panel: an item can hold sounds with a play button, one playing at a time, and `accept` renames the button that accepts everything where nobody can honestly recommend.
- Evidence: `scripts/test_review_panel.py`, and a playback run in a headless browser at 390 and 1200 pixels.

## 0.2.136, 2026-12-22, Review panel: own steps and groups

- `review-panel` skill and panel: an item can name the step the maintainer does himself, carry a command with a copy button, and be a group of parts of which he picks some. `single` also takes a sentence, for questions only he can answer.
- Evidence: `scripts/test_review_panel.py`, and screenshots at 1200, 680 and 390 pixels.

## 0.2.135, 2026-12-22, One reusable review panel

- New skill `review-panel` with `scripts/review_panel.py` and `scripts/review-panel/`: an item file in JSON becomes one panel, shown in the chat or as a private page (D-410). Every item needs a recommendation and what is lost, a loss for good is left out of bulk acceptance, and the answer names the code of the list it belongs to.
- In the chat the panel code loads from the public repository at a pinned commit, so a chat sends only its items.
- Evidence: `scripts/test_review_panel.py`, and screenshots at 1200 and 390 pixels in light and dark with 6, 20 and 60 items, checked by a fresh reviewer.

## 0.2.134, 2026-12-22, Review panel for many open items

- CLAUDE.md: from about five open items on, the maintainer gets one review panel with bulk answers instead of a list in text or a row of questions (D-410).

## 0.2.133, 2026-12-22, Nobody runs on Fable

- CLAUDE.md: the coordinator's exception is gone. All work runs on Opus 5.6 or Sonnet 5.6, chosen by judgment (D-409).

## 0.2.132, 2026-12-20, Enhancement issues in the improvement loop

- Improvement loop contract, new section 4a, and `improvement/fixer/PROMPT.md`: a missed feature is an enhancement, grouped by the tool it names and what it asks for, filed as one issue labelled `enhancement` (never `bug`) in that tool's repository with how many asked. The fixer skips every enhancement, which waits for the maintainer, and lists the open ones in its digest (D-408).
- Learning ecosystem page: the missing-capability row names the kit and Setup changes that complete the user-written channel.
- Reason and evidence: the maintainer's order of 20 December. Tests in `improvement/tests` and `improvement/worker/worker.node-test.mjs` cover a new issue, a joining request, faults as before, an older client's payload and the privacy filter.

## 0.2.131, 2026-12-19, No real sign-in command on the maintainer's machines

- CLAUDE.md, On Windows only: no OAuth or device login of an outside service runs on his machines, WSL included. A sign-in probe runs on a CI runner or in a container with no route to his browser.
- Reason and evidence: a login run in WSL to read its output completed on his open browser session, see the engineering lesson of 19 December.

## 0.2.130, 2026-12-18, A ready claim carries its renders

- CLAUDE.md, Verification and handoff: a claim that visual work is ready carries its renders, old beside new, the relayer opens them first, and a list of known faults is no reason to show the work anyway.
- Reason and evidence: a build was shown to the maintainer as ready although nobody had looked at its screens, see the engineering lesson of 18 December. The same case goes into the public kit as a stop hook and a stored lesson.

## 0.2.129, 2026-12-18, Work sized to its value and risk

- CLAUDE.md, Purpose and authority: the sentences that asked for every foreseeable question up front are replaced. Agents decide technical choices, the order of work, small overruns and the amount of testing, and ask the maintainer only what is his alone, in one batch. The rest of that paragraph is unchanged. Confirmed by the maintainer after a short reversal.
- CLAUDE.md, Verification and handoff: one opening sentence sizes work to its value and risk (D-381). Reuse comes before building, a small task gets one agent and its ordinary test, one representative test stands for a class, and the heavy checks are kept for visual work, public releases and changes that could make agents worse.
- Reason and evidence: on 18 December a provider test grew into a 25-cell matrix, a readiness check of one app into a three-day plan, and a licence fact into a work item, each after the guidance was followed as written.

## 0.2.128, 2026-12-18, Public-path runs start outside every repository

- CLAUDE.md, Headless Claude runs: a run started under a repository loads the CLAUDE.md, AGENTS.md and `.mcp.json` of every parent folder, so a run that tests the public path starts outside every repository and its harness refuses a folder with such a file above it.
- Reason and evidence: the rehearsal's run folders sat under `.work/`, so each fresh agent also read this repository's instructions and saw its MCP connections. In one clean home folder the client listed no server in a scratch folder and two inside `.work/`. The rehearsal harness now refuses such a folder with exit 8, its gate 0 has two rows for it, and the kit names such files at session start. The earlier runs are marked as tainted and rerun.

## 0.2.127, 2026-12-18, Python launchers follow the shared resolver

- `scripts/py.sh` follows rule R4 of the resolver spec shared with Setup and the kit. It tries candidates until one passes a probe (3.11 or newer with tomllib, json and sqlite3, not the Windows app execution alias), runs at most 8, starts with the interpreter that passed last time (`.work/python-path`) and takes a plain `py -3` last. `PY_SH_TRACE=1` shows why each candidate was skipped. `.claude/hooks/run.sh` starts Python once, from that remembered path, and also takes `py -3` last. Reason: on the Windows PC `py -3` picks a new 3.15 and `python3` is the app alias. Tests: `scripts/test_py_sh.py`.

## 0.2.126, 2026-12-17, Coordinator start page and stale lane notes

- `coordinate-sessions`: a new coordinator starts from its start page beside the state file, and the state file's CURRENT PLAN is its order of work. Before a handover, a fresh agent answers questions from the start page alone, and each wrong answer is fixed in its file. `scripts/handoff_check.py` also warns about a lane whose RESUME, named in the lane table, shows no date of the last three days in its first 15 lines. Reason: that test found three lanes whose RESUME head was a week old.
- The public decision page for D-168 no longer names a private notes file.

## 0.2.125, 2026-12-17, A stopper for the coordinator notes and a game tooling register

- The handover check moved from the private notes to `scripts/handoff_check.py` with its tests, and runs at every check-in. It now fails on an entry at the top of the notes folder that is older than two days and named neither in STATE, nor in OPEN-LIST, nor in its ledger list, so replaced briefs go to `archive/`. A pointer to an archived file still resolves. Reason: the folder had grown to 50 entries that nothing moved out, and its index had stopped on 10 December.
- CLAUDE.md points to the private state file instead of the removed index.
- The findings register for game tooling that D-222 requires had no home. It is now the last section of `docs/00-research/04-evidence-and-research-log.md`, which the superseded notes and the knowledge map name. First rows: the two game accelerators.

## 0.2.124, 2026-12-17, Discoveries of 17 December

- The stop hook names a branch whose commits are on no remote, because a reported pull request was an issue number and its branch existed only on this machine. Tested in `scripts/test_hooks.py`.
- CLAUDE.md: one batch pull request per repository instead of serial merges, the Workshop route (the maintainer subscribes, we copy and measure, he unsubscribes), and an unmeasured assumption is named before a number built on it is passed on. Removed: the 3.9 default Python line and the interpreter order (the toolchain check and `scripts/py.sh` hold them), the OpenAI balance line, and the D-29 and D-30 clauses that ended on 9 November. CLAUDE.md has fewer words than before.
- `validate-stage`: a check against a norm passes on the original first. `coordinate-sessions`: a session in another permission mode holds incoming messages, so lanes start in the coordinator's mode. Worker standing rules: a handover file is updated only when the brief names one that exists, which ends a contradiction with the rule that subagents create no Markdown files.

## 0.2.123, 2026-12-17, Toolchain check

- `scripts/toolchain_check.py` compares what really starts with the intended versions in `scripts/toolchain.json`: Agent Tools, imagegen, Live Tools, the kit commit, the Python that `scripts/py.sh` picks with its imports, and Node. Its fast part runs in the start hook and prints one line per difference with the fixing command. Its `--full` part also starts each server and reads the version it answers, and exits 1 on a difference, for the preflight of every rehearsal and benchmark.
- Reason and evidence: every session here ran Agent Tools 4.21.0 for a week after 4.22.3 was out, and `py -3` turned into a 3.15 without packages. A recurring fault gets a mechanism, not another instruction (the maintainer, 17 December). Tests in `scripts/test_toolchain_check.py`.

## 0.2.122, 2026-12-17, One definition of done

- The report answers one question: which public tool, skill or check got this. Lessons between projects get no other mechanism, file or role, and the coordinator samples one finished item per lane at each check-in (D-355).
- The `validate-stage` skill opens with a definition of done read before any answer that a fix or feature is done: the root fix in the shared tool, its caller, a regression test, the gate, and the knowledge row. Its description says so, so it loads at that moment. CLAUDE.md, Keeping this guidance current, points to it instead of restating D-135.
- Reason and evidence: the parts were spread over D-90, D-135 and D-222 and the coordinator's plan, so no single place said when a fix is done. Adopted from the Live Tools workflow with the maintainer's yes on 17 December.

## 0.2.121, 2026-12-17, Project hooks

- New `.claude/hooks/` with `run.sh`, a launcher that starts Python once: `session_start.py` prints the current plan of the coordinator's state file (a lane map was removed the same day, because the event carries no app session id or title and most lanes share the main checkout), `stop_check.py` flags uncommitted work in a worktree the session edited (a subagent is stopped once, a session is warned), and `pre_bash.py` refuses with a reason Python with no script, Docker prune, restart or stop, `rm -rf` on a variable outside `.work/` and `commit -a` in another repository. Each fails open, with tests in `scripts/test_hooks.py`. The validator accepts only hooks that run a script in `.claude/hooks` through `run.sh`.
- CLAUDE.md, Windows: the Python line shrinks to one sentence. Client notes name the hooks. The `coordinate-sessions` skill runs `handoff_check.py` before a handover and no longer lists the files a new coordinator reads first.
- Reason and evidence: on 10 December subagents stopped at the usage limit with uncommitted work in their worktrees, briefs retyped the same reading list, and the forbidden commands were rules in prose that a small model met only if it reread them. Adopted from the Live Tools workflow with the maintainer's yes on 17 December. A hook costs one shell start and one Python start: 0.4 to 1.3 s measured while an ffmpeg job held the CPU at 100%, not yet measured on an idle machine.

## 0.2.120, 2026-12-17, Worker definitions

- New `docs/07-developer-workflow/workers/`, generated by `sync_skills.py` into `.claude/agents/`: `packet` (Sonnet), `mechanical` (Haiku), `judgment-review` (Opus at medium effort) and `asset-review` (Sonnet). Each carries its model and effort, the standing rules for temporary output, deletion and cleanup, and a continuity block for its handover file. The two reviewers cannot edit files. The generator refuses Fable and any effort above high.
- CLAUDE.md, Delegation and parallel work, and the `delegate-parallel-work` skill: briefs name the worker and hold only the job, the evidence, the check and the handover name. The bullets on temporary output and on Markdown reports moved into the definitions.
- Reason and evidence: the model and rule paragraphs were retyped in every brief, and the plan's "Rules for all" section repeated them. A definition sets the model by itself, so D-318, D-332 and the no-Fable rule hold without a brief restating them. Adopted from the Live Tools workflow with the maintainer's yes on 17 December.

## 0.2.119, 2026-12-10, Opus for completeness reviews

- CLAUDE.md, Delegation and parallel work, and the coordinate-sessions skill: a review that decides whether work is complete, owned or correctly recorded runs on Opus at medium effort, never on Sonnet, and the cleanup and foundation objective comes first among the four (D-337).
- Reason and evidence: on 10 December a sweep of 137 decisions for unshipped work was given to a Sonnet packet as bounded work, although its result decides what goes on the open list.

## 0.2.118, 2026-12-10, Operating standards

- CLAUDE.md, Delegation and parallel work, and the coordinate-sessions skill: a focus set named in the state file, completion before expansion with a three-day rule for branches, messages to the maintainer of at most five lines, a check-in every three hours, decisions kept on the open list until their release is read, fresh sessions that load no history, and machine care owned by the machine watch (D-334, D-335).
- Reason and evidence: on 10 December the 5-hour usage window ran out twice, 38 worktrees had accumulated, and the fix of D-229 had stayed unreleased for six days with no owner.

## 0.2.117, 2026-12-10, No Opus reviews of art assets

- CLAUDE.md, Delegation and parallel work, and the coordinate-sessions skill: a review of an art asset (picture, icon, texture, 3D model) never runs on Opus (D-332). A judgment review goes to Sonnet at low or medium effort and a mechanical check to Haiku. Reviews of video and public text keep D-318.
- Reason and evidence: asset work is made in bulk, so an Opus reviewer per batch was a large share of the usage, and the maintainer ruled it out on 10 December.

## 0.2.116, 2026-12-10, Machine watch

- The coordinate-sessions skill: a machine-watch session on Sonnet or Haiku, with a small status-line script, owns memory, disk, the slot pool, holds and the memory talk with the lanes. The coordinator's check-in reads usage only and no machine figure unless a decision needs it (D-320).
- Reason and evidence: routine machine checks cost the coordinator's context on every check-in, and D-319 makes progress per token the measure.

## 0.2.115, 2026-12-10, Progress per token

- CLAUDE.md, Delegation and parallel work, and the coordinate-sessions skill: progress per token is the measure. Finished work is revisited only for a concrete reason, implementation comes before further analysis, a coordinator answers no lane note that changes nothing and hands over when its context is about half full (D-319).
- Reason and evidence: on 10 December a light pace still took 16 points of the 5-hour window in 41 minutes, mostly through lanes answering broadcasts with turns that woke the coordinator, whose context was past half.

## 0.2.114, 2026-12-10, Opus for leads and reviewers

- CLAUDE.md, Delegation and parallel work: the model follows the judgment the work needs. Opus at medium effort for the lead of a priority chain, for fresh reviewers of visual work, video and public text, and for design-heavy work. Sonnet for bounded packets with a clear check, Haiku for mechanical work (D-318, which amends D-53).
- Reason and evidence: in the night of 9 to 10 December the faults that cost rework came where judgment was needed: attribution lines and a mod's words in public pull requests against a clear order, a lead that sat idle on a failed check, a gate that passed a mod the game then rejected in four places, and a cut reported ready that was half title cards.

## 0.2.113, 2026-12-10, invented values in public text, and Windows Update before an unattended night

- CLAUDE.md, External services: public fixtures, docstrings, issues and pull request text hold invented values only, never words from an unreleased mod, and a repository's own authorship rule is read before the first commit there.
- CLAUDE.md, On Windows only: the coordinator checks for a pending Windows Update restart before an unattended night.
- Reason and evidence: on 10 December a review of five HOI4 Live Tools pull requests found a mod's month name, year and screen title in two test files and two public issues, and attribution lines that repository forbids in two commits. The same night Windows Update restarted the PC at 04:31 and nothing ran until 09:07.

## 0.2.112, 2026-12-10, a harness builds its environment inside the container

- CLAUDE.md, External services, outside model services: a harness builds its virtual environment, installs and caches inside the container and never copies host-built ones in.
- Reason and evidence: scenario 11 of the end-to-end gate failed twice, because a `.venv` made on the host held the account name in its paths and the container's name check stopped the run before any call (`.work/gate-rows/e2e/s11`).

## 0.2.111, 2026-12-09, current tools first and the consultation

- CLAUDE.md, Purpose and authority: the current tools come first and HOI4 Factory is the experimental long-term destination (D-291). The ecosystem consultation is not permission to implement (D-292).
- Release roadmap: Urushi readiness joins the tutorial gate, with its six gates (D-293).
- Reason and evidence: the maintainer's consultation kickoff and Urushi order of 2026-12-09.

## 0.2.110, 2026-12-09, one live game testing route

- CLAUDE.md, Execution and safety: use HOI4 Live Tools for live game testing, in every project (D-290).
- Reason and evidence: the maintainer's cleanup order of 2026-12-09, recorded as D-290.

## 0.2.110, 2026-12-07, HOI4 Mod Setup is now called HOI4 Agentic Setup

- CLAUDE.md, AGENTS.md and the audit-hoi4-integrations, coordinate-sessions, prepare-promotion-release and track-issues skills name the installer app HOI4 Agentic Setup (Agentic Setup for short). No rule changes. The repository and release URLs (`HOI4-Mod-Setup`), `hoi4-mod-setup.manifest.json`, `.hoi4-mod-setup/` and the `setup-adapter` crate ids keep the old name.
- Authority: the maintainer's rename of the app. It widens no access, cost or scope.

## 0.2.109, 2026-12-06, where the Gemini key lives on the Windows PC

- CLAUDE.md, External services, Model providers: narration voices use the maintainer's Gemini key, the Windows user variable `GEMINI_API_KEY` on the PC and his private secrets file on the Mac. An agent checks that a key's variable exists before it asks him for the key.
- Reason and evidence: on 2026-12-06 the trailer's narration stalled a second time on a key that was only on the Mac, and he had to supply it again.

## 0.2.108, 2026-12-06, the Windows night window is back and Tripo in Chrome at any time

- CLAUDE.md, Execution and safety: the Windows game runs for agents at night again, in the standing window of D-33 (D-280, which replaced D-205).
- CLAUDE.md, External services, Tripo browser: the lanes may drive Tripo in the maintainer's Chrome at any time, also while he works at the PC (D-279).
- Reason and evidence: the maintainer's answers of 2026-12-06, recorded as D-279 and D-280.
- Authority: D-279, D-280. Both are maintainer decisions.

## 0.2.107, 2026-12-05, no window from WSL on the desktop

- CLAUDE.md, Windows section: a program with a window started in WSL opens on the Windows desktop through WSLg, so Blender's interface and any other window run only on a virtual display, one instance at a time inside a slot.
- Reason and evidence: on 2026-12-05 a video lane started two Blender interfaces in WSL to capture them, and they opened on the maintainer's desktop while he worked.
- Authority: D-90, D-220. It widens no access, cost or scope.

## 0.2.106, 2026-12-05, no status page, and a scheduled check-in proposes a card

- coordinate-sessions skill: the status page section is replaced by a short note that the page is no longer kept (D-269), and the check-in, handover and stop steps name the state file instead. The check-in also says that a scheduled turn cannot start a session, so it proposes a card for the maintainer to start.
- Reason and evidence: on 2026-12-05 the page's data had not changed since 13 November and the maintainer chose to drop it. The same evening two lanes could only be started by cards, because the app starts a session only in a turn the maintainer began.
- Authority: D-269, D-90. It widens no access, cost or scope.

## 0.2.105, 2026-12-05, who can start a session

- coordinate-sessions skill: a new line says that a coordinator started by another session cannot start lanes while the maintainer works over Remote Control, so it saves the brief to a file and a session he opened starts it, and that a fresh coordinator is opened by the maintainer himself.
- Reason and evidence: on 2026-12-05 two session starts the maintainer had asked for were refused by the app for this reason, and each waited for a session he had opened.
- Authority: D-90. It widens no access, cost or scope.

## 0.2.104, 2026-12-05, an unrun phase is the maintainer's to accept

- CLAUDE.md, delegation: the line on checking claims now says that a phase with no record is reported to the maintainer as not run and only he accepts showing it. D-263's text and the lesson are corrected to the records: the two operations were parked in the plan file, not absent from it, and the newer readiness list was the maintainer's own choice, so the fault was that nobody showed him what it left out.
- Reason and evidence: the workstream's own requirements audit compared the first wording with its records the same evening, and the maintainer had kept a public date with the list of unplayed phases in hand, which the first wording would have forbidden.
- Authority: D-263, D-264 and D-90. It widens no access, cost or scope.

## 0.2.103, 2026-12-05, open requirements keep an owner, claims are checked against records

- CLAUDE.md, delegation: three lines for coordinators. Every open requirement has a live owner and survives a finished lane, a replaced plan and a handover. A claim is checked against its record before it is relayed, and every phase is run end to end before anything is shown or filmed. Each check-in asks what is unowned, stalled, duplicated or about to need the maintainer. Decision D-263.
- coordinate-sessions skill: the check-in gains that step, the state file gains the open list, and a handover starts with a fresh-session audit and a short starting prompt.
- Reason and evidence: on 2026-12-05 a campaign plan prepared for a public demonstration held two operations an earlier instruction required only as parked entries outside its active part, and the release roadmap of the same day named, as owners of open rows, lanes that had finished days before.
- Authority: D-263 and D-90. It widens no access, cost or scope.

## 0.2.102, 2026-12-05, Tripo has two routes

- CLAUDE.md, external services: a new line on the two Tripo routes. The MCP is the public default, the website stays the route of the maintainer's own models under free-first, a unit keeps one route to its export, and every MCP call that spends credits is approved and logged like a website press. Decisions D-259 and D-261.
- Reason and evidence: the live test of 2026-12-05 ran an animated orc, a static fort, a Smart Mesh model and an imported elephant through the MCP. By reference price the animated unit cost more than on the website, because presets are charged, the static model cost the same, and a Smart Mesh call gave one model where a website press gives four. The MCP runs needed no browser turn and no page reading.
- Authority: D-259, D-261 and D-90. It widens no access, cost or scope: MCP spending stays under the approval rule of D-186.

## 0.2.101, 2026-12-05, methods are found by side-by-side trials

- CLAUDE.md, verification: when a result fails, list the alternatives first, the tool's own features before our own repairs, try them side by side on one subject with one sheet and fixed criteria, and keep a feature register per outside tool. Decision D-262.
- Reason and evidence: on 2026-12-05 the armed-unit grip had failed two reviews of one repair and a second repair of the same kind was built, while the generator's own tool list, read that day for another reason, showed rig kinds, part tools and a character mesh mode that no lane had ever tried on the fault.
- Authority: D-262 and D-90. It widens no access, cost or scope.

## 0.2.100, 2026-12-05, a planned exclusive take is announced ahead

- CLAUDE.md, slot rules: the session that plans an exclusive take for a fixed hour reads the slot list 15 minutes before and asks every holder to finish or release by then. A long job that can resume gives way to a build the maintainer waits for.
- Reason and evidence: on 2026-12-05 a build planned for 18:40 waited about ten minutes on a browser audit that had held a slot for two hours and on a game session, because nobody had looked at the slot list before the hour.
- Authority: D-90 and D-113. It widens no access, cost or scope.

## 0.2.99, 2026-12-05, one knowledge map, a preferences register and a state file

- New [knowledge map](KNOWLEDGE-MAP.md): one home per kind of knowledge, how to look one subject up, and who keeps it current. CLAUDE.md's reading order starts there, and a private index on each machine adds the private homes.
- CLAUDE.md and `coordinate-sessions`: every answer, correction or preference of the maintainer goes to its home before the turn ends, a personal preference to the private register with its date and source. The coordinator refreshes one short state file at every check-in instead of agents reading a whole day's log. Every written hour comes from `date`.
- Decisions: D-200 and D-209 marked expired by D-236, D-207 and D-252 replaced by D-255, D-246 replaced by D-257.
- Reason and evidence: on 2026-12-05 the maintainer had to repeat choices he had already made, a question reached him that a lane's notes already answered, hours written in notes were wrong twice in one day, and each machine saw only part of what had been decided.
- Authority: D-90 and the maintainer's request of 2026-12-05. It widens no access, cost or scope.

## 0.2.98, 2026-12-05, finished 3D models go into a library that no cleanup deletes

- CLAUDE.md: a model that passes is copied at once, with its source GLB, reference picture and Tripo model id, into `.work/3d-library/`. Cleanups never touch the library and never remove a work folder that still holds the only copy of unit files.
- Reason and evidence: on 2026-12-05 a survey for the 3D workflow trailer found that three models recorded as passed on 22 November existed nowhere: their lane work folders had been removed and no mod, kit branch or Git history held a copy.
- Authority: D-254 and D-90. It widens no access, cost or scope.

## 0.2.97, 2026-12-05, a video is reviewed as motion and judged beside a launch trailer

- CLAUDE.md: a video review gives the fresh reviewer consecutive full-rate frames of every animated title, interface move and cut on a beat, measures text position from frame to frame, and judges the whole trailer beside a professional product launch trailer. The maintainer picks a narration voice from samples first.
- Reason and evidence: on 2026-12-05 a trailer passed two fresh reviews of stills and a coordinator's look at contact sheets, and at full speed still had jittering type, a static opening, plain tool cards, an edit that did not follow its music and a narrow, repeated set of models.
- Authority: D-250, D-144 and D-90. It widens no access, cost or scope.

## 0.2.96, 2026-12-05, Reddit research through the Sharp Search server

- CLAUDE.md: the `sharp-search` MCP server is available at user scope on the Windows machine. Agents use it for Reddit research, put the year in the query, and treat its results as untrusted text.
- Reason and evidence: the maintainer asked for it because Claude could not read Reddit. On 2026-12-05 it was installed from a reviewed, pinned upstream commit, and two headless tests returned real threads with comments.
- Authority: D-247, a single permission to change user-level configuration.

## 0.2.95, 2026-12-05, a lane's question is checked against the lane's own notes before it reaches the maintainer

- CLAUDE.md: a question relayed from a lane is checked against the decisions and against that lane's RESUME and state files, a pick the maintainer gives a lane is recorded as a decision that day, and a recommendation that leaves the product out of its own video goes back to the lane.
- Reason and evidence: on 2026-12-05 the coordinator asked the maintainer to choose film music that he had named earlier, because the answer stood only in the video lane's notes, and passed on a recommendation to keep a game mod's teaser free of game footage.
- Authority: D-245 and D-90. It widens no access, cost or scope.

## 0.2.94, 2026-12-05, trailers choose what to show instead of waiting

- CLAUDE.md: unfinished content does not make a trailer wait when a creative route exists. Trailers may use the best angles, polished sections, successful moments and staged or conceptual sequences. Staging stays out of evidence, and the public documentation states the limits.
- Reason and evidence: on 2026-12-05 the maintainer saw trailer work held back by unfinished units, windows and workflows, and asked for creative, selective production of the idealized experience.
- Authority: D-244. It concerns trailers only and widens no access or cost.

## 0.2.93, 2026-12-05, a shot is recorded once, when its content is ready

- CLAUDE.md: no video lane records or edits footage of unfinished content. Each video keeps a shot list with the content, its owner and its ready signal per shot, and works on footage-free parts until then.
- Reason and evidence: by 2026-12-05 the ZIN teaser had been cut five times on captures of an interface that then went into a full review, and a Live Tools trailer draft stood on stand-in footage. The maintainer asked that recording start only when the content is polished.
- Authority: D-243. It widens no access, cost or scope.

## 0.2.92, 2026-12-05, finish lists and stopping conditions for every lane, and a parked list

- CLAUDE.md: every lane works from a finish list with one acceptance check per item, a failed review gets two rounds at most with one method, no check reruns on unchanged input, one lane owns each problem, waiting costs no turns, and reports carry results only. The coordinator keeps a parked list, and a decision that changes a roadmap row updates the row in the same commit.
- Reason and evidence: on 2026-12-05 a new account used 8% of its weekly allowance in its first hour. Lanes ended many turns only to say they were still waiting, a branch and its batch each ran the full check list, a film concept was in its third review round, and two lanes started on the same fault. The same day the coordinator asked the maintainer to choose an app name that an earlier decision had already settled, because the roadmap row had not been updated with it.
- Authority: D-240 and D-90. It widens no access, cost or scope.

## 0.2.91, 2026-12-05, a step that did not run is not a pass, and the command line has its own sign-in

- CLAUDE.md: read a check's summary line as well as its exit code, report a step that did not run as not run, and make a check that cannot run a required step fail in CI. The command-line Claude Code program keeps its own sign-in, so after an account switch in the app the maintainer signs it in again before headless runs.
- Reason and evidence: on 2026-12-05 a lane reported a full kit Validate pass with every step at exit code 0. The log's last line said that the quality step had not run, and the kit lane then found it had not run on CI or on Windows since an earlier merge. The same day a proof run could not start, because headless calls still used the account the app had been switched away from.
- Authority: D-90. It widens no access, cost or scope.

## 0.2.90, 2026-12-04, a coordinator's handover opens with its standing facts

- `coordinate-sessions`: the handover opens with a list of every date, deadline and limit in force, and the coordinator reads it again after a context summary before any question about pace or usage.
- Reason and evidence: on 2026-12-04 a context summary dropped the recorded fact that the subscription ended the next day. The coordinator then asked the maintainer two usage questions built on a reset a week later, and he had to point the fact out. The story is in the engineering lessons.

## 0.2.89, 2026-12-04, outside model services are tested from a neutral container

- CLAUDE.md: another vendor's model service or agent client is tested only from a container with a neutral user and neutral paths, after a search of what it can read for the account name.
- Reason and evidence: on 2026-12-04 a harness test ran an outside agent client on a copy of a mod that held no name, address or user path. The client ran a long file listing, and the owner column of that listing sent the machine's account name to the outside service 84 times.

## 0.2.88, 2026-12-04, the ChatGPT subscription is for images only, every unit has sounds, questions go through the question tool

- CLAUDE.md: the ChatGPT subscription is used for image generation only (D-234), every 3D unit has its sounds and no film claims what the files do not hold (D-233), and accumulated questions for the maintainer go through the interactive question tool in one batch.
- Reason and evidence: on 2026-12-04 the ChatGPT account reached its usage limit while lanes also ran Codex on the same sign-in, and image generation stopped for about three hours. The same evening a trailer's narration named a unit's sounds while the model's files held none, and the first proposal was to change the line instead of the model. Open questions had been repeated as closing text over several turns.

## 0.2.87, 2026-12-04, a script checks a folder before it deletes it

- CLAUDE.md: a script never deletes a folder whose path comes from an argument or a variable until it has checked that the resolved path lies under `.work/`, the scratchpad or its own worktree and is not the repository root.
- Reason and evidence: on 2026-12-04 a prototype's empty output argument resolved to the repository root, and its `shutil.rmtree` emptied the four agent configuration folders before it stopped inside `.git`. Tracked files were restored from HEAD. Untracked files there were lost.
- Authority: D-90. It widens no access, cost or scope.

## 0.2.86, 2026-12-04, release runs first in the CI queue, memory a lowered pool does not free

- CLAUDE.md: before a release run reaches its macOS jobs, every lane cancels its queued runs that need not merge that day, and a CI hold is lifted only once the release's macOS jobs have started. A Docker image build or container run fills the WSL file cache like any large job in WSL. Lowering the heavy pool stops no running job, and `status` then hides the slots above the new size. Read the subject's decision page before asking the maintainer a question.
- Reason and evidence: on 2026-12-04 lifted CI holds put 21 macOS jobs ahead of a release's signing jobs with one runner free, and two lanes cancelling their queued runs cut the queue to 11 within minutes. The same evening a pool lowered to one slot freed little memory at first, because two renders finished their work, a Docker image build left 4.6 GB in the WSL cache and `status` showed one slot while three were held. The story is in the engineering lessons.
- Authority: D-90, D-96 and D-113. It widens no access, cost or scope.

## 0.2.85, 2026-12-04, merge freezes and headless agent runs

- CLAUDE.md: a merge freeze before a release goes to every lane with an open pull request in that repository, taken from `gh pr list`, and it names pushes and reruns as well as merges. A headless agent run takes no heavy slot, one runs per lane with 8 GB of RAM free, and the reserve counts never sum to more than the pool size.
- Reason and evidence: on 2026-12-04 a lane that never got the freeze note merged a kit pull request and put the release pull request into conflict a second time, and other lanes pushed and reran checks during the freeze. The same day the reserves summed to five against four slots, and a plain take for an agent proof run timed out after 60 minutes.
- Authority: D-90 and D-113. It widens no access, cost or scope.

## 0.2.84, 2026-12-04, trailer final cut lessons

- Video standard: a new lessons section for the 3D workflow trailer final cut. Shots are rounded to whole frames. Old captures are checked as frame strips for jumps and game windows. Weapon shots are checked frame by frame (D-211). Death tiles start where the unit falls. Brackets move by transforms and stay in the frame. Review sheets are shown by their game-camera cells. The .srt compares rounded cue times. Referral codes are named as referrals.
- Reason and evidence: the fresh review of the final cut on 2026-12-04 found a game window in a capture, magenta sheet cells, standing units in the death grid and brackets off the frame. The voice check found two voice lines with no caption.
- Authority: D-90 and D-144. It widens no access, cost or scope.

## 0.2.83, 2026-12-04, the game may run on the Mac

- CLAUDE.md: the game may be started on the Mac at any time, and it is closed first when something there needs the maintainer's own action. This replaces the line that the game is never started on the Mac.
- Reason and evidence: the maintainer's answer of 2026-12-04, recorded as D-228.
- Authority: D-228, a maintainer decision. The Windows game rules are unchanged.

## 0.2.82, 2026-12-04, CI queue and process killers

- CLAUDE.md: one push per pull request when the Actions queue is deep, superseded runs are cancelled, and pull request workflows cancel their older runs. A script that stops processes reads the command line and parent, skips headless modes and is tested with a stand-in.
- Reason and evidence: on 2026-12-04 a queue of 73 runs behind the account's limit of five macOS jobs delayed every release pull request by about 90 minutes, and a watchdog stopped eight headless Meshy tool server starts. Both stories are in the engineering lessons.
- Authority: D-90. It widens no access, cost or scope.

## 0.2.81, 2026-12-04, trailer first cut lessons

- Video standard: a new lessons section for the 3D workflow trailer first cut. Game sounds are laid under silent old captures from each unit's own entity events, with a licence filter and the LFS store read by hash. Brackets are drawn on a measured unit box. Dark units in thumbnails are cut out and lit. Rails and subtitles stay outside the camera move. Labels are checked against the edit project's sources. Gated renders use a reserve. Fresh reviews cover every bar of both acts.
- Reason and evidence: the fresh reviews of the first cut and its thumbnails on 2026-12-04 found misplaced brackets, units cut by the frame, text over units and dark subjects at 320 px.
- Authority: D-90 and D-144. It widens no access, cost or scope.

## 0.2.76, 2026-12-04, kit Python version and headless Claude runs

- CLAUDE.md, External services: run the kit's Python through `sh .tools/py.sh`. Headless `claude -p` runs remove `ANTHROPIC_API_KEY` from the child's environment and check the sign-in with one short call first.
- Kit: the learning benchmark (`scripts/benchmark_learning.py`) enforces both itself, with tests.
- Reason and evidence: on 2026-12-04, kit tests failed falsely under the default Python 3.9. The first learning proof started while the headless sign-in had expired. Details are in the engineering lessons.
- Authority: D-90 and D-204. It narrows key use and widens no access, cost or scope.

## 0.2.80, 2026-12-04, a passed checklist is not acceptance

- CLAUDE.md: every preview or render is judged beside a shipped example of the same kind at the same size. A passed checklist proves that parts are present, not that the result is good. The maker of a thing never grades it.
- Reason and evidence: on 2026-12-04 a scripted window that passed its four preview items and a fresh review was shown with visible layout faults. The story is in the engineering lessons. The change narrows what may be shown and widens nothing.

## 0.2.79, 2026-12-04, research ends in a decision, controlled feature freeze

- CLAUDE.md: a research task is done only when its findings have a status in the area's register. New research starts from a named problem. Guidance points at registers and decisions, never at research reports. A controlled feature freeze holds until the public release.
- Skill `audit-hoi4-integrations`: it no longer loads the research log of 24 Oct. It looks earlier findings up in the decisions and the findings register.
- Reason and evidence: the maintainer asked on 2026-12-04 that past research be put to use and that the freeze bar scope growth, not improvement (D-222). A research audit found this skill still loading an old research log. Both changes narrow what agents load and do, and widen nothing.

## 0.2.78, 2026-12-04, Setup never starts on the Windows PC, one release roadmap

- CLAUDE.md: HOI4 Mod Setup, its installer, its offline acceptance script and any test that opens a window never run on the maintainer's Windows PC. They run in a Linux container or WSL with a virtual display, or in CI.
- CLAUDE.md: the reading order names the release roadmap, the one file that holds the state of every release milestone and required video.
- Reason and evidence: on 2026-12-04 a lane's Setup offline acceptance run opened the app on the maintainer's desktop again and again while he worked, and he ordered it stopped (D-220). The roadmap is D-218. Both narrow what agents may do and widen nothing.

## 0.2.77, 2026-12-04, the Windows game is paused

- CLAUDE.md: the Windows game does not run, the night window included, until the maintainer says Windows is available again. Only the isolated Linux copy runs.
- Reason and evidence: the maintainer's word on 2026-12-04, recorded as D-205. It narrows D-33 and widens nothing.

## 0.2.76, 2026-12-04, slot reserves are read from the file

- CLAUDE.md no longer lists fixed slot reserves. It points to `.work/tripo-round4/reserves` and `heavy-slot.sh status`, and says a starving job runs under a plain take that matches a group.
- Reason and evidence: on 2026-12-04 the 3D trailer render waited two hours as a gated step while plain takes took every freed slot, and the Rust lead found the instructions promising a Rust reserve that the file had not held since D-173.
- Authority: D-90. It widens no access, cost or scope.

## 0.2.75, 2026-12-04, resume every paused lane, and voice rules

- `coordinate-sessions`: a handover note lists every paused lane in every project, including lanes paused under older decisions, and a resume or full-pace word from the maintainer is checked against that whole list. A lane whose session is gone gets a new lead from its status files.
- The video standard: a spoken line never uses the abbreviation of the game name, a new video asks the maintainer before its voice is generated, and its first cut ships with subtitles marked voice pending.
- Reason and evidence: on 2026-12-04 the Agent Tools Rust rewrite stayed paused through the morning of a full-pace day, because the handover named only the 3D lanes and its sessions had been removed. The same day the 3D trailer reached its voice step with no key on the Windows machine.
- Authority: D-90 and D-200. It widens no access, cost or scope.

## 0.2.74, 2026-11-29, decisions index and topic pages

- New `scripts/decisions_index.py`. It reads the In force, Decisions and Replaced or expired tables of every file in `docs/decisions/` and generates `docs/decisions/index.json` (one record per row with ID, file, group, date, status, topics, rule, entry link, replaces and replaced-by), one page per topic under `docs/decisions/topics/` and the topic map in the decisions README. It also gives every dated Decisions row an anchor (`operations.md#d-33`) and a status mark with a link to what replaced or amended it. Row text is never changed.
- The package validator runs `decisions_index.py --check` (check `decision_index_in_sync`), so the tables, index and topic pages cannot drift. D-35's recording steps gain a final step: run `--write`.
- The generator fails on any table row whose cell count differs from its header (a short row used to be dropped from the index silently), and `scripts/test_decisions_index.py` covers it.
- The decisions README now opens with how to find the rule in force, and `docs/README.md` marks each folder as current or historical.
- Reason and evidence: the maintainer asked on 2026-11-29 for decisions and docs organised so agents and coordinators find the rule in one or two reads. About 390 rules sat in nine files, grouped by file but not by subject such as Tripo, game launches or usage.
- Authority: the maintainer's request and D-90. It widens no access, cost or scope, and no decision's meaning changed.

## 0.2.73, 2026-11-29, video standard and standing answers

- New page `VIDEO-STANDARD.md`: the maintainer's trailer and video standard (two acts, motion graphics, music proposed and approved, accepted models only in in-game footage with particles and sound, provider wording and the Tripo referral link, deliverables, delivery folder and tidying). The `prepare-promotion-release` skill points to it.
- `coordinate-sessions` skill: a "Standing answers" step. Each maintainer answer or standard is recorded and put where the next agent meets it before the turn ends, and briefs point there.
- Reason and evidence: the maintainer asked on 2026-11-29 that repeated questions, problems and standards never have to be gone through again (D-90). D-194, D-195 and D-196 were answered in one evening and had to be relayed lane by lane.
- Authority: the maintainer's request and D-90. It widens no access, cost or scope.

## 0.2.72, 2026-11-29, stopping a gated job on Windows

- CLAUDE.md, Delegation and parallel work: a Git Bash `kill` reaches a shell that waits on a native program only once that program ends. Stop the native child by its Windows PID, so the gate's trap releases the slot, then kill the shells above it and check again.
- Reason and evidence: the engineering lessons, "A killed devil run kept its slot and its shells (2026-11-29)".
- Authority: a technical default under D-18. It widens no access, cost or scope.

## 0.2.71, 2026-11-29, Setup's private bootstrap copy and conflicted PRs

- CLAUDE.md, External services: kit code that Setup runs as a private `python -I` copy loads its helpers from `--project-root`. A PR that shows no new run after a push is checked for a conflict with main first.
- Reason and evidence: the engineering lessons, "The 3D component never got ready through Setup, and a conflicted PR ran no CI (2026-11-29)".
- Authority: a technical default under D-18. It widens no access, cost or scope.

## 0.2.70, 2026-11-28, check ownership before moving a .work folder

- CLAUDE.md, Working environment, cleanup: before moving or deleting a `.work` folder, check that `.work/INDEX.md` names you as its owner and that no script, RESUME or STATUS file under `.work/` names its path.
- Reason and evidence: the engineering lessons, "A cleanup moved a live lane's inputs (2026-11-28)".
- Authority: a technical default under D-18. It widens no access, cost or scope.

## 0.2.69, 2026-11-28, slot pool priority and dead-slot clearing

- CLAUDE.md, Delegation and parallel work: reserve conflicts go by priority (tutorial, Rust, then 3D and ZIN, oldest waiting take first), a plain take's slot is cleared once its recorded pid is gone for 5 minutes, and `scripts/test_heavy_slot.sh` covers both.
- Reason and evidence: the engineering lessons, "The slot pool deadlocked and kept dead slots (2026-11-28)".
- Authority: a technical default under D-18, D-113 and D-153. It widens no access, cost or scope.

## 0.2.68, 2026-11-28, TaskStop leaves a waiting take alive

- CLAUDE.md, Delegation and parallel work: stopping a background task does not end its waiting take's child, so kill the tree by PID or let the job run or time out.
- Reason and evidence: on 2026-11-28 a Rust packet stopped two queued jobs with TaskStop. The orphaned takes took two slots at 03:25 and 03:29 with no job behind them, and blocked half the pool until 06:10.
- Authority: a technical default under D-18 and D-113. It widens no access, cost or scope.

## 0.2.67, 2026-11-27, one take for a job of several steps

- CLAUDE.md, Delegation and parallel work: a job of several steps that a game run must not split keeps one take across all its steps.
- Reason and evidence: the engineering lessons, "A game run cut into a build between its steps (2026-11-27)".
- Authority: a technical default under D-18 and D-113. It widens no access, cost or scope.

## 0.2.66, 2026-11-27, the Tripo turn waits for 8 GB free

- CLAUDE.md, External services, Tripo browser: `scripts/tripo-turn.sh take` now waits for 8 GB of free RAM (was 3).
- Reason and evidence: after a full PC restart on 2026-11-27, Tripo's Animate and Generate pages still froze Chrome, both times at about 3.6 GB free while other lanes ran. A fresh browser and GPU process did not help, so the free-memory floor was too low.
- Authority: a technical default under D-18 and D-114. It widens no access, cost or scope.

## 0.2.65, 2026-11-27, the tutorial path goes first in the pool

- CLAUDE.md, Delegation and parallel work: the pool keeps 1 slot for take texts starting `tutorial-path:`, checked before the Rust and ZIN reserves.
- Reason and evidence: memory left the pool few free slots on 2026-11-27, and the maintainer chose the order: the tutorial path, then Rust, then 3D and ZIN.
- Authority: maintainer decision D-153.

## 0.2.64, 2026-11-27, the Tripo turn waits for free memory

- CLAUDE.md, External services, Tripo browser: `scripts/tripo-turn.sh take` waits until 3 GB of RAM is free (`TRIPO_MIN_FREE_GB`) before it hands out the turn, and sessions close their own Tripo tabs before they release.
- Reason and evidence: the engineering lessons, "A frozen Tripo tab blocked every later Tripo page (2026-11-27)".
- Authority: a technical default under D-18, D-114 and D-151. It widens no access, cost or scope.

## 0.2.63, 2026-11-23, gated steps start first come, first served

- CLAUDE.md, Delegation and parallel work: the 3D lanes' gated steps start in the order they began waiting. `heavy-slot.sh kept` finds the gated step that asks, ranks it by its process start time among the waiting steps (cached for 15 s), and keeps it waiting while older steps fit the free slots.
- Reason and evidence: on 2026-11-23 about 25 gated steps waited at once with memory near the line. Every waiter took a slot in turn and ran its own PowerShell memory check every 15 s, so newer steps often started before ones that had waited since 18:00, and the checks themselves cost memory and CPU.
- Authority: a technical default under D-18 and D-113. It widens no access, cost or scope.

## 0.2.62, 2026-11-23, no obvious fault reaches the maintainer

- CLAUDE.md, Verification and handoff: before showing or relaying anything, check it against the accepted references and the anatomy of every figure, fix each obvious fault or send it back, and never show a known fault with a caption. A renderer's limit counts as a fault.
- Reason and evidence: the engineering lessons, "Obvious faults shown for review (2026-11-23)".
- Authority: maintainer decision D-144.

## 0.2.61, 2026-11-23, one game depot through Steam's console

- CLAUDE.md, On Windows only: the depot IDs of HOI4 per platform, and that the current Steam client opens its Console tab only when started with `-console`. `steam://open/console` does nothing.
- Reason and evidence: on 2026-11-23 the WSL copy moved to 1.20.0.0. The Linux and macOS binaries came from `download_depot`, which worked only after Steam was restarted with `-console`. Both manifests matched the public build.
- Authority: a technical note under D-18 and D-90. It widens no access, cost or scope.

## 0.2.60, 2026-11-23, a handover word keeps the game windows

- `coordinate-sessions`, Stop and error paths: when the maintainer asks the coordinator to pass a handover word such as "PC is yours" for him, it passes the word only within D-33. The Windows game waits until he has stopped using the PC, and the isolated WSL copy may run at any time on a virtual display.
- Reason and evidence: on 2026-11-23 at 18:45 a coordinator passed "PC is yours" to the Live Tools port worker as if it opened the Windows game at once. The maintainer corrected it five minutes later. The Windows game runs only once he is no longer at the PC. No game had started.
- Authority: D-33 restated. It widens no access, cost or scope.

## 0.2.59, 2026-11-23, reserved slots per group

- CLAUDE.md, Delegation and parallel work: a group keeps slots in the heavy-job pool while one of its takes waits (`.work/tripo-round4/reserves`). Rust keeps 2 for take texts containing `rust` or `cargo`, and ZIN keeps 1 for take texts starting `zin-lane:`.
- Reason and evidence: on 2026-11-22 the Rust packets waited behind six 3D steps with nothing compiled, and on 2026-11-23 four ZIN jobs, among them the maintainer's top priority of the day, waited the same way. A group's unfilled slots open to everyone as soon as none of its takes waits.
- Authority: a technical default under D-18 and D-113. It widens no access, cost or scope.

## 0.2.58, 2026-11-23, archive only your own family's sessions

- CLAUDE.md, Delegation and parallel work: archive only sessions your own family started, after reading the last report. A merged pull request does not mean a session is finished. Ask another family's lead to archive its own.
- Reason and evidence: one coordinator archived eight of another coordinator's working sessions on 2026-11-23. The story is in the engineering lessons. This replaces a first, wrong version of the rule about archives cascading through a shared folder.
- Authority: a technical default under D-18 and D-90. It widens no access, cost or scope.

## 0.2.57, 2026-11-22, root fixes in every lane

- CLAUDE.md, Keeping this guidance current: the D-90 rule holds in every lane and whatever a task first aimed at. A problem met while making production content is still fixed at its root in the shared kit or tool, so it cannot recur for the maintainer's mods or for public users.
- Authority: maintainer decision D-135, given through ZIN's lead.

## 0.2.56, 2026-11-22, green means checks for the head commit

- CLAUDE.md, External services: a pull request is green only when `gh pr checks` lists every required check as passed for its current head commit. "No checks reported" or a run without jobs is not green. Incident in the engineering lessons.

## 0.2.55, 2026-11-22, a pool of heavy-job slots

- CLAUDE.md, Delegation and parallel work: heavy jobs run in a pool of two slots (`scripts/heavy-slot.sh`, D-113), with `take --exclusive` for Windows game launches and quiet benchmarks. A 3D run takes no slot itself, because each `gated.sh` step takes one. Take only when the job is ready, check the take's exit code directly, release in a trap, and kill a stopped waiter's whole process tree.
- Reason and evidence: the single slot stalled the work of 2026-11-22 (a benchmark ran unheld, two holds sat idle, one lane lost every race). The story is in the engineering lessons.
- Authority: the maintainer allowed more heavy jobs at once (D-113). The pool's form is a technical default under D-18.

## 0.2.54, 2026-11-22, downloads need no approval

- CLAUDE.md, External services: agents download what their work needs without asking (D-112), into their own folder, read only, never run.
- Authority: maintainer decision D-112.

## 0.2.53, 2026-11-21, one script for the heavy-job slot

- CLAUDE.md, Delegation and parallel work: every session takes and gives back the heavy-job slot with `scripts/heavy-slot.sh`, which checks the hold file and the Blender lock together, checks the memory and disk lines and takes the slot atomically.
- Reason and evidence: two collisions on 2026-11-21, a benchmark rerun and a ZIN build each started while a Blender run held the lock. The story is in the engineering lessons.
- Authority: a technical default under D-18 and D-90. It widens no access, cost or scope.

## 0.2.52, 2026-11-21, one root command in WSL and the coordinator's model

- CLAUDE.md, Windows only: agents may drop the WSL file cache as root when memory blocks a heavy job and nothing runs in WSL, and they log it. Every other use of root still needs the maintainer's yes.
- CLAUDE.md, Delegation and parallel work: no worker session or subagent runs on Fable, and only the coordinator session may.
- Reason and evidence: D-96 and D-95, answered by the maintainer when a new coordinator session started.
- Authority: maintainer decisions. D-96 widens agent access by exactly one command, on the maintainer's word.

## 0.2.51, 2026-11-18, lessons go into the workflow for weaker models

- CLAUDE.md, Keeping this guidance current: each lesson goes into the shared workflow as a step, rule or check that a small model can follow, and workflow changes are tested with a small model when possible.
- Reason and evidence: D-90, stated by the maintainer on the night the 3D route was first tested end to end with a small model.
- Authority: a maintainer decision about how agents work. It widens no access, cost or scope.

## 0.2.50, 2026-11-18, detailed work and no simplifying without consent

- CLAUDE.md, Verification and handoff: work stays detailed, nothing is simplified without the maintainer's consent, and a pass is checked against the input it used before it is relayed.
- Reason and evidence: D-87 and D-88. Three 3D type passes had come from simpler redraws of their subjects. The story is in the engineering lessons.
- Authority: a maintainer decision that narrows what agents may do. It widens no access, cost or scope.

## 0.2.49, 2026-11-18, the WSL VM gives its file cache back

- CLAUDE.md, Windows: a job that reads large files in WSL releases them from the file cache as the ordinary user when it ends. Dropping the whole cache as root needs the maintainer's yes.
- Reason and evidence: on 2026-11-18 the VM held 6.6 GB of file cache with no job running, which closed the memory gates of the 3D lane and of ZIN's capture. The story is in the engineering lessons.
- Authority: engineering guidance only. It widens no access, cost or scope.

## 0.2.48, 2026-11-15, scoped tool calls, bounded model text and the 4.18.0 re-pin

- CLAUDE.md, Agent runtime rules: scope each Agent Tools call to a file or a tree, start the server with every profile on and run the whole `factory-hoi4-tools` crate against the real server after a profile or pin change, and bound text a model wrote before a page shows it.
- CLAUDE.md, Windows: a test database on `--tmpfs` gets at least 3 GB for a full workspace run.
- Reason and evidence: the S04 browser runs of 2026-11-14 and 2026-11-15 and the re-pin to Agent Tools 4.18.0. The stories are in the engineering lessons, and the results in `evidence/S04/checks.json`.
- Authority: engineering guidance only. It widens no access, cost or scope.

## 0.2.47, 2026-11-14, Docker Desktop stays up and the client check has a WSL fallback

- CLAUDE.md, Working environment: when Docker is down the client check runs in WSL from a copy of `web/`. On Windows, Docker Desktop is left running once it is up.
- Reason: a `docker desktop stop` left a socket file that Windows would not delete, and the next start crashed. The story is in the engineering lessons.
- Evidence: the S04 browser pages passed `npm run check` in WSL on 2026-11-14 (96 tests and the build).
- Authority: engineering guidance only. It widens no access, cost or scope.

## 0.2.46, 2026-11-14, local tests run under a memory cap and a timeout

- CLAUDE.md's verification section gained one rule: local tests run under a memory cap and a timeout, and a loop-driven test uses a fake clock and an iteration cap, never a mock object with a real clock. The maintainer approved the rule.

Evidence: the Live Tools incident of 2026-11-14 in the [engineering lessons](ENGINEERING-LESSONS.md), fixed in HOI4-Live-Tools pull request 68. Rollback: revert this commit and regenerate.

## 0.2.45, 2026-11-13, cancel-safe worker writes and a recovery-test race

- CLAUDE.md's agent runtime rules gained three lines: whole frames go through a writer task that owns the worker's stdin, a dropped `run_turn` is followed by `cancel`, and a test that kills the host mid-turn waits until the replay server has the request.
- The Agent Tools re-pin rule now includes classifying every listed tool in a profile or in `AGENT_TOOLS_WITHHELD` (issue #6).

Evidence: issues #13 and #6, `crates/agent/tests/worker.rs` and `crates/server/tests/agent.rs`, and the [engineering lessons](ENGINEERING-LESSONS.md). Rollback: revert this commit and regenerate.

## 0.2.44, 2026-11-09, detach side sessions before a coordinator archives itself

- `coordinate-sessions` now says the old coordinator detaches its side sessions with `detach_session` before it archives itself, because archiving a session also archives its finished side sessions.

Evidence: the 2026-11-09 handover to a new coordinator. Rollback: revert this commit and regenerate.

## 0.2.43, 2026-11-09, hoi4-imagegen-mcp is no longer a fork (D-54)

- CLAUDE.md's pull request rule now applies to every repository and records that hoi4-imagegen-mcp was recreated as a non-fork with renumbered issues and PRs.

Evidence: the maintainer asked for the repository to be their own with the same name (D-54). Rollback: revert this commit and regenerate.

## 0.2.42, 2026-11-09, explicit repository for pull requests in a fork

- CLAUDE.md now says to pass `--repo` and `--base` to `gh pr create` in a forked repository such as hoi4-imagegen-mcp.

Evidence: on 2026-11-09 a PR meant for hoi4-imagegen-mcp was opened on its upstream parent and closed at once. Rollback: revert this commit and regenerate.

## 0.2.41, 2026-11-09, effort stays at high or below (D-53)

- CLAUDE.md and `coordinate-sessions` now say no session or worker runs above high effort, and a coordinator lowers any it finds above high.

Evidence: the maintainer asked that work not start on Opus at extra high effort and that each session use a fitting model and effort (D-53). Rollback: revert this commit and regenerate.

## 0.2.40, 2026-11-08, gptimage for page mockups (D-52)

- CLAUDE.md and `ui-design-iteration` now allow the general `gptimage` tool for HOI4 Factory page and UI mockups, one request at a time and never while hoi4-imagegen is generating, with game assets still only from hoi4-imagegen. The skill also says to pass a real game render as the reference when a page shows a game surface.

Evidence: hoi4-imagegen has no family for a web page, and the maintainer allowed gptimage for mockups (D-52). Rollback: revert this commit and regenerate.

## 0.2.39, 2026-11-08, CLAUDE.md slimmed (D-42)

- CLAUDE.md keeps every rule as a short line. Dated incident stories, measurements and one-time history moved to the new [engineering lessons](ENGINEERING-LESSONS.md), which says which rule each story belongs to. CLAUDE.md links to it from its opening paragraph and from the section on keeping the guidance current, which now says to put new stories there.
- No rule was added, removed or widened. The "(learned in S03)" heading suffix and the dated asides moved with their stories.

Evidence: a diff audit of the old and new CLAUDE.md (every removed clause is a story, a date or a measurement, and each is in the lessons file). Rollback: revert this commit and regenerate.

## 0.2.38, 2026-11-08, S04 lessons on Agent Tools, Windows Git and formatting

- CLAUDE.md now says a rewrite Agent Tools answered with `status: "blocked"` is a refusal even without an error flag, lists the files to change together when the Agent Tools release is re-pinned, and says to isolate `HOME`, `APPDATA` and the `XDG_*` folders when running Agent Tools by hand.
- Windows notes: Git over HTTP stalls after a `401` until the caller's timeout, the host's npm 12 needs a `package-lock.json` copy of a shipped shrinkwrap, and heredocs with apostrophes can break the Bash tool.
- Verification note: the Rust code is not rustfmt-clean, so format only your own new files.

Evidence: in S04 a blocked rewrite was first recorded as applied (fixed in `focus/session.rs` with a regression test in `tests/focus.rs`), the fake GitHub's 401 made a test wait 178 s per call, and `cargo fmt -p factory-server` rewrote twelve untouched files. Rollback: revert this commit and regenerate.

## 0.2.37, 2026-11-08, review of how the work is run

- Decisions now live per project under `docs/decisions/`, each file with an in-force list, and IDs continue as one global D- sequence (D-35). CLAUDE.md's reading order and recording rule point there. The two older records carry a history banner.
- CLAUDE.md's game rule is one standing window instead of a growing list of dated nights (D-33): Windows any night 00:00 to 06:00 through one runner, the WSL copy any time, never the Mac.
- The coordinator line no longer says to keep about six sessions live, which contradicted D-31 (D-34). It now names the usage reserve (D-39).
- A release rule (D-40) and the new skill `prepare-promotion-release` (D-40, D-43, D-49).
- `coordinate-sessions` checks usage at each check-in (D-39) and slows to every three hours when all sessions are idle (D-48).
- New brief `docs/06-agent-handoffs/GOAL-MACOS-CHECKS.md` for the macOS-only checks (D-47), and the plan `docs/09-planning/NEXT-STEPS-2026-11.md`.

Evidence: a review session with the maintainer on 2026-11-08 found the game rule listing five past windows with a 09:00 and 06:00 mismatch, the session cap contradiction, about 150 decisions in two mixed tables with expired and replaced entries unmarked, and PACKAGE_STATUS still saying S04 was not authorized. The maintainer answered five rounds of questions (D-33 to D-49).

## 0.2.36, 2026-11-08, a coordinator workflow for large multi-session work

- New maintainer-only skill `coordinate-sessions` (D-32): one coordinator session, an hourly check-in, a private status page fed by one JSON snapshot, messaging limits between sessions, and handovers to a fresh coordinator or restarts of running sessions at their break points.

Evidence: on 2026-11-08 the first coordinator's context grew too costly, a new coordinator took over from a written note, built the status page and found that running sessions cannot be moved under a new parent and that the app pauses cross-session messages after about ten. Rollback: revert this commit and regenerate.

## 0.2.35, 2026-11-08, a Live Tools acceptance window

- CLAUDE.md's in-game exceptions now include D-30: from 18:00 on 2026-11-08 to 06:00 on 2026-11-09 one named runner may start the Windows game through HOI4 Live Tools for its release acceptance.

Evidence: the maintainer approved the window because the Live Tools release process requires a passing live acceptance run. Rollback: revert this commit and regenerate.

## 0.2.34, 2026-11-08, HOI4 images come from hoi4-imagegen only

- CLAUDE.md now says every HOI4 image is made with hoi4-imagegen, never the general `gptimage` MCP, because only hoi4-imagegen paces the shared ChatGPT sign-in across processes.

Evidence: OpenAI revoked the sign-in at 15:29 UTC on 2026-11-08 while both tools generated at once. Rollback: revert this commit and regenerate.

## 0.2.32, 2026-11-08, a ZIN static-model check window

- CLAUDE.md's in-game exceptions now include D-29: from 2026-11-08 to 2026-11-09 one named session may start the isolated WSL Linux copy with ZIN loaded to check three ZIN static models, never the Windows game.

Evidence: the maintainer approved fixing the Castle of Yeldenne, the Golden Court of Parim and the Galley of Aenor and checking them in game. Rollback: revert this commit and regenerate.

## 0.2.31, 2026-11-08, keep the desktop app under its memory limit

- CLAUDE.md now says a coordinator runs long work as separate sessions rather than background subagents in its own process, keeps about six sessions live, archives finished ones, and resumes paused sessions after a crash.

Evidence: the desktop app restarted five times on 2026-11-08. Its log showed process memory at 11.5 GB across about ten sessions, governor evictions under critical memory pressure, and a 1 GB transcript being tail-loaded. Rollback: revert this commit and regenerate.

## 0.2.30, 2026-11-06, stop only your own processes

- CLAUDE.md's clean-up rule now says to stop only processes you started, matched by PID or your own session folder, never by a broad command-line pattern.

Evidence: the trailer session stopped its own render by matching any `blender.exe` whose command line contained "scratchpad", and also stopped two other sessions' background Blender jobs. Rollback: revert this commit and regenerate.

## 0.2.29, 2026-11-06, a Live Tools game window and development stays on Windows

- CLAUDE.md's in-game exceptions now include D-24: one runner session may start the game from 00:00 to 09:00 local on 2026-11-07 for the HOI4 Live Tools checklist, under the same limits as the earlier nights.
- The decision record adds D-25: HOI4 Factory development, S04 included, stays on the Windows PC and does not move to the Mac.

Evidence: the Live Tools session merged its DLC prepare step, launch fixes and four check tools, all tested offline only, with ten in-game checks left. The maintainer chose tonight for them and said S04 starts on Windows. Rollback: revert this commit and regenerate.

## 0.2.28, 2026-11-06, merges and pushes need no asking

- CLAUDE.md's routine-steps rule now records D-23. Agents merge and push without asking the maintainer, in every repository the work touches, mods included, and also for configuration changes a recorded decision approved. The D-18 limits stay.

Evidence: a Chaos Redux session left a decision-approved configuration PR for the maintainer to merge, and the maintainer said not to ask again for merges or pushes. Rollback: revert this commit and regenerate.

## 0.2.27, 2026-11-06, kit changes can break every Setup install

- CLAUDE.md now says that HOI4 Mod Setup installs from kit `main`, so a kit PR that moves or rewrites files with Setup component markers, or changes the package manifest, must pass Setup's offline acceptance or the kit's Setup-reading test before it merges.

Evidence: kit #82 (context budget) left `hoi4-project-rules` references `mcp-usage.md` and `skill-routing.md` ending with an unterminated optional block for `workflow.live_tools` and `workflow.live_testing`. Setup's component adapter refused them, so every install of kit `main` failed, the released Setup 0.9.2 included. The kit's own CI passed. Kit #85 removed the dangling markers and added a test that reads every tracked file the way Setup does. Rollback: revert this commit and regenerate.

## 0.2.26, 2026-11-06, provisional design choices and opening the lab

- The `ui-design-iteration` skill now covers provisional picks when the maintainer asks that work go on without approval, and says to list them in chat in the lab's order with the lab's letters.
- It also says to start the dev server and confirm the page before sending the maintainer to the lab. The Docker npm script runs only from Git Bash or zsh, and a lagging shared checkout is served from a worktree at `origin/main`.

Evidence: on 2026-11-06 the maintainer ran the dev server command in PowerShell and nothing opened. The shared checkout was 18 commits behind `origin/main` and lacked the lab work, and the chat summary listed the four provisional pages in the reverse of the lab's order. Rollback: revert this commit and regenerate.

## 0.2.25, 2026-11-06, look at visual work before calling it done

- CLAUDE.md now says visual work is finished only after it has been rendered at the viewer's size and in close-up, looked at, and reviewed by a fresh-context reviewer that sees only the images and the quality bar. Passing numeric checks is not evidence that it looks right.

Evidence: on 2026-11-06 the 3D units trailer's first cut showed seven ZIN units that had passed every geometry check with 0 errors, next to existing Chaos Redux units. The maintainer saw holes in the meshes and deformed animations in both at first glance, and said the models are nowhere near acceptable. Rollback: revert this commit and regenerate.

## 0.2.24, 2026-11-06, no bare Python REPL

- CLAUDE.md now says never to start Python without a script, `-c` or `-m`, and to look for large task output files under the Claude temp folder first when C: suddenly fills.
- `scripts/py.sh` refuses to run with no arguments and sets `PYTHON_BASIC_REPL=1`.

Evidence: at 07:39 on 2026-11-06 a background task's Python 3.13 REPL, started without a console, looped one `_pyrepl` WinError traceback into a 50 GB output file and left C: with 2.2 GB free. The 3D session found it when its writes were about to fail. Deleting the file brought C: back to 52 GB. Rollback: revert this commit and regenerate.

## 0.2.23, 2026-11-06, one decision at a time in the design lab

- The skill's image step now paces generation: one image at a time, 10 to 20 seconds apart, a longer wait after an error, and a stop when the account is signed out (W5-5).
- The `ui-design-iteration` skill now has a review step: the lab's front page shows only the one open decision as large lettered options, a full-screen in-page viewer switches options with the arrow keys, and decided questions move to an archive page.

Evidence: the maintainer found the mixed page of every generated image confusing and asked for a simple review with arrow-key switching, 2026-11-05.

## 0.2.22, 2026-11-05, the maintainer's ratings stay private

- CLAUDE.md now says the maintainer's own ratings and review verdicts stay in private notes. Public repositories, docs, test fixtures, release notes and videos state the resulting rule instead of quoting, citing or attributing them.

Evidence: on 2026-11-05 the maintainer said their gallery ratings must not appear in public-facing docs. The same day a public hoi4-imagegen pull request carried a test fixture labelled with their verdicts and a private notes path, and the trailer's sources doc described their ratings. Rollback: revert this commit and regenerate.

## 0.2.20, 2026-11-05, clean up after yourself

- CLAUDE.md now says every session and agent cleans up before it reports a task done: merged worktrees and their Rust build copies, renders, probe output, logs, archives, test containers and one-off Docker images, and its own clones and builds inside WSL. It notes that space freed inside WSL or Docker returns to C: only after a compaction, and that shared Docker images, build cache and volumes need the maintainer.
- The `delegate-parallel-work` skill adds the same cleanup rule to every brief.

Evidence: on 2026-11-05 C: had 7.2 GB free, three days after a cleanup left 165 GB. Measured causes were 45 GB of Steam and the game in Ubuntu, 17 GB of Docker build cache, 8.7 GB of WSL crash dumps from a packaged Electron test, and Rust build copies left by finished worktrees. Deleting the dumps and build entries older than two hours freed 41.5 GB. Rollback: revert this commit and regenerate.

## 0.2.18, 2026-11-02, image-first UI design

- The `ui-design-iteration` skill now starts every page and asset from the image model: page mockups first, then icons, logo and mascot poses, with one master image as the reference for consistency and fresh prompts when the maintainer asks for new ideas. Code then matches the chosen image. It also points to fixture mode and `web/scripts/lab-screenshots.mjs` for before and after captures, notes the maintainer's preference for minimal screens, and explains Vitest worker start timeouts on a saturated host.
- CLAUDE.md notes that the Docker dev server polls for edits on Windows and should be stopped for client tests on a loaded machine.

Evidence: maintainer instructions in the UI design track session on 2026-11-02. A mockup set, an icon set, logo rounds and 15 consistent mascot poses were produced this way. Vitest workers timed out at 60 seconds while the host CPU was at 100% with 2.3 GB free.

## 0.2.19, 2026-11-05, the second in-game night moves

- CLAUDE.md's game-launch rule now places the second window from 00:00 local on 2026-11-06 (D-22), because the D-20 night never ran after sessions stopped on 2026-11-02.

Evidence: maintainer decision D-22 of 2026-11-05. Rollback: revert this commit and regenerate. Remove both exceptions once the window has passed.

## 0.2.18, 2026-11-02, shared-checkout pushes and the DeepSeek key

- CLAUDE.md's delegation section now warns that pushing `main` from a shared checkout publishes every local commit on it, and says to give committing sessions their own worktrees or to check `git log origin/main..main` first.
- CLAUDE.md's model-provider line now names the DeepSeek key and model used for live checks of the OpenAI-compatible profile (D-21).

Evidence: on 2026-11-02 the coordinating session's decision pushes, and the Discord session's push, published the UI design track's local commits `535205b` and `5515988`. The same day the compatible adapter was verified live on DeepSeek (`evidence/S03/live-deepseek-compat/`). Rollback: revert this commit and regenerate.

## 0.2.17, 2026-11-02, model and effort for new sessions

- CLAUDE.md's delegation section now says that a new Claude Code session starts on Sonnet at medium or high effort, and on Opus at medium effort for harder tasks, instead of inheriting the starting session's model and effort.

Evidence: maintainer preference stated to the coordinating session on 2026-11-02. Rollback: revert this commit and regenerate.

## 0.2.16, 2026-11-02, a second in-game night

- CLAUDE.md's game-launch rule now names two exceptions: D-19 for the night of 2026-11-01 to 2026-11-02, and D-20 from 00:00 local on 2026-11-03 for the checks the first night missed. Both windows end with no new launch after 09:00 local, and the rule applies again outside them.

Evidence: maintainer decision D-20 of 2026-11-02, relayed by the coordinating session. Rollback: revert this commit and regenerate. Remove both exceptions once the second window has passed.

## 0.2.15, 2026-11-02, read a mod's own rules before an in-game check

- CLAUDE.md now says to read another project's CLAUDE.md or AGENTS.md before asking for an in-game check that loads its mod, and to follow its rules.

Evidence: on 2026-11-02 the Meshy 3D session asked the in-game runner to place five ZIN units in game. ZIN's own rules forbid launching or capturing the game with ZIN loaded, and that was only noticed afterwards. Rollback: revert this commit and regenerate.

## 0.2.14, 2026-11-01, one-night in-game window

- CLAUDE.md's rule that agents never start the game now names one exception (D-19): on the Windows PC during the night of 2026-11-01 to 2026-11-02, one runner session may start it through HOI4 Live Tools, one instance at a time, with no new launch after 09:00 local on 2026-11-02, restoring the user-folder files a launch rewrites. The rule applies again after the window.

Evidence: maintainer decision D-19 of 2026-11-01, relayed by the coordinating session. Rollback: revert this commit and regenerate. Remove the exception text once the window has passed.

## 0.2.13, 2026-11-01, routine steps need no approval

- CLAUDE.md now lets agents merge pull requests for authorized work once every required check is green and push the commits that finish authorized work, without waiting for the maintainer. Only true blockers wait: a sign-in or credential, money, access only the maintainer holds, the Mac and in-game checks. The rules against skipping failing checks, force pushes, lost work, new spending, starting the game and touching Docker Desktop are unchanged.

Evidence: maintainer decision D-18 of 2026-11-01, relayed by the coordinating session. Rollback: revert this commit and regenerate.

## 0.2.12, 2026-11-01, autocrlf covers the checkout too

- CLAUDE.md now says `-c core.autocrlf=false` must cover worktree creation and sparse-checkout changes, not only the commit. It also says never to use `commit -a` in another repository, and to check `git diff --ignore-cr-at-eol --stat` before committing. It notes two Git Bash quirks: `grep` hides CR bytes, and `rev:path` arguments get rewritten.

Evidence: Chaos Redux #4 (ce260deb1c) stored 119 files as CRLF blobs. They were checked out CRLF by `git sparse-checkout add` under the system `core.autocrlf=true`, then staged by `git -c core.autocrlf=false commit -a`. Chaos Redux #5 (082247083b) restored the LF blobs and changed line endings only. Rollback: revert this commit and regenerate.

## 0.2.11, 2026-11-01, agents never start the game

- CLAUDE.md now says agents never start Hearts of Iron IV on the maintainer's machines. In-game checks go to the HOI4 Live Tools MCP or the maintainer, with an exact list of what to check.

Evidence: a session launched the game on the maintainer's machine on 2026-11-01, and the maintainer set the rule (D-17). Rollback: revert this commit and regenerate.

## 0.2.10, 2026-11-01, issues in every repository

- The `track-issues` skill now files each problem in the repository it belongs to (hoi4-factory, hoi4-agent-tools, the kit, HOI4 Mod Setup or hoi4-imagegen-mcp), with an owner and a "Done when" check, and closes it only with proof. It no longer forbids issues on the upstream repositories. The rule against secrets and private paths is unchanged.

Evidence: maintainer decision of 2026-11-01, relayed by the planning session. The 15 live-test problems are hoopsmc/hoi4-agent-tools#57 to #71. Rollback: revert this commit and regenerate.

## 0.2.9, 2026-11-01, decisions as statements of intent

- CLAUDE.md now says to write each maintainer decision as a clear, complete statement of intent in our own words, not a verbatim quote. The maintainer asked for it after A1-1, FR-5 and Q-1 were first recorded as quotes, and those entries were rewritten in the same change.

Evidence: maintainer request relayed by the parent session on 2026-11-01. Rollback: revert this commit and regenerate.

## 0.2.8, 2026-10-31, run the target repository's CI list before pushing

- CLAUDE.md now says to run another repository's own CI steps locally before an approved push to it. The kit's wiki follow-ups were pushed after seven hand-picked checks passed, and the kit's Validate workflow then failed on the quality complexity ratchet, which only `check.py full --only ... quality` runs. The fix (`aa09a0c` in the kit) moved three checks into helpers without touching the baseline.

Evidence: kit Validate run 41229595759 failed on `4261df9` because `verify` had a complexity of 55 against a recorded baseline of 50, and the same check passed locally after the fix. Rollback: revert this commit and regenerate.

## 0.2.7, 2026-10-31, deep clones on Windows

- CLAUDE.md notes that cloning a deep repository into the long session scratchpad path fails on Windows with "Filename too long", and that cloning inside a Linux container with the checkout mounted read-only works and doubles as a fresh-checkout Linux run.

Evidence: the W1 kit synchronization work of 2026-10-31. A `git clone` of the Agentic kit into the scratchpad failed on the skill asset paths, and the same clone inside `python:3.13-slim` ran the 31 synchronization tests. Rollback: revert this commit and regenerate.

## 0.2.6, 2026-10-25, issue tracking

- New skill `track-issues`. Problems that cannot be fixed in the current session become GitHub issues on `hoopsmc/hoi4-factory`, each with evidence, the reason and an acceptance check, and are later closed with `Fixes #N` and test results. Everything else is fixed in the session. CLAUDE.md has an "Issues" section, the generator and validator list the skill, and the repository has the labels `blocked`, `verification`, `backlog` and `stage:SNN`.
- New `scripts/audit-deps.sh` for the dependency scan, with ignores and their reasons in `.cargo/audit.toml`.

Evidence: issues #2 to #11 and the S03 handoff's follow-up section. Rollback: revert this commit and regenerate.

## 0.2.5, 2026-10-25, S03 agent runtime

- CLAUDE.md has a new section, "Agent runtime rules (learned in S03)". It covers:
  - Anthropic tool-schema conditioning: top-level combinators, and strict-mode keywords and combinators.
  - The lease heartbeat, tied to its owner with an abort-on-drop guard.
  - Biased selects, so a request goes out before a cancel is acted on.
  - REPEATABLE READ snapshots for answers that combine several tables, and one transaction for an attempt's end and its task's next state.
  - Tool calls deferred on pause.
  - Real SHA-256 values in ledger hash fields.
  - Worker test faults passed through the launcher environment.
  - An init process for containers whose PID 1 is our own binary.
  - The two Node runtimes in the server image.
- CLAUDE.md's delegation section and the `delegate-parallel-work` skill say how to run crate packets in parallel. The parent commits empty crate skeletons first, writes the integration API into each brief (saved as a file the agent reads), and keeps the composition that spans crates.
- `scripts/linux-tests.sh` runs its container with `--init`, and the server service in `compose.yaml` sets `init: true`.

Evidence: [S03 learning review](../../evidence/S03/learning-review.md) (S03-L01 to S03-L11) with the tests named there. Rollback: revert this commit and regenerate.

## 0.2.4, 2026-10-25, Windows and macOS development

- CLAUDE.md's working environment now covers both development machines, Windows 11 and macOS on Apple Silicon, with shared rules first and per-platform quirks after them. The Python, Compose and disk-check commands are the same on both.
- New `scripts/py.sh` runs the Python scripts with Python 3.11 or newer and `PYTHONUTF8=1` on either machine. Every guide, skill body and goal prompt uses it in place of `py -3.13` or `python`.
- New `scripts/compose.sh` resolves the game folder from the machine's Steam libraries, so one `.env` works on both machines. The setup guide and `compose.yaml` use it.
- Shell scripts are committed with the executable bit. macOS refused to run `scripts/linux-tests.sh` and `web/scripts/docker-npm.sh` without it.
- The first macOS run found that an uploaded repository with `include.path = /etc/passwd` was reported as not a repository instead of unsafe config, because Git follows includes while it discovers a repository and that file exists on macOS and Linux. `GitRepo::config_findings` now reads `.git/config` without discovery, and a platform-independent regression test covers it.

- New `scripts/setup-local.sh`: one command per machine that asks for the Anthropic key, the GitHub client secret and the App key file, saves them in `.env`, the shell profile (or a Windows user variable) and `.work/github-app/`, then starts and checks the stack. CLAUDE.md and the setup guide point to it.
- CLAUDE.md notes that Docker Desktop on the Mac can hang with its VM unreachable until it is restarted, and the setup guide notes a one-time `scripts/compose.sh pull` when a fresh machine reports `No such image`.

Evidence: the macOS session of 2026-10-25 on Apple Silicon. `cargo test --no-fail-fast --workspace --exclude factory-runtime-probe` passed 384, failed 0, ignored 8 (live) on macOS against PostgreSQL 17.6, and the same on Linux through `scripts/linux-tests.sh`. The web checks passed (63 tests and the build). `scripts/compose.sh up -d --build --wait` found the game in the Mac's Steam library, `/readyz` reported `status: ok` with the game reference available and read-only, and `scripts/live_flow.py` completed every step through apply with one real `claude-haiku-5-5` analysis call (the server does not report token counts). Rollback: revert this commit and regenerate.

## 0.2.3, 2026-10-25, UI design track

- New skill `ui-design-iteration` for designing client pages from working variants that the maintainer chooses in a development-only design lab, by maintainer decision ADR-025. Generator, validator, CLAUDE.md and the instruction map list it.
- New goal prompt [GOAL-UI](../06-agent-handoffs/GOAL-UI.md) for the interactive design session that runs after S03.

Evidence: the maintainer's answers of 2026-10-25 recorded as ADR-025. Rollback: revert this commit and regenerate.

## 0.2.2, 2026-10-25, S02 handoff

- New [developer setup guide](DEVELOPER-SETUP.md) for a fresh machine, with `.env.example` and a readiness checklist. CLAUDE.md links it.
- `scripts/linux-tests.sh` is self-contained: it builds `docker/test-runner.Dockerfile` (Rust 1.97.1, git, Debian Node) and starts its own database when `FACTORY_TEST_ADMIN_URL` is unset.
- CLAUDE.md: run workspace tests with `--no-fail-fast`, because `cargo test` stops at the first failing test binary, and treat failures on a nearly full disk as suspect.
- CLAUDE.md: assert pinned upstream behavior against `SETUP_PIN` instead of fixed values, and rerun the whole workspace after a pin change. The Linux test note now names the self-built test image.
- The server image now builds the browser client in a pinned Node stage and serves it from `FACTORY_WEB_DIST`.

Evidence: [S02 learning review](../../evidence/S02/learning-review.md) and [checks](../../evidence/S02/checks.json). Rollback: revert this commit and regenerate.

## 0.2.1, 2026-10-24, S02 finish

- CLAUDE.md gained three tool quirks found while finishing S02: apply gates run on Linux through `scripts/linux-tests.sh` (Setup's readiness and Node trust differ by platform), Setup's source client must be built and dropped off the async runtime, and Python heredocs with backslashes can fail silently in this shell.

Evidence: the S02 finish session. Rollback: revert this commit and regenerate.

## 0.2.0, 2026-10-24, self-maintained guidance (ADR-024)

- CLAUDE.md is now the canonical instruction file and AGENTS.md its generated byte-identical copy. The validator and `sync_skills.py --check` fail on any difference.
- CLAUDE.md gained the rules learned so far: the low-friction product stance, Windows and Git line-ending handling, the shared Cargo build cache and disk limits, never restarting the maintainer's Docker Desktop, worktree creation from the repository root, subagents returning Markdown as text, model choice for subagents, GitHub test-repository and allowlist rules, pre-approved upstream pull requests and Anthropic probe use, and asking questions up front.
- New skill `delegate-parallel-work` for worktrees, subagent briefs, merging and cleanup.
- `capture-engineering-lessons` now applies lessons directly and creates skills, keeping only the authority limit.

Evidence: the S01 and S02 sessions of 2026-10-24 and the maintainer's instructions recorded in ADR-021 to ADR-024. Rollback: revert this commit and regenerate.

## 0.1.3, 2026-10-24, S01 handoff

- S01-L06, promoted automatically under ADR-023: classify provider quota on error type and code. OpenAI exhausted credit (429, `insufficient_quota`, `credit_balance_exhausted`) is a non-retryable quota stop. Destination: SPEC-002. Test: `live_credit_exhausted_is_quota_not_retryable`, passing on 2026-10-24.
- `validate-stage` and `capture-engineering-lessons` became agent-invocable and `start-implementation-stage` and `audit-hoi4-integrations` stayed maintainer-only, by maintainer decision ADR-023. Generator and validator changed together.
- The package validator now expects REQ-001 through REQ-050, after ADR-022 added the two memory requirements.
- 22 other S01 candidates are recorded under `engineering/knowledge/candidates/` and are not accepted. Nine wait for a regression test, nine are captured only, one is rejected and three were applied by maintainer decision.

Evidence: [S01 learning review](../../evidence/S01/learning-review.md) and [checks](../../evidence/S01/checks.json). Rollback: revert the S01 commit.

## 0.1.2, 2026-10-24, maintainer revision and repository setup

- The package validator now expects REQ-001 through REQ-048, after the maintainer decisions added three requirements.
- The README says to set `PYTHONUTF8=1` on Windows. Without it the validator reads files in the locale encoding and fails on UTF-8 text. This was observed with Python 3.13 on Windows 11. The default `python` on that machine was 3.9, which also lacks `tomllib`.
- Added `.gitattributes` to keep text files LF. Python text-mode writes and some editors on Windows converted whole files to CRLF during the revision.
- Distribution-mode validation no longer matches the revised files. The frozen manifest describes the original v02 package, kept as the first commit.

Evidence: validator runs recorded in the revision session, the [maintainer decision record](../02-architecture/maintainer-decisions-2026-10-24.md) and the repository history. Scope: planning tooling and repository hygiene. No runtime, provider or game result is implied.

## 0.1.1, 2026-10-23, working project layout

- Organized the project under one stable `hoi4-factory/` root with all planning documentation in `docs/` and maintenance utilities in `scripts/`.
- Updated project entry points and stage handoffs to use the extracted folder directly.
- Rebased canonical workflow links when generating client copies, because canonical sources and generated skills now have different directory depths.
- Separated frozen distribution validation from explicit working-tree checks so ordinary implementation files do not invalidate the planning check.

Evidence: [project layout review](../05-verification/PROJECT-LAYOUT-REVIEW.md), the updated scripts, the regenerated skill manifest and the current package verification receipt. Scope: file organization and navigation. No runtime, provider or game result is implied.

## 0.1.0, 2026-10-23, planning starter

- Added shared AGENTS authority with explicit Claude import.
- Added four canonical workflow bodies with Claude, required Codex and current `.agents` discovery projections.
- Added complete 196-field source configuration mapping and dormant MCP definitions.
- Recorded client discovery and schema compatibility findings from current official documentation.
- Added candidate review, counterexample, applicability, expiry and rollback rules.

Evidence: [migration report](CONFIG-MIGRATION-REPORT.md), [instruction map](SKILLS-AND-INSTRUCTION-MAP.md), and [package quality review](../05-verification/PLANNING-PACKAGE-QUALITY-REVIEW.md). Status: planning artifact authored and structurally checked as recorded by package QA. No client load, model trigger, MCP runtime or game result is implied.

## Future entry format

Record date and revision, candidate ID, changed guidance, reason, affected clients and versions, actual evidence, reviewer and authority, compatibility impact, superseded guidance and rollback revision. If a stage yields no reusable lesson, record that in its learning review instead of adding a ceremonial changelog entry.

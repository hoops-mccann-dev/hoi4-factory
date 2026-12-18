# Evidence and research log

> Superseded (2026-12-04, D-222). Decisions taken from this report are in [decisions in force](../decisions/README.md). Current findings live in the per-area findings registers, and the one for game tooling is [the last section](#findings-register-game-tooling) of this file. Agents read those, not the report above it.

Date: 2026-10-23. This log distinguishes supplied-source reading, external source inspection, actual investigative checks and proposed product verification. It is not a transcript of every retrieval call.

## Mandatory supplied-source gate

The supplied source protocol was read before substantive research. All available Project Source archives and nested archives were inventoried and safely extracted into a temporary audit workspace. The resulting coverage was 199 file occurrences, including 194 text occurrences and five archive occurrences. Four distinct archives contained duplicate distributions of some material.

Deduplication used both SHA-256 and full byte equality. The 194 text occurrences resolved to **152 distinct text contents, totaling 3,286,648 bytes**. Those contents were divided into **250 deterministic reading chunks**. Every chunk was fully displayed and read by one of four readers before external research began. Truncated retrieval attempts were repaired by complete smaller reads before completion was recorded.

| Reader assignment | Distinct text contents | Bytes | Full chunks |
|---|---:|---:|---:|
| Root | 17 | 746,213 | 46 |
| Reader A | 45 | 846,606 | 69 |
| Reader B | 45 | 847,247 | 68 |
| Reader C | 45 | 846,582 | 67 |
| Total | 152 | 3,286,648 | 250 |

This is a collaborative full-read assertion. It does not claim that every reader personally read all 152 contents. The union of assigned chunks is exactly 1 through 250, without gaps or overlapping ownership. No unsafe archive member or extraction error was recorded. [Machine-readable coverage](supplied-source-coverage.json)

The archive contains coverage metadata and hashes, not copies of the user's supplied mod content. A future reviewer can match an authorized source against its recorded hash without distributing that material here.

## How supplied guidance affected this plan

| Supplied evidence or conflict | Resolution in this package |
|---|---|
| Chaos Redux-style master goals, specs, stage packets and continuation conventions | Adopt explicit source truth, bounded ownership, exit gates, evidence and self-contained handoffs |
| Old and newer instruction layouts | Prefer the newer dated canonical .claude sources where they supersede older examples, while preserving actual current target-repository precedence |
| Old mandatory render/retry language versus newer bounded-tool guidance | Keep bounded attempts and honest limits when an optional tool is unavailable |
| Preview language that could imply exact game fidelity | Separate source renders, static checks, simulations and actual game observations |
| Game-event quotas, specific story content and Chaos balancing conventions | Treat them as project-specific evidence, not product-wide requirements |
| Historical large context and worker settings | Do not attribute them to the actual current Agentic TOML or all model providers |
| Existing Git ownership and staged-work rules | Use owned paths, expected HEAD and a temporary index where required, with preservation of unrelated work |
| Learning guidance | Promote minimal evidenced improvements, permit justified no change and prevent self-granted authority |

The current user's brief defines this planning assignment. Historical examples cannot reduce its required technical scope or authorize implementation.

## External research method

The team inspected the 21 named repositories through approved GitHub retrieval, plus official protocols/client documents, two research papers and the named workflow articles. Repository observations use exact commits. Relevant implementation paths, interfaces, test fixtures, licenses, source guidance and selected CI evidence were read. External code inspection is selective, with exact paths or ranges in the ledgers.

A retrieved tree or file is not automatically counted as inspected. B's ledger distinguishes fetched files from read sections. Root guidance audit records resolved symlink contents separately from original Git blobs. Entire and MFS use AGENTS symlinks to CLAUDE, while agentglass's complete pinned tree has none of the requested guidance filenames. Those facts inform reuse and do not authorize copying upstream installation or publication procedures. [Guidance audit](context-guidance-audit.json)

Maintenance observations include branch, commit date, archived status, recent activity and observed release metadata. Pushed time is not substituted for audited commit time. A manifest version is not assumed to equal the latest stable release. Activity does not establish production reliability or guaranteed future support.

## High-impact source findings

The [asset audit](02-existing-assets-audit.md) describes actual Mod Setup UI and service boundaries, source planning, conflict handling, generated outputs and native recovery. Its exact audited HEAD has an observed failed Windows recovery candidate with unequal restoration inventories. This is an upstream result, not a locally reproduced root cause. S01 carries the explicit experiment.

The runtime comparison corrects stale assumptions: OpenCode has a current in-process SDK, Pi has both small core libraries and a durable package, Fusion embeds Pi, and Gas City has runtime abstractions beyond terminal sessions. Their actual persistence and authority boundaries still need adaptation. [Candidate comparison](03-candidate-comparison.md)

The actual Agentic config is .codex/config.toml at the pinned revision, with all 23 referenced role files. Its 58 root scalar leaves and 138 role leaves produce the exhaustive 196-row mapping. Model-context and compaction overrides are absent. The original full-access/never-approval defaults are intentionally adapted in safe starter files. [Configuration migration](../07-developer-workflow/CONFIG-MIGRATION-REPORT.md)

Map inspection and rendering are distinct from native world generation. The inspected geography-model synthesis write path is unavailable. Live game integration is also platform/build qualified. These limitations directly shape S07 and the evidence UI.

## Actual investigative checks

| Check | Observed result | Limit |
|---|---|---|
| Source inventory, byte equality and chunk accounting | Complete coverage and no extraction errors | Verifies reading coverage, not product behavior |
| Pinned GitHub source, license and tree inspection | Source assertions tied to exact paths and revisions | Selective external audit, not every transitive dependency |
| Existing upstream CI retrieval | Named success/failure observations including Setup recovery failure | No upstream job was run by this assignment |
| Agentic pure projection comparison | 23 role files plus generated registry reproduced without differences | No upstream suite, live client, bootstrap installer or MCP call |
| Root guidance blob identity | Seven regular entries and two symlink targets reconciled with fetched bodies | Guidance behavior remains a declaration unless implementation evidence supports it |
| Starter and archive checks | Recorded in [package QA](../05-verification/PLANNING-PACKAGE-QUALITY-REVIEW.md) | Structural validation cannot prove actual client invocation or product correctness |

[Agentic projection result](agentic-projection-check.json) and [starter checks](../05-verification/starter-config-and-skills-checks.json) preserve the limited executed evidence.

## Access and verification limits

Direct shell networking through urllib and Git was blocked by the environment. Approved GitHub and web retrieval worked. Failed path guesses were corrected from actual trees, with the relevant failure retained in the ledger. This access limitation is not treated as a repository defect.

No installed HOI4, Clausewitz, Meshy or Blender tool was available through the enabled tool inventory. No native Setup application, candidate runtime suite, external coding client, model API, MCP server, game process or usability trial was executed. The effectful Agentic bootstrap script was inspected and deliberately not invoked. Its quiet flag is not a read-only mode.

The source-code harness paper was read for its methodology, subsystem taxonomy and limitations. The runtime paper was read for its evidence model and controlled example. Neither is a HOI4 benchmark. The source-code paper's weaker Claude-source basis was noted without obtaining leaked code. Its metadata discrepancy is preserved in SRC-R09 instead of silently corrected.

Official docs are time-sensitive. Their date, URLs and available schema pins are recorded. Installed-client behavior remains a future S01 check. The supplied publisher agreement is recorded with its applicability limit, not used to infer a universal commercial permission.

## Synthesis and independent review

Research findings were translated into requirements, contracts and provisional ADRs before stage planning. Three reviewers then checked the brief, subsystem boundaries, stage dependencies, handoff continuity and starter behavior. Corrections included the desktop Setup extraction boundary, durable pause semantics, reconstructable intent, model-request cost uncertainty, initial C-06 context, deferred map drawing contracts and redo against current source.

The final pass validates all required content areas, requirements-to-tests coverage, every stage gate, actual starter content, relative links and ZIP inventory. The [quality review](../05-verification/PLANNING-PACKAGE-QUALITY-REVIEW.md) reports actual results and remaining verification scope.

## Rechecking evidence later

Re-fetch the exact pinned path before modifying a reused component. Read its current local instructions and the upstream change history if selecting a newer version. A source upgrade invalidates affected capability, preservation, recovery, config and license evidence. Preserve the old record, add the new pin and explain the changed decision. Do not overwrite provenance with “latest.”

## Findings register: game tooling

The findings register for game tooling that D-222 requires: tools that run, speed up or measure the game itself. Read it before researching such a tool. Each row has one status, and every row that is not rejected names the condition for looking again. The tasks that follow from a row, with their owners, stay on the coordinator's open list.

| Finding | Source | Date | Status | Condition for looking again |
|---|---|---|---|---|
| A Windows plugin claims 1.5 to 2.1 times faster game years on five large mods with equal saves | https://github.com/nsYW/HOI4-Perf-Accelerator (MIT, version 1.2.2) | 2026-12-17, revised 2026-12-18 | Selected for an experiment under [D-379](../decisions/operations.md#d-379): a testing capability, off by default, loaded as the separate component it is, and never used for compared or published results until equal results are shown. Read by file at commit 456142f3: the four SDKs are GPL-3.0 and linked statically into the plugin, and the shipped `version.dll` is built from one of them, so the tools never bundle it and an optional Setup step may fetch the upstream release with its licence and source link. Its README names game 1.20.1 and 1.20.2.1, not 1.20.3.0 | Two plain runs and two accelerated runs give equal saves on the current game build, on vanilla and on one total conversion mod |
| A macOS shim speeds up the game by patching hot functions | https://github.com/Ping-2o/hoi4-shim (no licence) | 2026-12-17 | Rejected as code, because it has no licence. Ideas only. Its profile is from game 1.17, it has no controlled benchmark, and its patterns match 4 of 21 places in the current game file | It gains a licence and a controlled benchmark |
| Expensive script shapes (deeply nested scripted triggers, AND and OR trees, scripted value formulas, many state transfers in one event) could be warned about by a kit check | Source reading of both projects | 2026-12-17 | Deferred, confirmed on 2026-12-18 by a second reading. The evidence is whole-run timings on heavy mods, and no single script shape is shown to cost anything | Our own profile shows one shape above about 5 % of a tick |
| Position-independent function fingerprints would let a patch find its functions in a new game version | hoi4-shim source | 2026-12-17 | Adopted for Live Tools on 2026-12-18, as an idea only. Each function is fingerprinted with its jump targets masked, together with the struct offsets it uses, so a function that only moved carries forward as verified at the next game build. Both parts exist in the Live Tools offset mapping script | Owner: the Mac coordinator's lane, after 19 December |
| A save comparison at day 60 with an in-game module off and on would prove that the module changes no game state | Reading of both projects | 2026-12-18 | Selected for an experiment. A harness compares plain-text monthly saves block by block, and its first criterion is that two plain runs from one save are equal. The accelerated runs are compared only after that | A Windows game window and the maintainer's word on how long the runs may be |
| An accelerator could shorten long crash and smoke test runs of a total conversion mod | Both projects | 2026-12-17, revised 2026-12-18 | Selected for an experiment under D-379, for long soak, balancing and regression runs only. Smoke and crash tests stay plain, because the plugin turns one GUI null crash into no crash, so an accelerated pass can hide the crash a plain run shows | The accelerator is verified for the running game build |
| The plugin's own 60-day save audit reports 22 of 34 top-level save blocks identical between plain and accelerated runs, beside a claim of bit-exact execution. It has no comparison of two plain runs | HOI4-Perf-Accelerator README, v1.2.2 | 2026-12-18 | Selected for an experiment: the comparison of plain and accelerated runs in the harness | When two plain runs give equal saves |
| Its default update guard puts a hook to sleep only when the struct offsets it uses move, so a game function whose logic changed with the same offsets stays replaced by the plugin's copy | Plugin source, `plugin_main.cpp` and the ini | 2026-12-18 | Implemented in the harness profile and the integration design: every session sets `body_contract_mode=2`, which also compares the instruction stream | |
| Its frame governor skips frames at speed 5 and drops an unfocused window to about 3 frames per second, which breaks screen reads | Plugin source, `hoi4_frame_gov.cpp` | 2026-12-18 | Implemented in the harness profile and the integration design: the governor is off whenever Live Tools reads the screen | |
| One switch per optimization group in its ini makes a state difference traceable to one group | The plugin's ini | 2026-12-18 | Implemented in the harness (`ini-variant`), used to bisect a failed equality check | |

## Findings register: agent workflow

The findings register for the agent workflow that D-222 requires: how agents are instructed, tested, delegated, verified and kept learning, in this repository and in the kit. Read it before researching another framework. Each row has one status, and every row that is not rejected names the condition for looking again.

Source of the first rows: the public repository 51bodila/101-percent-of-astra-6.3 (MIT), commit e5148a18 of 18 December 2026, read without running anything. Its skills target one vendor's coding client, so each mechanism was judged by what it does, not by its client. Count: 22 rows, 2 adopted, 2 adopted and then dropped after measurement, 12 rejected, 6 deferred. The study is closed (18 December). The adopted rows are kit checks on its release branch, and no row adds text to CLAUDE.md.

| Their mechanism | What we have | Verdict | Status and reason | Condition for looking again |
|---|---|---|---|---|
| The root instruction file holds hard rules only. Workflows live in skills, and a table names the skill for each kind of task | CLAUDE.md holds about 10,700 words with procedures. The kit's instruction template stays under a context budget | Ours is worse in this repository, the kit has it | Deferred. Moving procedure out of CLAUDE.md is a rewrite under the feature freeze, and it needs the replay of the next row to be safe | After the public release |
| Replay one past task with and without one rule, on the same snapshot and model, and compare quality, tool calls, tokens and cost | `scripts/benchmark_learning.py` measures the kit's learning store. No single rule of CLAUDE.md or the kit has been tested this way | Missing | Deferred. Each replay costs two full runs, so it waits for a list of doubted rules | When the rewrite of the first row starts |
| A trigger set per skill: 4 to 10 prompts that should load it and at least one that should not, scored from the client's event stream and rerun after each description change | This repository has `skill-trigger-fixtures.json` with positive, negative and boundary cases, written in planning and never run on a model. The kit has none, for 41 skills, and limits only the size of their descriptions | Ours is worse: fixtures without a runner | Adopted for the kit, on its release branch through `skill-triggers`: `scripts/skill_trigger_eval.py` with 40 prompts, and a lock of every description hash that fails a test when a description changes without a new recorded run. Its first run showed `hoi4-investigate` loading for content tasks and `hoi4-project-rules` for a national spirit. With their descriptions changed, Haiku chose right in 32 of 40 prompts against 28, one run per arm, with no prompt lost. This measures selection only, not how well a skill is applied (D-375) | When a description changes, the lock asks for a new run |
| A skill check: name equals folder, a description cap, no angle brackets, no machine paths. Their cap is not one number: 300 characters in `scripts/validate.py` and 1024 in `tests/check_skills.py` (the Mac's reading of the same commit) | The kit's guidance size check limits descriptions and skills. This repository checks generated copies, and one description has 496 characters | The kit has it | Rejected for this repository. Its ten skills are mostly started by name, so selection does not hang on the description | If its skills come to be picked by the model |
| A retrospective adds one instruction line only after the same mistake happened twice, sharpens an existing line before adding one, and moves a rule that keeps breaking into a hook | `capture-engineering-lessons` adds guidance after any lesson. CLAUDE.md may not grow in words. Hooks and the kit's commit gate enforce rules | Ours is worse | Adopted, then dropped after measurement (18 December). Ten lesson scenarios, three Haiku runs per arm, scored by script against expected destinations written first: unwarranted new lines went from 1 to 0 of 30, but missed tests or checks rose from 1 to 5, so the change failed its criteria. The run was repeated from a folder outside every repository, without this repository's CLAUDE.md: 1 to 0 unwarranted lines, 0 to 4 missed tests, so it stays dropped. The current skill does not pile up lines on this set | If guidance lines grow again despite the word limit on CLAUDE.md |
| Remove broad rules one group at a time and rerun 3 to 5 real tasks after each group, restoring a group that lowers quality | Lines are removed by judgment, without a measurement | Missing | Deferred, same method and cost as the replay row | With the first row |
| Start at medium effort, raise it only when an evaluation shows a benefit, and fix the brief before raising effort | D-318, D-53 and the worker definitions set model and effort per kind of job | We have it | Rejected, nothing to add | |
| A worker brief with role, goal, files to read and edit, "other agents work here, revert nothing of theirs", no further delegation, a machine limit, a report of at most 15 lines without raw logs, and Done when | The worker definitions and `delegate-parallel-work` carry owned paths, checks, cleanup and handover. Reports have no length limit | Ours is worse on report size | Adopted, then dropped after measurement (18 December). One packet task, three Sonnet runs per arm: the median report stayed at 7 lines (599 characters before, 640 after), every run fixed the fault and committed. Our workers already report briefly | If parent sessions run out of context on worker reports |
| Check each worker claim against its file, line or command output, and run the checks once after the merge | D-263 checks claims against the record, and the CI queue rule runs the full list once | We have it | Rejected | |
| Compare the result with Done when item by item and end with what the checks did not cover | The definition of done in `validate-stage`, reading summary lines, reporting steps not run | Ours is stricter | Rejected | |
| A separate reviewer tries to disprove the diagnosis of a high-impact regression before the fix | Fresh reviewers for visual work, video, public text and completeness. No rule for a bug diagnosis | Missing | Deferred. No release-blocking regression is open | At the next regression that blocks a release |
| A project wiki with an index, an append-only log, one topic per page and a weekly check for stale and orphan pages | The knowledge map, decision topic pages, `scripts/handoff_check.py` for stale pointers and stale lane notes, and the validator's link check | Ours is stricter | Rejected | |
| A task brief with Goal, Context, Constraints, Done when and a proof command | Finish lists with one acceptance check per item (D-240) and worker briefs | We have it | Rejected | |
| A loop that pushes one number: one commit per try, kept or reset, a results table, and a metric script the agent may not edit | D-262 trials with criteria written first and a fresh ranker. No rule keeps the judge out of the agent's reach | Partly | Deferred. The read-only judge becomes a line of D-262 trials when the next numeric loop runs | The next unattended metric loop |
| A check that every skill the documentation names exists | Nothing. A scan of the kit found one pointer into nothing: `hoi4-live-playtest/references/load-loop.md` named `hoi4-script-validation`, which is neither a skill nor an agent | Missing | Adopted for the kit (18 December): `scripts/test_skill_references.py` fails on a backticked `hoi4-` name that is no skill, no agent and not one of three server or binary names. It flagged 1 before the fix and 0 after, on branch `skill-triggers` | |
| A rule that stops you is not worked around | Hooks refuse what CLAUDE.md forbids. No log of refusals was kept | Partly | Deferred, waits for the maintainer. The 29 refusals of `.claude/hooks/pre_bash.py` on 17 and 18 December were read from the transcripts: 7 were real (`git commit -a` in another repository, 5 Sonnet subagents and 2 Opus leads, each with CLAUDE.md loaded, none repeated after the refusal) and 22 were false matches (the launcher assigned to a variable, the word inside quoted text or a heredoc, a variable set to a `.work` path in the same command). Attempts do not fall because most refusals were not attempts. A patched hook that masks quoted and heredoc text, accepts a variable set to an allowed path in the same command, names the allowed form in its refusal and logs each refusal refuses 7 of the 29 recorded commands, against 27 for the current hook, and passes the 16 hook tests. It narrows a safety hook that binds the agents, so the maintainer applies it | When the maintainer has applied the patch, count refusals in its log after a week |
| A long autonomous run only with a verifier that can fail | D-240 gives each deliverable one acceptance check, and a check that cannot run a required step must fail in CI | We have it | Rejected | |
| Rule text does not lower attempts, the hook does, so a rule a hook enforces needs no text copy (the Mac's 56 refusals in four days) | CLAUDE.md states each hook-enforced rule as well. Our own data agrees: all 7 real `commit -a` attempts came from sessions with that rule in their CLAUDE.md | Partly | Rejected for now. Our guard runs on the Bash tool only (`matcher: Bash`), while sessions on Windows also run PowerShell, so every text copy still carries the rule there | When the guard also covers the PowerShell tool |
| A long-running mode of one client, a profile file and an effort setting in its configuration | Not applicable | Not applicable | Rejected, specific to one client and not model-agnostic | |
| A progress message about every 60 seconds during long work | D-240 forbids still-waiting messages | Theirs is worse for us | Rejected, it costs turns and tokens | |
| Write a specification first and interview the user on a vague request | CLAUDE.md asks every foreseeable question up front in one batch | We have it | Rejected | |
| Install and uninstall tests in a scratch home folder | Setup's offline acceptance in Linux and the kit's public install test | We have it | Rejected | |

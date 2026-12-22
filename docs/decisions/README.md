# Decisions in force

Start here to find what the maintainer has decided. This layout was chosen on 2026-11-08 ([D-35](operations.md#d-35)) and extended on 2026-11-29.

## Find the rule in force

1. Look up the subject in the [topic map](#topic-map). Open that topic page. It lists every rule in force on the subject, from all files, with its ID, date and a link to the full dated entry. One read is usually enough.
2. For one ID, open the file that governs its project and follow the ID's anchor (for example `operations.md#d-33`). A decision that was replaced, expired or amended carries a status mark under its ID, with a link to what replaced it.
3. Programs and scripts read [index.json](index.json), which has one record per table row with the ID, file, group, date, status, topics, the rule in one line, the entry link, and what it replaces or what replaced it.
4. If two rules seem to clash, the later date wins unless the later one says it only refines the earlier. Ask the coordinator or the maintainer when it is still unclear. Do not decide by guessing.

## How each file is laid out

Every project file below has three tables, always in this order: **In force** (the rule as it stands today, one line each, grouped by subject, with amendments already merged in and the IDs involved), **Decisions** (the full dated record, kept intact and never reworded) and **Replaced or expired** (what no longer applies and what took its place). The topic pages, the index and the status marks are generated from these tables by `scripts/decisions_index.py`.

| File | Covers |
|---|---|
| [Operations](operations.md) | How the work is run: approvals and autonomy, game launches, sessions and coordination, usage, releases and promotion, money and keys, private material, issues, machines and priorities |
| [HOI4 Factory](factory.md) | The hosted product, its architecture and its stages |
| [HOI4 Agent Tools](agent-tools.md) | The MCP server and the shared Rust engine |
| [The kit](kit.md) | The Agentic HOI4 Modding kit, its skills and its wiki |
| [HOI4 Mod Setup](setup.md) | The installer app |
| [HOI4 Live Tools](live-tools.md) | In-game testing |
| [hoi4-imagegen](imagegen.md) | Image generation for HOI4 assets |
| [3D route](3d.md) | The kit's 3D route and 3D production |
| [Mods](mods.md) | Decisions recorded here that govern Chaos Redux and ZIN. Each mod keeps its own internal decisions in its own repository |

## Topic map

Generated. A decision may appear under several topics.

<!-- topic-map:start -->

| Topic | Rules in force, with IDs |
|---|---|
| [Approvals and autonomy](topics/approvals.md) | D-18, D-23, D-112, D-113, D-142, D-315, D-373, E1, W5-1 |
| [Game launches](topics/game-launches.md) | D-16, D-17, D-18, D-23, D-29, D-30, D-33, D-113, D-151, D-157, D-159, D-165, D-168, D-169 and 7 more |
| [Sessions and coordination](topics/sessions.md) | A3, D-31, D-32, D-34, D-35, D-42, D-48, D-53, D-54, D-88, D-90, D-92, D-116, D-125 and 133 more |
| [Usage and pacing](topics/usage-and-pacing.md) | D-11, D-12b, D-12c, D-36, D-40, D-46, D-53, D-78, D-91, D-125, D-131, D-139, D-141, D-143 and 38 more |
| [Heavy jobs and machine load](topics/heavy-jobs.md) | D-34, D-53, D-75, D-96, D-113, D-145, D-148, D-150, D-153, D-156, D-175, D-223 |
| [Releases and promotion](topics/releases-and-promotion.md) | D-30, D-31, D-36, D-40, D-41, D-43, D-49, D-54, D-55, D-56, D-62, D-68, D-71, D-79 and 59 more |
| [Trailers and video](topics/trailers-and-video.md) | 3D-1, 3D-14, 3D-15, D-46, D-49, D-53, D-55, D-56, D-57, D-62, D-74, D-92, D-116, D-121 and 59 more |
| [Money, keys and private material](topics/money-keys-privacy.md) | 3D-10, 3D-11, 3D-13, 3D-14, D-01, D-11, D-21, D-29, D-44, D-58, D-93, D-94, D-99, D-100 and 84 more |
| [Issues, pull requests and GitHub](topics/issues-and-github.md) | A2, ADR-014, ADR-018, B2, D-08, D-14, D-18, D-23, D-31, D-45, D-46, D-73, D-79, D-129 and 9 more |
| [Machines and platforms](topics/machines.md) | ADR-013, ADR-026, D-13a, D-29, D-30, D-33, D-36, D-47, D-60, D-68, D-73, D-96, D-113, D-151 and 41 more |
| [Tripo](topics/tripo.md) | 3D-10, 3D-12, 3D-15, D-36, D-46, D-55, D-56, D-57, D-58, D-59, D-60, D-62, D-65, D-67 and 40 more |
| [Meshy](topics/meshy.md) | 3D-1, 3D-2, 3D-10, 3D-12, D-21, D-55, D-172, D-188, D-189, D-196, D-250, D-281, D-348, D-400 and 1 more |
| [3D route and production](topics/3d-route.md) | 3D-1, 3D-2, 3D-3, 3D-4, 3D-5, 3D-6, 3D-10, 3D-11, 3D-12, 3D-13, 3D-14, 3D-15, D-29, D-36 and 91 more |
| [ZIN](topics/zin.md) | 3D-1, 3D-2, 3D-6, 3D-10, D-29, D-30, D-36, D-55, D-56, D-60, D-62, D-74, D-75, D-104 and 43 more |
| [Chaos Redux](topics/chaos-redux.md) | 3D-1, 3D-3, 3D-5, 3D-15, D3, D-56, D-65, D-76, D-84, D-89, D-94, D-206, D-273, D-322 and 9 more |
| [HOI4 Factory product](topics/factory-product.md) | A1, A2, A3, A4, A1-2, ADR-001, ADR-003, ADR-004, ADR-005, ADR-006, ADR-007, ADR-008, ADR-009, ADR-010 and 70 more |
| [HOI4 Agent Tools](topics/agent-tools.md) | C1, C2, D-07, D-10, D-36, D-40, D-41, D-68, D-71, D-79, D-80, D-98, D-102, D-131 and 36 more |
| [The kit](topics/kit.md) | D3, D-08, D-23, D-36, D-40, D-43, D-118, D-152, D-154, D-162, D-170, D-171, D-198, D-201 and 25 more |
| [HOI4 Agentic Setup](topics/setup.md) | D-23, D-36, D-40, D-43, D-73, D-97, D-180, D-284, D-321, D-338, D-398, D-399, D-401, D-403 and 5 more |
| [HOI4 Live Tools](topics/live-tools.md) | C4 (see factory), D-15, D-17, D-30, D-33, D-36, D-40, D-117, D-154, D-157, D-159, D-165, D-167, D-168 and 18 more |
| [hoi4-imagegen](topics/imagegen.md) | D3, D4a, D-09, D-11, D-12, D-12b, D-12c, D-36, D-40, D-78, D-91, D-141, D-143, D-229 and 13 more |
| [Quality, tests and benchmarks](topics/quality.md) | 3D-3, ADR-023, D-30, D-72, D-79, D-113, D-152, D-162, D-166, D-206, D-215, D-234, D-240, D-264 and 24 more |

<!-- topic-map:end -->

## How to record a decision

1. Write it in the file of the project it governs, in the Decisions table, with the next free ID. IDs form one global sequence (`D-33`, `D-34` and so on) across all files, so search every file for the highest ID first. Older prefixes such as `3D-`, `W5-`, `M-` and `R-` stay valid for older entries.
2. Write the decision as a clear and complete statement of the maintainer's intent in your own words, not a quote. Give the date, the question it answers, and say whether it is a maintainer decision or a technical default an agent chose under D-18.
3. Add a one-line row to that file's In force table, under the group heading that fits. A decision that governs several projects is written in full in [operations](operations.md), with a one-line row in each affected file.
4. When a decision replaces or amends an older one, update the older one's In force row so it describes the rule as it stands now, or move it to Replaced or expired with the new ID.
5. When a dated window or deadline has passed, move its row to Replaced or expired.
6. Keep private material out: the maintainer's own ratings and review verdicts, private repository content (D-01) and personal preferences that are not project rules.

7. Run `scripts/py.sh scripts/decisions_index.py --write`. It adds the anchor and status mark to the new row, links replaced decisions, and regenerates `index.json`, the topic pages and the topic map above. The package validator fails when any of them is stale (the script's `--check`).

Then update the page, the skill or CLAUDE.md if the decision changes how agents work, and run the package validator. If a new subject has no topic yet, add it to the `TOPICS` list in `scripts/decisions_index.py`.

## History records

These hold the full text of every decision made before 2026-11-08. They are not rewritten. The In force tables point into them.

- [Expansion research decision record](../08-expansion-research/00-decision-record.md), 2026-10-31 to 2026-11-08.
- [Maintainer decisions](../02-architecture/maintainer-decisions-2026-10-24.md), ADR-011 to ADR-028 and the stage answers.
- [Options and decisions](../02-architecture/options-and-decisions.md), ADR-001 to ADR-010.
- [UI design decisions](../design/DESIGN-DECISIONS.md), the page designs the maintainer chose.

## Plans

The current plan is the [release roadmap](../09-planning/RELEASE-ROADMAP.md).

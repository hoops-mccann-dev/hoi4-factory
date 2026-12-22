# Knowledge map

Read this first after a restart, a context summary, a model change or a move to the other machine. Each kind of knowledge has one home. Look up only the subjects of your own task, and never load a whole collection.

| Kind of knowledge | Home | Look one subject up | Kept current by |
|---|---|---|---|
| Vision and goals | [Master goal](../MASTER_GOAL.md), [package status](../PACKAGE_STATUS.md) | Read the summary at the top | Coordinator, when the maintainer restates a goal |
| Release roadmap, milestones and required videos | [Release roadmap](../09-planning/RELEASE-ROADMAP.md) (D-218), the current plan | One row per milestone and per video | Coordinator, in the same commit as a decision that changes a row |
| Decisions and the reasoning behind them | [Decisions in force](../decisions/README.md) | Topic map, then one topic page. The full dated entry holds the reasoning | Whoever records a decision (D-35), then `scripts/decisions_index.py --write` |
| Product architecture | [Architecture decisions](../02-architecture/options-and-decisions.md), [contracts](../02-architecture/contracts-and-interfaces.md), `docs/03-subsystem-specs/` | One spec per subsystem | Stage owner |
| Working rules for agents | [CLAUDE.md](../../CLAUDE.md) (AGENTS.md is its copy) for what every task needs, the pages in its table and the skills in [the instruction map](SKILLS-AND-INSTRUCTION-MAP.md) for one kind of work | The table at the top of CLAUDE.md, one page or skill body | Every agent, at once, when it learns something (D-90) |
| Lessons and past mistakes | [Engineering lessons](ENGINEERING-LESSONS.md) | Search by tool or symptom | Agent at each handoff (`capture-engineering-lessons`) |
| Guidance history | [Knowledge changelog](KNOWLEDGE-CHANGELOG.md) | Newest entry first | Agent that changes guidance |
| Video standard | [Video standard](VIDEO-STANDARD.md). The house look and production notes live in the private video repository | One section per kind of video | Video lanes |
| Research findings | One findings register per area (D-222), held by that area's lead. Game tooling: [the register](../00-research/04-evidence-and-research-log.md#findings-register-game-tooling). Agent workflow: [the register](../00-research/04-evidence-and-research-log.md#findings-register-agent-workflow) | Read the register before any research on its subject | The area's lead |
| Stage evidence and handoffs | `evidence/SNN/`, [handoff template](../06-agent-handoffs/STAGE-HANDOFF-TEMPLATE.md) | One folder per stage | Implementing agent |
| Open problems | GitHub issues of each repository (`track-issues`) | `gh issue list --search` | Agent that finds the problem |
| Modding knowledge for users | The kit's own skills, wiki and checks | The kit's skill index | The lane that met the problem (D-135) |

Private homes also exist: the maintainer's preferences, the coordinator's current state with its parked list, lane resume notes and other machines' notes. They are listed in a private index on each machine, never in this repository.

## Routine

- A new decision, correction or preference from the maintainer goes to its home before the turn ends: a decision file for a project rule, the private preferences register for a personal preference. A lane passes it to its coordinator in the same turn.
- The coordinator refreshes its state file at every check-in and when a lane finishes, a blocker opens or closes, or the maintainer decides something. Dated logs are history, never the state.
- Every hour written in a note or a message comes from the clock (`date`), never from an estimate.
- Before asking the maintainer anything, read the subject's topic page, the preferences register and the lane's own notes.
- Each machine's coordinator keeps its own private notes. What the other machine needs travels as a message between the coordinators, and what is public goes into this repository.

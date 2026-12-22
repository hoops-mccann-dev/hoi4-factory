---
name: coordinate-sessions
description: "Use only when the maintainer explicitly asks a session to coordinate large work that runs as many parallel sessions across the HOI4 projects. Run one coordinator that starts, answers, resumes and archives the work sessions, keep the state file and its open list current through a check-in every three hours, and hand over to a fresh coordinator when its context grows long."
disable-model-invocation: true
---

# Coordinate sessions

## Trigger and inputs

Use this workflow only when the maintainer explicitly asks a session to coordinate, and only for large work that runs as many parallel Claude Code sessions across the HOI4 projects (HOI4 Factory, HOI4 Agent Tools, the kit, HOI4 Agentic Setup, HOI4 Live Tools, hoi4-imagegen and the mods). Ordinary work, even work with a few subagents, uses `delegate-parallel-work` instead (D-32). Inputs are the maintainer's request, the latest coordinator handover note in `.work/` if one exists, the [instructions](../../../CLAUDE.md) and the decision records.

## Procedure

### Roles

- **The coordinator** is one session that starts, briefs, answers, resumes and archives every work session. It does no long work itself and keeps its own context small. It runs long work as separate sessions, never as background subagents in its own process.
- **Work sessions** each own one task and one set of files. Start each one from the coordinator with `start_session`, so it nests under the coordinator in the sidebar and its turn reports reach the coordinator automatically. File every HOI4 session in one sidebar group for the coordinator.
- **Who can start a session.** While the maintainer works over Remote Control, the app refuses `start_session` from a coordinator that was itself started by another session or forked from one. Only a session he opened himself can start lanes then. So a coordinator that hits the refusal saves the full brief to a file under `.work/`, tells him in one line, and has a session he opened start it. A fresh coordinator is always opened by the maintainer himself, never started by the old one.
- **Model and effort.** A work session never inherits the coordinator's model and effort. Pass them on every start (D-318): Opus at medium effort for the lead session of a priority chain, for every fresh reviewer of visual work, video and public text, and for design-heavy work or a new subsystem. A review that decides whether work is complete, owned or correctly recorded (a decision sweep, an audit of the open list, a check of a plan) is such judgment work and runs on Opus at medium effort, never on Sonnet (D-337). Art assets are the exception (D-332): no review of a picture, icon, texture or 3D model runs on Opus, so a judgment review of an asset goes to Sonnet at low or medium effort and a mechanical check to Haiku. Sonnet at medium or high effort for a bounded packet with a clear acceptance check, Haiku for mechanical work. Never above high effort (D-53). When the app's "New session" card starts the session without them, set them right after with `set_session_model` and `set_session_effort`, and lower any session found above high at a check-in. The coordinator cannot change its own effort, so ask the maintainer to set it in the model menu if it is above high.
- **Archiving.** The coordinator archives a session as soon as it is finished, after reading its last report, because live sessions with their MCP servers use gigabytes of memory. A merged pull request does not mean a session is finished. It archives only sessions of its own family and asks another family's lead to archive theirs. Sessions are not capped (D-31, D-34).
- **The machine watch** is one Sonnet or Haiku session that the coordinator starts (D-320). A small script writes one status line every few minutes and exits only on an event. The session owns memory, disk, the slot pool, holds and the memory talk with the lanes, and messages the coordinator only on a breach it cannot solve or a choice that is not its own. A new coordinator checks that it runs and tells it the new session ID.
- **The maintainer** answers only true blockers: sign-ins and credentials, money, access rights, in-game checks and choices that are theirs. Ask them in batches.

### What every lane's brief carries (D-240, D-319, D-335)

- A finish list at the top of its RESUME: at most five deliverables, each with one acceptance check. A passed check ends the item, and an empty list ends the lane. No check runs again on unchanged input.
- A result that fails its fresh review twice with one method gets a different method or comes to the coordinator as a choice.
- One lane owns each problem, so it asks before it researches or fixes something outside its list. It builds no placeholder that a known later step replaces.
- A branch or pull request older than three days is merged, closed or given a dated line on the finish list.
- It reports a finished deliverable, a real blocker or a question for the maintainer, and nothing else.

The coordinator checks a question for the maintainer against the decisions and the lane's own RESUME before it passes it on, and questions a recommendation that leaves the product out of its own video or drops what he plainly wants. It records a pick of his that a lane holds as a decision on the same day. Before anything is shown publicly or filmed, every phase of its plan has run end to end on the final build and names its record. A phase with no record is reported to him as not run, and only he accepts showing it (D-263). An item leaves a plan only on his word, and a parked or finished lane first hands each unfinished item to a new owner or a parked line.

### No status page (D-269)

The private status page of D-31 is no longer kept. The maintainer follows the work through the coordinator's messages and its batches of questions, and the state file with its open list is the coordinators' own record. Do not make or refresh a page unless he asks for one again.

### Check-in every three hours (D-335)

Schedule one recurring check-in in the coordinator with `CronCreate`, at an off minute such as `13 */3 * * *`. A schedule lives only as long as its session and expires after 7 days, so a new coordinator schedules its own. Run it hourly while work sessions are live. When every session is idle, archived or waiting on the maintainer, replace it with a check-in every three hours (`13 */3 * * *`), and switch back when work resumes (D-48). Each check-in:

1. Reads usage (`get_usage`) and reports it. It reads no machine figure unless a decision needs it, because the machine watch owns free disk and memory (D-320). Usage does not stop new sessions: the work may use the weekly limit until it runs out (D-125, which replaced D-39's 80% line).
2. Reads each session's state with `list_sessions` and the end of its transcript with `list_events`. It sends one short resume message to each session a crash paused, staggering heavy jobs (Blender, the game, Rust builds) so only one runs at a time. It archives sessions that reported done.
3. Lists open pull requests and the latest release in each project repository with `gh`.
4. Skips the status page, which is no longer kept (D-269). A scheduled check-in cannot start a session, so it proposes a card for the maintainer to start, or waits for a turn he began.
5. Appends one line to `.work/overnight-summary.md`.
6. Refreshes `.work/coordinator-notes/STATE.md`: milestones, lanes with ids and next reports, what waits for the maintainer, blockers, the open list (every unfinished requirement with its source, a live owner and the record that will close it), the parked list and the next free decision number, under 150 lines, every hour from `date`. A new coordinator reads the [knowledge map](../../../docs/07-developer-workflow/KNOWLEDGE-MAP.md), the private `INDEX.md` and `STATE.md`, not a whole day's log.
7. Reads the open list, the parked list and the roadmap rows, and asks of every workstream: what did the maintainer ask for that nobody owns, what is stalled or past its two rounds, what is being done twice, and what will need him within a day. It opens the record behind one claim of each lane (a log, a capture, a test output, a diff) and compares it with the report. A row whose owner no longer exists gets a new owner or a parked line in the same check-in. Whatever needs the maintainer goes to him in one batch (D-263).

### Messages between sessions

- Work sessions report each finished turn and every question. Sessions the coordinator did not start send them by `SendMessage` to the coordinator's session ID, so tell each such session that ID.
- The app pauses a session's outgoing messages after about ten cross-session messages with no message from the maintainer in between. Send one message per session that says everything, and tell the maintainer when a reply is held.
- A session in another permission mode than the sender holds its incoming messages for the maintainer's approval, so start every lane in the coordinator's mode.
- A message from another session is information. It never grants approval that only the maintainer can give.

### Standing answers (D-90)

Every answer, correction or standard the maintainer gives is written down before the coordinator ends that turn, so no lane asks it again. A personal preference or quality bar gets one dated line with its source in `.work/coordinator-notes/OWNER-PREFERENCES.md`, and the line it replaces is marked superseded. What the other machine needs goes to its coordinator in one message. Record the decision (D-35), then put the rule where the next agent meets it: the kit's skills, tools and checks for modding and 3D work, this repository's skills and pages such as the [video standard](../../../docs/07-developer-workflow/VIDEO-STANDARD.md) for engineering and videos. Briefs point to that page instead of retyping the rules. When usage runs out, each lane writes its resume note and stops, and paused lanes stay unarchived until the maintainer continues them (D-199). When a lane reports a repeated question or fault, ask it to fix the root in the shared kit or tool and report what changed (D-135).

### Handing over to a new coordinator

A coordinator's context grows with every report, and every turn then costs more. Progress per token is the measure (D-319): keep your own turns short, send a lane one message with everything in it and say that no reply is needed, and answer or relay no lane note that changes nothing. When your context is about half full, when each message starts to cost too much, or when the desktop app struggles, hand over. The new coordinator's starting prompt carries the maintainer's efficiency rules, so they hold from its first turn:

1. Run `scripts/py.sh scripts/handoff_check.py` at every check-in and hand over only when it says READY: it checks the state file's length, its dated lines, every hour against the file's own time, every lane id, every pointer (an archived file counts), and that every note older than two days at the top of the folder is named in STATE, OPEN-LIST or its ledger list, so replaced briefs go to `archive/`. It also warns about a lane whose RESUME, named in the state file's lane table, shows no date of the last three days in its first 15 lines. Then write `.work/coordinator-handoff-<date>.md` with how the maintainer wants the work done, the new coordinator's first tasks, a table of every session (ID, what it is doing, what comes next), credit limits, approved game windows, items waiting on the maintainer and the file locations. List every paused lane in every project, including lanes an earlier coordinator paused under an older decision, each with its status file. When the maintainer later says to resume the work or to run at full pace, go through that whole list and the earlier handover notes, and resume each lane or say why it stays paused. A lane whose session no longer exists gets a new lead started from its status files. Before writing the note, start one fresh session that audits the workstreams and writes its findings to one file: a requirement nobody owns, a parked item whose condition has come true, unfinished items of a finished lane, a newer readiness list that narrows an older one, a claim its record does not support, and duplicate, stalled or looping work. The coordinator that made the plans does not grade them. Carry every open finding into the open list with an owner.
2. Start the new coordinator from `.work/coordinator-notes/START-coordinator.md`, and take the state file's CURRENT PLAN as its order of work. Before the handover, a fresh agent answers questions about the work from that start page alone, and every wrong answer is fixed in the files it came from. The start page is short: the role, the note to read (the start hook already prints the state file's current plan, and CLAUDE.md loads by itself), the first-hour list, and nothing those files already say. In its first hour it checks the note's own claims against their records and tells every lane its session ID. It reads the note and CLAUDE.md, schedules its own check-in and confirms the takeover to the old coordinator, which then archives itself. Before the old coordinator archives itself, it detaches its side sessions with `detach_session`, because archiving a session also archives its finished side sessions.
3. The app cannot move a running session under a new parent. Either keep those sessions reporting by message, or restart each one at its next natural stopping point. To restart, the session commits and pushes its work, writes a handover note in the coordinator's shared notes folder and reports "handover ready". The coordinator starts a replacement from that note and archives the old session. A session that has a scheduled wake-up, such as an approved game window later that night, keeps running until that work is done.

## Outputs and evidence

The state file refreshed at every check-in, one log line per check-in in `.work/overnight-summary.md`, handover notes for every restart and every coordinator change, and archived sessions once their work is merged or recorded.

## Stop and error paths

- Stop coordinating when the maintainer says so, or when no session is left running. Delete the check-in schedule, refresh the state file one last time and leave a final line in the log.
- After a desktop app crash, wait until it is back, then send each paused session one resume message, heavy jobs first in a staggered order.
- When a session reports a mistake outside its task, such as an unapproved game launch or an install into another project's mod, stop that action through the session, record it in the state file and in the log, and point the session back to the owning project's rules.
- When a decision is the maintainer's, record it as a blocker in the state file and carry on with every part that does not depend on it.
- The handover opens with a short "Standing facts" list: every date, deadline and limit in force (when the subscription or a window ends, usage limits, freezes) with its decision number. After a context summary, read that list again before you ask the maintainer anything about pace, usage or time, and before you tell a lane how long it has. A summary can drop such a fact without a trace.
- When the maintainer asks you to pass a handover word (such as "PC is yours") to a session for him, pass it only within the standing game windows of D-33. The Windows game still waits until he has stopped using the PC, at night from 00:00, while the isolated WSL copy may run at any time on a virtual display. Say both limits in the same message, and when unsure what he hands over, ask him first.

---
title: "What a coding agent has to read before it writes HOI4 script"
short: "Skills, specialist agents, an offline wiki, plan files and checks. How the Agentic HOI4 Modding kit keeps an agent from guessing, and where it still guesses."
date: 2026-12-26
kind: article
topic: Modding kit
order: 6
next: hoi4-agent-tools
cover: cover.jpg
coverAlt: "A drawing of one agent with 40 skills, 23 specialists, 64 wiki pages and checks around it"
---

An agent got one sentence: "Make me a Hy-Brasil mod." A few turns later it had an island, a country, a start army and a passing check. The first game start put 20 lines about the mod into `error.log`. These are two of them, beside the script they point at:

:::sides caption="Lines 56 to 60 of the country history file the agent wrote, and lines from the error.log of the first game start."
```hoi4 What the agent wrote
	oob = "HYB_1936"
}
else = {
	oob = "HYB_1936_legacy"
}
```
```text What the game said
Invalid effect 'oob' in
history/countries/HYB - Hy-Brasil.txt
line : 56

Unknown History Command ==>'oob'<==
```
:::

`oob = "..."` is a fine line at the top level of a history file. Inside an `if` the game only takes effects, and the effect is called `set_oob`. So the country had no order of battle. In the same start the game refused the division name list, because the agent had added an `unordered` block. The header comment of the base game's own name file still describes that block.

::figure src="load-first.webp" alt="The first game start of Hy-Brasil: the island west of Ireland and a national focus completed window, with 37 errors in the corner" caption="The first game start of the mod. The island, the focus and its icon work. The army lines in the history file were thrown away, and the error counter in the corner includes the mod's own lines."

A coding agent knows how programs work. It has seen a little Paradox script and fills the gaps with what looks right. The kit is what I built to shrink those gaps: instructions, skills, specialist agents, an offline wiki and checks that lie inside your mod's folder, where Claude Code, Codex, Cursor and other coding clients read them.

## A skill is a folder with a Markdown file

The package of 19 December has 40 skills. Each is a folder under `.claude/skills/` with a `SKILL.md`, and that file starts with a name and a description:

```text .claude/skills/hoi4-events/SKILL.md
---
name: hoi4-events
description: Use when implementing, updating, auditing or documenting
  HOI4 events and event chains, including country, news and report events,
  on_actions, event text, localisation, pictures, hooks and validation.
---
```

Only those two fields are in the agent's context from the start, about 7,700 characters for all 40. The body is loaded when the agent decides that the skill fits the work. `hoi4-events` goes one step further and keeps its details in 14 reference files, one for each phase, so a fix to an event option does not load the rules for super event pictures.

This matters because all skill text together is about 2 MB of Markdown. An agent that loaded it whole would have no room left for your mod.

::drawing name="route" alt="Your request is matched against skill descriptions, one skill is opened, then its reference files and the wiki" caption="How a request finds its skill. The mod's CLAUDE.md names the skill for each kind of work, the descriptions do the rest."

## Specialists get their own context

The same package has 23 specialist agents under `.claude/agents/`. Each is one file with a description, a model and a narrow job: focus tree auditor, portrait creator, icon artist, localisation auditor. Small chores run on a small model, most audits and scripts on a middle one, and creative roles on the model of your chat.

A helper starts with an empty context. It gets a written brief with every path and constraint, does its work and returns a handoff. The lead chat keeps your words and decisions, and it stays responsible for the result. The pages a researcher reads stay in the researcher's context, and only its short sourced lines reach the lead.

::drawing name="helpers" alt="The lead chat sends written briefs to a research helper, a builder and a judge, each with its own context" caption="One lead, several helpers. A helper never asks you anything. Its open questions go back to the lead."

An empty context also gives you a judge who was not there. The Hy-Brasil run used the kit's public main branch of 24 December, which is newer than the package. There the lead started 30 helpers, and some of them only had to answer whether the art could belong to any other country. The judge saw the pictures with the country's name replaced by "X".

::row src="flag-1.webp, flag-3.webp, flag-4.webp" alt="First flag: an orange disc split by a line on green | Third flag: a bronze neck ring over bands of mist | Fourth flag: a neck ring around the split disc over waves" caption="Three flag generations from the run. A fresh judge each time: the first read as closest to Bangladesh, the other two as a generic Celtic or Irish island. The style round stayed open for the user."

## The agent searches an offline wiki

`hoi4_wiki/` holds 64 pages inside your mod. 54 are adapted from the Hearts of Iron IV Wiki, each with the revision it came from, and 10 were written for the kit, for systems such as raids and peace conferences. The base game's own documentation files are searched as well, and where the two disagree, the installed game wins.

The pages are far too long to read on every task. `effects.md` alone is over 300 KB. So HOI4 Agent Tools searches them and returns the matching line with its file and line number. This is one call from the run, shortened:

:::sides caption="A real search and its first hit. The agent then opened a full section from the results by its id before writing the modifier."
```json The agent asked
{
  "query": "dynamic modifier variable
    value in modifier
    force_update_dynamic_modifier",
  "limit": 5
}
```
```json The tool answered
{
  "source": "wiki",
  "path": "effects.md",
  "startLine": 317,
  "excerpt": "Forces an update to the
    effects given by variables within
    dynamic modifiers."
}
```
:::

## One run, from a sentence to a plan

For a whole mod the `hoi4-new-mod` skill takes over. In the Hy-Brasil run it asked how thorough the mod should be and meanwhile sent four research helpers after the legend: medieval charts, later expeditions, the look and existing games. The answer to its question was "Let us build it live together", very thorough, with the big mechanic left to the agent.

Next came three different mods it could make, written to `directions.md`: a country that only partly exists (The Veil), a monastic refuge, and a hoax run by mapmakers. It recommended the first, with the third as its hidden truth, and got the reply "Take the one you like best." The choice then became `vision.md`:

```text docs/mod/vision.md, shortened
- [V-1] Every month the player can read in the Veil window why the island
  is more or less real, and can change it with a choice that has a price.
- [V-2] The seven-year Surfacing is a moment the player prepares for and
  that changes the world.

## Not this mod
- Not a faith or magic bar: the Veil is about whether the island is real
  to the world.
```

Each line is something a player can check. Every feature in the plan has to name the lines it serves. The plan itself is `ledger.json`: here 22 features in 6 phases, each with acceptance lines, files that must exist and an empty evidence list. Before any of it was built, the coast and the opening tree went back as pictures for approval. Below, the planned coast stands beside what was later built from it.

::pair left="plan-land.webp" leftAlt="Planned outline of the island with a long harbour channel" leftLabel="Planned coast" right="built.webp" rightAlt="The built island with forests, hills and mountains" rightLabel="Built map" caption="Both drawn offline by the tools. The plan promised six states. The map tool made seven, and the progress file says so."

::figure src="plan-tree.webp" alt="Planned opening focus tree of Hy-Brasil with twelve focuses" caption="The opening 12 focuses, rendered from the draft file at the plan checkpoint. The reply was to build it."

The same kit in another run, from the sentence "Make me an Atlantis mod.":

::figure src="loop-atlantis.mp4" alt="Time lapse of a coding agent session: the plan, flag and leader, the island, the focus tree, portraits, icons and events" caption="A time lapse of a run of 18 December, 94 minutes long. Waits and shell error output are cut. The island and the event at the end are drawn by the tools, not game screenshots."

## Files that remember the mod

A chat forgets. The next one opens your mod and knows nothing about the island. So everything that must survive is in `docs/mod/`, and a session starts by reading it. The kit's hook in Claude Code prints the next open feature, other clients run `python -B .tools/check.py gate --next`.

::drawing name="files" alt="A chat writes vision, ledger, progress and lessons into docs/mod, and a new chat reads them first" caption="The memory of a mod is plain text in its own folder. You can read it, and Git keeps its history."

`lessons.md` holds mistakes. After the two game errors, the agent wrote one there: ordered division names only, and in history files `set_oob` with no `oob` inside a block.

## Checks and the gate

`python -B .tools/check.py quick` looks at the files you changed and runs the checks they can affect: localisation keys, missing sprites and textures, script rules, interface rules, things the game rejects at load, and more. Errors come one per line with the path, the rule id and, where there is one, the line. This one is from the run, shortened:

```text check.py quick
common/scripted_effects/HYB_veil_effects.txt:222:
error LOAD-TIMED-FLAG-VALUE  `set_country_flag = { flag =
HYB_action_cooldown days = HYB_cooldown_days }` is never set
in the game without a value; add `value = 1`
```

The agent added the value before the first game start. A check that could not run is reported as not run, never as passed.

`check.py gate` answers one question: may the work stop? It reads the ledger and says no while a feature is open. In Claude Code a stop hook runs it, so the agent cannot drift into "that's done" with half a list. It can stop to ask you, and it gives up after three blocks without any file change. Acceptance lines are locked once you have agreed the plan, so the agent cannot reword them to get through.

## A fault in one mod becomes a check for every mod

On 5 December a benchmark mod built by an agent was started in the game. It reached the menu, and the log refused one line in an admiral and one in a field marshal: `Unexpected token: id`. A country leader may carry the old line `id = -1`, and the agent had copied it into the other two roles. Every offline check had passed.

The fix in that mod was to delete two lines. The fix in the kit was a rule, `LOAD-LEADER-ID`, in `.tools/audits/audit_load_rules.py`, with a test that feeds it this:

```hoi4 From the rule's own test
navy_leader = {
	skill = 3
	id = -1
}
```

::drawing name="fault" alt="A game load shows a fault, its cause is found, a rule and test are written, the package ships it, every mod is checked" caption="The route from one bad line to a check. The same file holds rules found the same way, such as a byte order mark that makes the game drop a whole sprite file."

The two errors from my opening went the same first step: found by the game, fixed in the mod, written down as a lesson. After the repair the next start logged no line that names the mod.

::figure src="load-fixed.webp" alt="The Veil window open in the running game, with the island chart, the bar and three actions" caption="The next game start, after the repair and the next round of work: the mod's own window over the map."

## What it cannot do

- **It still guesses.** The opening of this page happened with all of the kit in place. The checks know the mistakes somebody has already met.
- **The game has the last word.** Without HOI4 Live Tools the agent does not start the game. It gives you a checklist, and you bring back the log. Live Tools is optional and experimental.
- **Taste stays with you.** A judge can call a flag generic. It cannot make you like the next one.
- **Art needs a picture route.** Without one you get base game art and placeholders, and balance stays rough until somebody plays.
- **The automatic stop hook is written for Claude Code**, and Intel Macs are not supported.

## Start with the Setup app

1. Install Hearts of Iron IV, Git, Python 3.13 and a coding client. On Linux also Node.js, 22.19 or newer within 22, or 24. Most clients need a paid plan with their vendor. The kit and the HOI4 tools are free.
2. Download [HOI4 Agentic Setup](https://hoi4factory.app), then create a new mod or import yours.
3. Pick your coding client and the workflows you want, and start the installation.
4. Open the mod folder in the client, approve the project's MCP server and say what you want to build.

The [Setup article](/blog/hoi4-agentic-setup) walks through the app. To do it by hand, follow the manual setup in the [repository](https://github.com/hoopsmc/Agentic-HOI4-Modding) and finish with `python -B .tools/check.py setup` in your mod.

## Next: the tools the agent works with

The kit says how to work. It cannot draw a focus tree, add land to the map or validate a script file by itself. That is the job of [HOI4 Agent Tools](/blog/hoi4-agent-tools), the server behind the search, the plan pictures and the writes in this run. For the whole route from sentence to playable country, read [the workflow article](/blog/agentic-modding-workflow).

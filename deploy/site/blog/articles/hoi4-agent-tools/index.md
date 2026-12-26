---
title: "HOI4 Agent Tools: how an agent sees a focus tree without starting the game"
short: "An MCP server that reads your mod the way the game layers it, draws focus trees and windows offline, writes map files and says so when it cannot tell."
date: 2026-12-26
kind: article
topic: "Agent Tools"
next: hoi4-imagegen
cover: cover.jpg
coverAlt: "The written island of Hy-Brasil close up: forest, grass and mountain ridges around a channel from the sea"
---

An agent that writes a focus tree cannot see it. A position is two numbers in a text file. Whether two branches collide, or an icon is missing, only shows on the focus screen, and the game takes minutes to get there. In the run I take the examples from, the four test loads took between 262 and 454 seconds on a busy PC.

That run started with one sentence, "Make me a Hy-Brasil mod." This is the opening branch the agent wrote, drawn by Agent Tools without the game.

::figure src="tree.webp" alt="Rendered focus tree with twelve focuses, the first with a chart and lantern icon, two exclusive roads and a merge at the bottom" caption="The Hy-Brasil opening branch as the tool draws it from the mod files. A tool render from the run, not a game screenshot." size="text"

## What it is

HOI4 Agent Tools is an MCP server. MCP (Model Context Protocol) is a standard way for a coding agent such as Claude Code or Codex to start a local program and call its functions, and the server is that program with functions for Hearts of Iron IV.

The functions look things up, check script, render focus trees, technology folders and windows, and edit focus trees, events, decisions and maps. The run used version 4.24.0. What I describe here is release 4.25.0.

## Reading the mod the way the game does

A mod is a layer on top of the game. A file at the same path replaces the earlier one, and `replace_path` in `descriptor.mod` unloads whole folders. A tool that reads only your mod folder misses most of what your script refers to. A tool that mixes everything up reports files the game never loads.

So the server builds one view in the game's order. Base game first, then the installed DLC folders, then dependencies, then your mod.

::drawing name="overlay" alt="Base game, DLC folders, dependencies and mod are layered into one view" caption="How the sources are layered before anything is looked up or drawn."

Every lookup and render works on that view. That is why a focus with an icon from the base game and a window with your own texture both come out right, without copying game art into the mod.

## From script to picture

::figure src="loop-tree.mp4" alt="A focus tree grows branch by branch from four to eleven focuses" caption="From another example mod, the Harbor Republic: a tree drawn again after each new branch. Tool renders, not a game screenshot." size="small"

The Hy-Brasil file behind the tree at the top:

```hoi4 common/national_focus/HYB_veil.txt, shortened
focus = {
	id = HYB_the_unmarked_chart
	icon = GFX_focus_hyb_the_unmarked_chart
	x = 4
	y = 0
}
focus = {
	id = HYB_the_currach_yards
	icon = GFX_goal_generic_build_navy
	prerequisite = { focus = HYB_the_unmarked_chart }
	x = 0
	y = 1
}
```

::drawing name="picture" alt="Six steps from script text to a rendered focus tree and a report" caption="Click through the steps. The game is never started."

The renderer takes sprites, textures, the font and `nationalfocusview.gui` from the installed game in load order. `available` and `bypass` triggers are not evaluated, so every focus looks as it would at the start of a game.

The first render of this tree came back with a warning, shown here in full. The agent changed one icon name and rendered again with no findings.

```text Warning of hoi4.focus_render
sprite GFX_goal_generic_research is not defined
in any loaded interface/*.gfx file
(focuses: HYB_the_seven_year_ledger)
```

## Windows with test values

A scripted window shows variables, and offline there are none. So the agent hands them in. For the mod's main window it passed `HYB_veil = 80`, four monthly drivers and the flag that opens it.

::pair left="window-render.webp" leftAlt="Tool render of the Veil window with test values 2, 3, minus 1 and 1" leftLabel="Render with test values" right="window-game.webp" rightAlt="The same window in the running game with drivers at 0" rightLabel="In game" caption="The same window from the same files. The game picture is from a test load that had already run the monthly effect three times, so the numbers differ. In both, the frame of the right panel runs into the button headings."

The render told the truth about the layout, including the flaw. A value nobody supplies stays unresolved. The tool does not make one up.

::figure src="loop-windows.mp4" alt="A window with overlapping buttons, the corrected window, then two events with their pictures" caption="Another example mod: a first draft with overlapping buttons, the corrected window, and events, all drawn offline with gui_render and event_render."

## Writing new land

A HOI4 map is a stack of bitmaps and text files that have to agree with each other. If they disagree, the game can crash while it loads. For Hy-Brasil the agent described coast and mountain ranges in a small geography file and made one `add_landmass` call.

::pair left="land-plan.webp" leftAlt="Plan picture of the island with its coast and invented hills" leftLabel="The plan" right="land-written.webp" rightAlt="The island as written into the map, with forest ground, rivers and mountains" rightLabel="Written into the map" caption="For the plan, a preview script of the modding kit draws the coast from the geography file and invents the hills. The written map is drawn by map_inspect with its look layer, which approximates the game."

::figure src="loop-map.mp4" alt="The game map, a sketched island in the Atlantic, then the island written into the map files" caption="A second example, in another mod: the game's own map, a sketch to agree on, and the new land in the map files. Drawn offline."

The answer listed every changed file. There were 24.

::drawing name="mapfiles" alt="One add_landmass call changes 24 files in eight groups" caption="The files of that one call, from the real answer."

The same answer carried warnings. The seven new states had no owner yet, and floating harbour positions needed a review. Both come from the server's map validation. New errors block a write, and a failed operation leaves no half written map behind.

One practical limit: on a map the size of the base game, a map write needs about 6 GB of free memory.

## Inspect before write

Rewrite tools change your source, so the order is fixed by habit and partly by the server. For maps, `map_inspect` returns a fingerprint of every map source. The agent passes it back with the write. If a file changed in between, the write is refused with `MAP_BASELINE_STALE`.

::drawing name="cycle" alt="Inspect, plan, write and check, with a refusal when the source changed" caption="The working cycle. A check without the game says nothing about behaviour in the game."

Changes go straight into your mod folder. Keep it in Git.

## A real question and answer

Later in the run the agent gave a scripted effect a parameter. HOI4 does not take one. It asked the server to check the file.

:::sides caption="Real file and real answer from the run. The answer is shortened to three of its six findings."
```hoi4 HYB_world_effects.txt, lines 35 to 52
HYB_world_reacts_open = {
	HYB_world_reach_all = { VIEW = open }
}

HYB_world_reacts_hold = {
	HYB_world_reach_all = { VIEW = hold }
}

HYB_world_reacts_witness = {
	HYB_world_reach_all = { VIEW = witness }
}

# The four countries of the Surfacing...
HYB_world_reach_all = {
	if = {
		limit = { country_exists = ENG }
		ENG = {
			HYB_world_set_view = { VIEW = $VIEW$ }
```
```json Answer of hoi4.script_validate
"code": "KNOWN_MISTAKE_SCRIPTED_ARGUMENTS",
"severity": "error",
"line": 36,
"message": "HYB_world_reach_all is called with
  a block, but a scripted effect or trigger
  takes no arguments. The game logs
  \"Invalid effect 'AMOUNT'\" ... Fix: Set a
  variable before the call ..."

"line": 40,  same finding
"line": 48,  "HYB_world_reach_all uses $VIEW$"
```
:::

The agent replaced the helper with one effect per case and the next check found no error. That took seconds. A game load would have taken minutes.

::figure src="loop-check.mp4" alt="A script check finds a misspelled command, names the right one, and passes after the fix" caption="A smaller example: one missing letter. The words are the tool's own answer, the picture around them is drawn for this page."

## When it answers "unresolved"

`mechanic_test` runs an effect against a state you declare and checks what you expect. The agent declared the island's starting variables, ran the monthly tick and expected the main value to rise from 80 to 82.

:::sides caption="Real call and answer from the run, both shortened."
```json What the agent asked
"state": { "HYB_veil": 80, "HYB_month": 12, ... },
"steps": [{ "kind": "effect", "source":
  { "kind": "scripted_effect",
    "id": "HYB_veil_monthly_tick" } }],
"assertions": [{ "id": "fog_pushes_up",
  "kind": "equals",
  "path": { "key": "HYB_veil" },
  "expected": "82" }]
```
```json What came back
"code": "MECHANIC_TEST_UNRESOLVED",
"passed": 0,
"failed": 0,
"unresolved": 3,
"status": "unresolved"
```
:::

It neither passed nor failed. When the server cannot work out what an operation does from the source, it marks it unresolved and will not guess a value. A guessed "passed" is worse than no answer, because you stop looking. In a later test load the same effect, called by command, moved the value from 80 to 82. That game started in month 1 and the offline test in month 12, so it supports the expectation without repeating the test.

## What went badly

> [!FAULT]
> Before the tree above existed, `focus_rewrite` refused the agent twelve times in a row. It did not know the shape of the `plan` argument. The tool's input schema only says "Complete national or continuous focus plan", and each error named the next missing or wrong field. After twelve tries the agent wrote the file by hand and used the server to render it. Release 4.25.0 did not change this.

What the twelve answers complained about, in order:

- Tries 1 to 4: the version number, then the id, `default` and `icons`
- Tries 5 to 7: an icon must be an object, with a kind and a sprite
- Tries 8 to 10: localisation, its title key, then `rawPassthrough`
- Tries 11 and 12: `cost` is an unknown field, and raw lines must be objects

That is a fault in my tool. Until it is fixed, point your agent at the minimal plan example in the [focus guide](https://github.com/hoopsmc/hoi4-agent-tools/blob/main/docs/focus.md) before it creates a tree from nothing.

## What it cannot do

- It does not run the game. Renders and tests are offline models.
- A clean check is not a working file. In the same run `script_validate` reported no finding for a file that used `@constants` as weights in `random_list`. The game then rejected nine of its lines in `error.log`.
- Parts of a script check stay partial. For many scripted helpers the caller decides the scope, and the answer says that scope rules were not applied there.
- It cannot tell you if a focus tree is fun or a country is fair.

## How to start

The short way is [HOI4 Agentic Setup](https://hoi4factory.app), which installs the server and registers it with your coding client. By hand you need Node.js 22.19 or later on the 22 line, or 24, and an installed Hearts of Iron IV.

```bash
npm install --global hoi4-agent-tools
hoi4-agent-tools-setup --print-client-config
```

Paste the printed block into your client's configuration, open your mod folder as the workspace and ask the agent to run `hoi4.mod_health`.

By default you get 13 core tools, because every listed tool costs context on each turn. Set `HOI4_AGENT_TOOLS_PROFILES` in the `env` block of the server to `core,map` for the map, or to `core,advanced` for the focus, event, window and technology editors.

## What it hands on

Agent Tools writes script and map files and draws what it can from art that already exists. New icons, portraits and flags come from [HOI4 Imagegen](/blog/hoi4-imagegen). What only the running game can answer goes to [HOI4 Live Tools](/blog/hoi4-live-tools).

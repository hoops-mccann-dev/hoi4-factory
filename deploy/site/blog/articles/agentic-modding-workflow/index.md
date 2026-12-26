---
title: "From one sentence to a country you can play: how an agent builds a HOI4 mod"
short: "An agent got the sentence \"Make me a Hy-Brasil mod.\" and two hours. The plan, the island, the art, 37 error lines, the repair, and how the tools work together."
date: 2026-12-26
updated: 2026-12-26
kind: article
topic: Workflow
order: 9
next: hoi4-agent-tools
cover: cover.jpg
coverAlt: "The start screen of Hearts of Iron IV with Hy-Brasil selected: a new island west of Ireland, its flag, its leader and the Start button"
---

Hy-Brasil is an island that never existed. Sailors drew it west of Ireland from 1325 on, wrapped in mist and visible once every seven years, and it stayed on charts for centuries. On 24 December an agent in Claude Code got a fresh mod folder and five words:

> Make me a Hy-Brasil mod.

77 minutes later the island stood in the game with a capital and a leader. Its army was missing, for a reason I come to below. After 97 minutes the army was there and the window of the country's own mechanic opened. After 118 minutes the last piece was in, and it broke something. The picture above is from that evening.

I use this one run for everything below, with the pictures it made and the answers it got. Most of the replies were written beforehand: build it live and very thorough, find the big mechanic yourself, and after that mostly "Use your suggestion, and show me a picture of it". Only the lines from the error log came from the run itself.

::drawing name="loop" alt="A loop: one sentence, plan, pictures of the plan, write, check, load the game, repair or your word, and the mod folder that remembers everything" caption="The whole way. Click through it or press play."

## What an agent is, in one picture

A language model reads text and writes text. It cannot open a file or start a game. The program around it, such as Claude Code or Codex, offers it a list of tools. The model answers with one call, the program runs it on your PC, and the result is added to the conversation. Then the model decides on the next step.

::drawing name="turn" alt="You ask, the model decides on one step, the client runs a tool, the tool changes files, and the answer goes back into the conversation" caption="One turn of the wheel. The model only knows what the answers tell it."

The Hy-Brasil run took 942 of these calls, two thirds of them by helpers that the agent started. Most are dull: read a file, search the wiki, write a file, check it.

This explains the main weakness too. A model has seen far less Hearts of Iron IV script than Python. Where it has no answer in front of it, it writes what looks likely, and the game is strict about likely. So the work goes into giving it answers: a place to look things up, a way to see what it made, and an error message soon after the mistake.

## Who does what

::drawing name="tools" alt="Agentic Setup prepares the agent. The kit tells it how to work. Agent Tools, Imagegen and Blender Tools work on the mod folder. The game loads it. Live Tools plays, the Script Extender adds commands" caption="One agent and seven tools around one folder."

- [HOI4 Agentic Setup](/blog/hoi4-agentic-setup) installs the others and connects the tools to your AI client. The Script Extender is an optional, experimental part on Windows.
- [The modding kit](/blog/agentic-hoi4-modding-kit) is the know-how: skills, specialist agents, an offline wiki and checks.
- [HOI4 Agent Tools](/blog/hoi4-agent-tools) reads, writes and draws script, focus trees, windows and maps.
- [HOI4 Imagegen](/blog/hoi4-imagegen) makes flags, portraits and icons in the files the game loads.
- [HOI4 Blender Tools](/blog/hoi4-blender-tools) opens, checks and exports 3D models.
- [HOI4 Live Tools](/blog/hoi4-live-tools) lets the agent play and test in the running game. It is experimental.
- [HOI4 Script Extender](/blog/hoi4-script-extender) adds commands the game does not have. It is an early release for Windows.

This run used the kit, Agent Tools and Imagegen, installed by hand. It had no 3D model and no extender, and a small script started the game. I come back to that.

## The plan: three mods before one

The first answer was a question: how thorough should this be, from a quick try to something built in stages? While it waited, four helpers searched the web for the legend, its later history, its look, and what other games had done with it.

Then it offered three different mods. In the first the island only half exists, and a value called the Veil says how real it is to the world. In the second it is a refuge for monks and pilgrims. In the third mapmakers run it as a fraud and have to keep up the lie. It recommended the first, with the third as its hidden truth.

The reply was to take the one it liked best. That choice went into a file called `vision.md`, as sentences you can test:

```text docs/mod/vision.md, shortened
[V-1] Every month the player can read in the Veil window why the island
      is more or less real, and can change it with a choice that has a price.
[V-2] The seven-year Surfacing is a moment the player prepares for and
      that changes the world.
```

Without this step an agent builds the average of all mods: a generic tree, plus 5 percent stability, an event nobody remembers. Each later feature had to name the sentence it serves.

Then came pictures of things that did not exist yet, the coast and the opening tree.

::pair left="plan-land.webp" leftAlt="A drawn outline of an island cut by a channel from the east" leftLabel="The plan, minute 28" right="island-built.webp" rightAlt="The same island as map terrain with forest, grass and mountain ridges" rightLabel="Written into the map, minute 43" caption="The shape follows the round island with a channel on the old charts. The plan is a sketch, and its hills are invented. The written map is drawn by Agent Tools without the game."

A wrong coast costs one sentence at minute 28. At minute 90 it costs states, ports and an army that stand on it.

## Writing: what depends on what

A country needs land to own. A division needs a province to stand in. A window needs values to show. The kit's plan puts the pieces in that order, and gives whatever does not wait for others to helpers.

::drawing name="order" alt="Land first, then the country, then focus tree, events and army, then window and AI. Art is made in parallel" caption="What waits for what. Art is slow and depends on little, so helpers make it on the side."

The island was one call. The agent described the coast in a small file and asked for provinces, rivers and states:

:::sides caption="The real call and its real answer, both shortened."
```json What the agent asked for
{
  "kind": "add_landmass",
  "geographyPath":
    "docs/mod/map/hybrasil_add_landmass.json",
  "look": "fertile",
  "provinces": { "landProvincePixels": 110 },
  "rivers": { "count": 4 },
  "states": {
    "provincesPerState": 12,
    "names": ["Channel Harbour", "The Spine",
      "Brendan Downs", "Western Cliffs",
      "Mistwood", "Dulcert Strand"]
  }
}
```
```json What Agent Tools answered
{
  "code": "MAP_CHANGES_APPLIED",
  "changedFiles": [
    "history/states/1082-Channel Harbour.txt",
    "map/provinces.bmp",
    "map/heightmap.bmp",
    "map/definition.csv",
    ...
  ]
}

"changedFilesTotal": 24

MAP_STATE_OWNER_MISSING: State 1084 has
no owner and is unsafe for many effects
```
:::

The warning is right, the country came later. The agent planned six states and got seven. It said so, named the seventh Nisbet Reach and asked whether the plan could be changed. That is what a helper should do: the plan said six, the map says seven, and you hear about it.

The focus tree is a text file with coordinates. An agent cannot see two branches crossing in a text file, so Agent Tools draws the tree with the icons and fonts of the installed game.

::figure src="tree.webp" size="text" alt="A focus tree with twelve focuses. Raise the Fog and Light the Channel exclude each other and meet again at The First Surfacing" caption="The opening twelve focuses. Raise the Fog hides the island longer, Light the Channel shows it early. Drawn from the mod's files, the game was not running."

## Art: a second pair of eyes

For flags, portraits and icons the agent wrote the description, Imagegen had the picture drawn and turned it into the sizes and formats of the game. Then a fresh helper, who had not seen the request, was shown the art under the name "X" and asked whether it could belong to another country.

It could. The first flag looked like Bangladesh, the leader like any Celtic matriarch. In the third round the verdict was still generic, and the point stayed open in the plan. The [Imagegen article](/blog/hoi4-imagegen) shows all versions.

The Veil window took two attempts. In this run the agent had a picture of the window and then built it from the frames and buttons of the base game, because the kit's guide told it to take only the look from the picture. It came out as a black box with small text. The game pictures further down still show that one.

A day later the window was built again with a changed guide. The picture is taken apart first: 34 measured parts, each frame, button and sign as its own texture, 24 of the parts live texts. After every render the window is laid beside the picture and the worst part is repaired. It took five rounds. A fresh helper then called both the same window, and still named the fog and the letters as different.

::pair left="window-idea.webp" leftAlt="A generated picture of a window called The Veil with a sea chart, a bar and three buttons" leftLabel="The idea, a generated picture" right="window-render.webp" rightAlt="The rebuilt window with the same frame, chart, bar and three buttons with signs" rightLabel="The window, drawn from its files, round five" caption="The second attempt. Texts, bar, fog and buttons are parts of a real interface file and follow the values of the country. Drawn by Agent Tools, the game was not running."

## From picture to 3D unit

Hy-Brasil fights with the game's own soldiers and ships. A unit of its own takes a longer way: a reference picture, a generated model, cleaning, a skeleton, animations, export, and a check of the finished file.

::pair left="tank-picture.webp" leftAlt="Picture of a bronze and blue tank, seen from the side" leftLabel="The picture" right="tank-model.webp" rightAlt="The tank as a 3D model" rightLabel="The model made from it" caption="A tank from the modding kit's own example, not from this run."

This step costs money at the service that generates the model, and it needs the most human looking of all. [Blender Tools](/blog/hoi4-blender-tools) has the details.

## Four questions, from cheap to slow

::drawing name="sieves" alt="Four checks: is every command real, does it look right, does the game accept it, does it work in play" caption="Every check lets something through that the next one catches."

The first two run without the game. Agent Tools compares each command with the documentation that comes with the installed game. It draws trees and windows. The kit's own checks look for missing texts, missing pictures and known traps.

Sometimes the right answer is that a tool cannot tell. The agent wrote the monthly rule of the Veil and asked an offline test whether 80 becomes 82. The answer was `MECHANIC_TEST_UNRESOLVED`, with 0 passed and 0 failed. The agent wrote down that the numbers were unproven until the game had run. A tool that guesses "passed" here would have cost more than no tool.

Then the game. By minute 77 a script had started the mod in a separate Linux copy, picked Hy-Brasil, called the monthly rule three times and read `error.log`. That also answered the question from before: the first call moved the Veil from 80 to 82.

::figure src="first-load.webp" alt="The running game: Hy-Brasil west of Ireland, a window National Focus Completed, and 37 errors in the corner" caption="Load 1. The island is there. The script completed the first focus to see whether it works. The corner counts 37 errors in all, 20 lines name the mod."

## The repair

The checks without the game had passed. The game disagreed in two places:

```text error.log after load 1, two of the 20 lines
Error: unexpected token in file: "common/units/names_divisions/HYB_names.txt"
  near line: 16 ( Bresal's Spearmen )
Error: "Unknown effect-type: oob, near line: 56"
  in file: "history/countries/HYB - Hy-Brasil.txt" near line: 57
```

The agent got these lines as the next message. It opened both files and found two habits of its own:

:::sides caption="The country's history file before and after. The army now always loads, the fleet depends on the DLC."
```hoi4 Before
if = {
	limit = { has_dlc = "Man the Guns" }
	...
	oob = "HYB_1936"
}
else = {
	oob = "HYB_1936_legacy"
}
```
```hoi4 After
set_oob = "HYB_1936"

if = {
	limit = { has_dlc = "Man the Guns" }
	...
	set_naval_oob = "HYB_1936_naval"
	else = {
		set_naval_oob = "HYB_1936_naval_legacy"
	}
}
```
:::

`oob` is a line of the history file itself, at the top level or in a date block. Inside an `if` it has to be `set_oob`. Because of these lines the island had started without its army. The name list used a block that no file of the base game uses, so it was removed. In load 2 the army was there, and no line named the mod.

::drawing name="loads" alt="Error lines that name the mod in five loads: 20, 0, 0, 37, 0" caption="Error lines that name the mod, load by load. Load 5 is the repaired copy of the next day. One more load after it, for the Lift action below, was clean as well."

The last piece brought them back. It gave the island one of three secrets by chance, and the agent had written the chances as named constants:

:::sides caption="Nine rows were written like this. The game reads the name before the equals sign as a second definition."
```hoi4 Minute 118
random_list = {
	@HYB_TRUTH_WEIGHT_REAL = {
		...
	}
}
```
```hoi4 The next day
random_list = {
	35 = {
		...
	}
}
```
:::

37 lines, and one of them says it plainly: all entries have 0 chance to happen. The offline checks had found nothing. The run ended there, at its limit of two hours. The next day the nine rows were written as numbers, the mod was loaded again, and no line named it.

The rule moved again, from 80 to 82. In one more load the script called the action behind the Lift button, and the Veil fell from 82 to 70.

::pair left="veil-82.webp" leftAlt="The Veil window in the game, Veil 82 of 100" leftLabel="After the monthly rule: 82" right="veil-70.webp" rightAlt="The same window, Veil 70 of 100 and a shorter bar" rightLabel="After Lift: 70" caption="The repaired mod in the running game, two loads. A script called the rule, opened the window and called the action. No hand clicked a button."

The `oob` line, the name list and the constants are now checks in the kit's source, for every mod. Setup installs them, the older ZIP of the kit does not have them yet. This is the most useful part of the run, because the next agent has to find a new mistake.

## What is still missing

The script of this run can start a mod and read a log. It cannot open a menu, take a decision or notice that a text runs out of its box. That is what [Live Tools](/blog/hoi4-live-tools) is for: it reads the running game, clicks like a player, checks what the click did and reports findings with file and line.

::figure src="loop-poland.mp4" alt="Battle plan arrows moving across Poland in the running game" caption="The running game, from the footage of the Live Tools trailer. This is the base game, not Hy-Brasil."

And nobody has played this mod for an evening. It loads and its rule moves. Whether hiding an island for three years is fun is still unknown, and no tool here answers that.

> [!LIMIT]
> Two hours gave a prototype: 12 focuses, 21 events, 14 decisions, one mechanic with a window, an army, a fleet, a flag and four portraits. A longer history, balance and a long focus tree are more work, done in the same loop, piece by piece. A slow PC, a picture limit of your plan or a new game version makes it slower.

## Try it with your own sentence

1. Install [HOI4 Agentic Setup](https://hoi4factory.app/downloads) and make a new mod with it. You need the game and an AI client such as Claude Code or Codex.
2. Open the folder in the client and say what you want, in one sentence.
3. Answer the question about size. For a first evening take the small one.
4. Look at the pictures of the plan. This is the cheapest moment to change your mind.
5. Start the game after each piece and paste what `error.log` says about your mod.

The mod folder keeps the plan, the decisions and the list of open work. Close the chat, open a new one tomorrow and say "go on".

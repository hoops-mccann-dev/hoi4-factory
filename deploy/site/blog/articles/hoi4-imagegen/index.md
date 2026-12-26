---
title: "From one large picture to a flag, a portrait and a focus icon the game can load"
short: "A picture model draws big. Hearts of Iron IV wants exact sizes, its own file formats and a sprite entry. HOI4 Imagegen does the part in between."
date: 2026-12-26
kind: article
topic: Imagegen
next: hoi4-agent-tools
cover: cover.jpg
coverAlt: "A leader portrait, a flag and a focus icon for Hy-Brasil, each enlarged from its game size"
---

Ask a picture model for a flag of Hy-Brasil and you get a fine drawing, 1575 by 999 pixels, as a PNG. The game wants three TGA files of 82x52, 41x26 and 10x7 pixels, each in its own folder under a name built from the country tag.

::pair left="raw-flag.webp" leftAlt="The flag as the model drew it, a bronze disc with a channel on green" leftLabel="From the model, 1575x999" right="game-flag.webp" rightAlt="The same flag at 82x52 pixels, enlarged" rightLabel="In the mod, 82x52" caption="The first flag of the Hy-Brasil run, 24 December. The small one is the real 82x52 file, enlarged seven times."

A portrait has to be 156x210 with the face at the height the game's leaders have it. A focus icon is 100x88, transparent around the motif, saved as DDS, and it needs a sprite entry in a `.gfx` file. Each of these is a small job. A country needs dozens of them.

## What it does

[HOI4 Imagegen](https://github.com/hoopsmc/hoi4-imagegen-mcp) is an MCP server and a command line tool. MCP is the protocol that lets a coding agent such as Claude Code or Codex call outside tools. You say what you want to see. The tool plans the picture, has it drawn, fits it to the game, checks it and installs the files.

Every asset belongs to a **family**: `focus`, `flag`, `leader_portrait`, `news_event` and so on, 52 still ones and 4 animated sprites. The family decides the canvas, the file format, the name, the processing and the checks. The sizes were measured on the installed game's files.

::figure src="loop-sprites.mp4" alt="Four animated sprites: a turning cog, a glowing frame, a lamp that lights up and a scrolling chevron" caption="The four animated sprite families, from the gallery of the project." size="small"

- `focus`: 100x88, DDS
- `flag`: 82x52, 41x26 and 10x7, TGA
- `leader_portrait`: 156x210, DDS
- `advisor_card`: 65x67, DDS
- `news_event`: 397x153, DDS
- `report_event`: 210x176, DDS

## One picture, station by station

::drawing name="stations" alt="The nine stations from the brief to the sprite entry" caption="The way of one asset. Click through the stations."

The **plan** costs nothing. It returns the finished prompt, the reference pictures it chose, the provider, the model and the output paths. References come from your mod's own pinned styles and art first, then from the example art of the modding kit, then from vanilla. Nothing is sent until the call is approved.

**Generation** goes through one of several routes. The default is your own ChatGPT sign-in: `hoi4-imagegen login` opens the browser once, and no API key is needed. Pictures count toward your plan's allowance. You can use an OpenAI, Gemini or fal key instead, or ComfyUI on your own machine or a RunPod Pod.

> [!LIMIT]
> The sign-in route calls a ChatGPT backend that OpenAI does not document for other tools. It can change or be blocked without notice, and heavy use counts against your plan.

**Processing** is fixed per family, and the caller cannot leave it out. An icon is trimmed to its motif and fitted into the canvas with a margin. A caller may add a few steps in front, for example `chroma_key` to cut a flat background colour away. A portrait is cropped around the face that a small detection network finds, framed like vanilla's leaders. A flag is flattened and scaled three times.

::drawing name="ladder" alt="One large picture becomes three flag files in three folders" caption="One flag, three files. The paths are the ones from the run."

::pair left="raw-face.webp" leftAlt="The portrait as drawn, with much room around the woman" leftLabel="From the model, 1080x1456" right="game-face.webp" rightAlt="The same portrait cropped and scaled to 156x210" rightLabel="In the mod, 156x210" caption="The leader of Hy-Brasil, first version. The crop sits around the face. The small version is enlarged three times."

::pair left="raw-icon.webp" leftAlt="A sea chart and a lantern in a ring of mist, large" leftLabel="From the model, 1337x1176" right="game-icon.webp" rightAlt="The same motif at 100x88 pixels, enlarged" rightLabel="In the mod, 100x88" caption="A focus icon. It arrived transparent, was trimmed and fitted to 100x88. The small version is enlarged five times."

## What has to pass before a file is installed

::drawing name="check" alt="Three kinds of checks: the file, the comparison with the game, the reviewer's questions" caption="The three gates for a flag. Other families have their own lists."

`hoi4.image_validate` reads the file: size, transparency, margins, colour fringe, a checkerboard that the model painted where it meant transparency, the DDS or TGA layout. A pass means the file is right. It does not mean the art is good.

`hoi4.image_preview` makes a contact sheet at game size and enlarged, on dark and light ground, and a second sheet beside six typical vanilla pictures of the same family. That second sheet holds game pixels, so it is written outside your mod folder.

::figure src="sheet-flag.webp" alt="Contact sheet of one flag version: small and enlarged, with other flags of the mod below" caption="A real contact sheet from the run, version 5 of the flag. Top: game size and six times. Below, the 10x7 file, then three flags already in the mod as references, two of them variants for other ideologies."

::figure src="beside-vanilla.webp" alt="Three focus icons of the game next to the one from the run" caption="Put together for this article from the public gallery's vanilla references (Hearts of Iron IV, Paradox Interactive) and the icon of this run, all twice their size."

`hoi4.image_review` runs a measured comparison with the family's vanilla files: how large the motif is, where it sits, its proportions, how saturated it is. Then a reviewer answers the family's questions. The tool refuses an approval under the maker's own name. It cannot see who is behind a name, so hand the review to a second agent or do it yourself. The approval belongs to the exact file. If one byte changes, `hoi4.image_install` refuses.

## The flag from question to result

The run started with one sentence, "Make me a Hy-Brasil mod.", using HOI4 Imagegen 1.0.1. For the flag, the helper agent wrote this. The answers are shortened.

:::sides caption="Generating and processing. The brief is shortened. The idempotency key means that a repeat of the call does not pay twice."
```json What the agent sent
hoi4.image_flag
{"family": "flag",
 "feature_slug": "style_round",
 "asset": "HYB",
 "made_by": "flag-artist",
 "brief": "A national flag, 82:52 landscape, flat vector style, 1930s national flag. Deep Atlantic green field (#4A705C). In the centre one large bronze disc (#CD7F32) cut across by a single narrow horizontal channel [...] No text [...]",
 "approve": true,
 "idempotency_key": "hyb-flag-base-v1"}

hoi4.image_process
{"candidate_id": "style_round.HYB-v1"}
```
```json What came back
{"generated": true,
 "candidates": [{
   "candidate_id": "style_round.HYB-v1",
   "path": "docs/assets/style_round/source_png/HYB-v1.png"}]}

{"artifact_id": "style_round.HYB-v1-p1",
 "size": [82, 52],
 "companions": [
   {"key": "medium", "size": [41, 26]},
   {"key": "small", "size": [10, 7]}],
 "finishers": [{"name": "flag_ladder"}]}
```
:::

:::sides caption="Review and install. In this run the helper that made the flag also reviewed it, under a second name."
```json What was sent
hoi4.image_review
{"target": "style_round.HYB-v1-p1",
 "verdict": "approved",
 "reviewer": "flag-reviewer",
 "answers": {
   "shows_brief_subject": true,
   "vanilla_style": true,
   "readable_at_normal_size": true,
   "readable_at_small_size": true,
   "distinct_from_other_flags": true,
   "no_text_or_watermark": true}}

hoi4.image_install
{"target": "style_round.HYB-v1-p1",
 "approval_id": "apr-6903e9090fc9b391"}
```
```json What came back
{"approval_id": "apr-6903e9090fc9b391",
 "independent": true}

{"final_files": [
  {"path": "gfx/flags/HYB.tga"},
  {"path": "gfx/flags/medium/HYB.tga"},
  {"path": "gfx/flags/small/HYB.tga"}],
 "script": "no script: the game loads gfx/flags/<TAG>[_ideology].tga [...]"}
```
:::

From the finished plan to three files on disk took 38 seconds.

## Approved is not the same as good

Then the [modding kit](/blog/agentic-hoi4-modding-kit) that drove the run did something the tool cannot do. It showed the pictures to a fresh agent that knew the country only as "X" and asked whether they could belong to any other. The flag, it said, was closest to Bangladesh.

::drawing name="judges" alt="The checks and the reviewer passed the first flag, a stranger called it generic" caption="Four judges of one flag. The third one is the mod kit's identity test, not part of Imagegen."

So the agent tried again, and again.

::row src="flag-v1.webp, flag-v3.webp, flag-v4.webp, flag-v5.webp" alt="Version 1, a bronze disc on green | Version 3, an open neck ring over mist | Version 4, the ring around the disc over waves | Version 5, the disc dissolving into mist" caption="Versions 1, 3, 4 and 5 at game size, enlarged four times. The outside judge on version 3: it would suit Ireland, Gaelic Scotland, Brittany or any invented Atlantic island."

Versions 1, 3 and 4 had passed a review by their own maker. The outside judge still called them generic, versions 3 and 4 as Celtic. Version 5 was the first flag that a really separate agent reviewed, and it was sent back at once: no hard line at the split, the disc too large, and at 10x7 "the channel is gone and the flag collapses to a green block". No approval was issued, so it could not be installed. The run reached its limit on pictures before a version 6, and the mod kept version 4.

::figure src="ingame-flag.webp" alt="The top bar of the game with the Hy-Brasil flag" caption="Version 4 in the game's top bar, from the load of the mod that evening."

The portrait went the same road. The first one was approved and then judged a generic Celtic, Irish or Scottish matriarch. The last one carries the island sign on a badge and on the ledger.

::row src="face-v1.webp, face-v3.webp, face-v5.webp" alt="First portrait, a woman in a brown cloak | Third, with a ledger in mist | Fifth, with the island sign on badge and book" caption="Versions 1, 3 and 5. Version 5 is in the mod. The outside judge still read her as an Irish matriarch and called the badges minor details."

The focus icon needed one correction. The island on the chart was a ragged shape that would turn to mud at 100x88, so the agent used `hoi4.image_edit`: keep the composition, redraw the island as a solid bronze disc with a bold channel.

::pair left="icon-v1.webp" leftAlt="The chart with a jagged island" leftLabel="Version 1" right="icon-v2.webp" rightAlt="The chart with a round disc cut by a channel" rightLabel="After the edit" caption="The same picture before and after one edit call. Version 2 was approved and installed."

In the whole run 26 pictures were generated and 6 edited. Every prompt, version, verdict and installed file is written into a ledger in the mod folder.

## Into the mod's files

Most art is invisible to the game until a sprite names it. By default install writes the snippet into `docs/assets/<feature>/gfx_handoff.md`, so that one agent owns the `.gfx` files. With `mode: register` it inserts the entry itself. In the run it stayed a note, and the main agent put it into this file:

```hoi4 interface/HYB_style_round_portraits.gfx
spriteTypes = {
	spriteType = {
		name = "GFX_portrait_hyb_eithne_ni_bhreasail"
		texturefile = "gfx/leaders/style_round/portrait_hyb_eithne_ni_bhreasail.dds"
	}
}
```

A focus icon gets a second entry ending in `_shine`, the one the game animates. Without it the game draws a `?`. Flags need no entry, the game loads them by file name.

## What it cannot do

- It never starts the game. "Installed" means the file is in place, not that you have seen it there.
- The measured checks and the reviewer can pass a dull picture, and an agent that reviews its own work under another name gets through. Look at it yourself and ask again.
- The vanilla comparison needs the game installed. `gui_texture`, `super_event` and the animations have no vanilla files to compare with.
- It writes the picture, not the rest. A landmark still needs its 3D entity, and a technology needs its place in the tree.
- The runs with real OpenAI, Gemini and fal API keys are not verified yet. The binaries are unsigned, so Windows and macOS may warn.

## How to start

The short way is [HOI4 Agentic Setup](/blog/hoi4-agentic-setup) 0.9.2 or later: tick **Install hoi4-imagegen** on the image step. It installs the release into your mod, writes the MCP entry and opens the sign-in.

By hand, download the archive from the [releases](https://github.com/hoopsmc/hoi4-imagegen-mcp/releases), put the two programs on your `PATH`, then:

```
hoi4-imagegen login
hoi4-imagegen --project-root . doctor
```

For Claude Code, put this in `.mcp.json` and ask for a picture:

```json .mcp.json
{
  "mcpServers": {
    "hoi4_imagegen": {
      "command": "hoi4-imagegen-mcp",
      "args": ["--project-root", "."]
    }
  }
}
```

## What the next tool does with it

The art is now ordinary mod files. [HOI4 Agent Tools](/blog/hoi4-agent-tools) reads them and draws the focus tree and your windows with them, without starting the game. That is where you see whether an icon holds up among its neighbours and whether a chart fits its frame.

::figure src="tree.webp" alt="The Hy-Brasil focus tree with the new icon on the first focus" caption="An offline render by HOI4 Agent Tools. The first focus carries the new chart icon, the others still use the game's."

::figure src="ingame-window.webp" alt="The Veil window in the game with a pale sea chart on the left" caption="The mod's own window in the game. The sea chart on the left was made with the gui_texture family."

For 3D models there is one family that is not game art: `model_reference` makes the input picture for an image-to-3D tool, and install refuses it. What comes out of that tool can be opened, checked and exported with [HOI4 Blender Tools](/blog/hoi4-blender-tools).

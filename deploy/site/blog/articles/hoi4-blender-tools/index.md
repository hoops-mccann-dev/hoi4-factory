---
title: "From one picture to a moving unit in Hearts of Iron IV"
short: "How the kit's 3D workflow turns a picture into a unit, what the game's mesh and animation files hold, and why I wrote HOI4 Blender Tools to open and check them."
date: 2026-12-26
kind: article
topic: Blender Tools
next: hoi4-live-tools
cover: cover.jpg
coverAlt: "A blue and grey propeller aircraft rendered in Blender beside the title HOI4 Blender Tools"
---

The add-on used before for the game's models did three things to files that nobody had asked for.

- **It split edges.** The import marked faces as flat-shaded, and the export then split every corner of those faces. An edited model could end up with more than the 65,535 vertices one material can hold.
- **It wrote the wrong speed.** It put the frame rate of the Blender scene into the animation. A new scene runs at 24 frames a second. Most of the game's soldiers play at about 30.
- **It cut and padded clips.** The export command ignored its own start and end frames unless a separate scene setting was on. Clips came out at 80 or 85 frames, whatever their real length was.

None of these stops the export. You find them later, in a file check or in the game. Each has a workaround, and the workarounds were written. I did not want to depend on remembering all of them every time a model is touched, so I wrote [HOI4 Blender Tools](https://github.com/hoopsmc/hoi4-blender-tools).

::drawing name="split" alt="Two triangles share two vertices when smooth, 4 in total. Split apart they need 6. One material holds at most 65,535 vertices" caption="Why a flat face costs vertices. Each vertex has one normal, so two faces that shade differently cannot share a corner. The 24 vertices of a sharp box are noted in the kit's repair script."

## What the add-on does

It is a Blender extension for version 5.1 or 5.2, under GPL-3.0-or-later. Release 0.1.0 does this:

- Imports and exports meshes, materials, UV layers, skin weights, bones, collision shapes and locators.
- Keeps the frame rate of an imported animation, whatever your scene is set to.
- **Check for HOI4** looks for missing bones, invalid weights, loose vertices, unapplied scale and textures that cannot be found.
- **Map Distance** shows the unit at about the size it has on the map.
- The file checks also run from Python or a terminal, without Blender.

::figure src="scout-turn.mp4" alt="The Scout aircraft turning" caption="The Scout, an original model in the repository, written as a game mesh and opened again with the add-on. Rendered in Blender."

## What is inside a .mesh

A `.mesh` is a tree of named blocks with typed lists of numbers. A **vertex** is one corner as the graphics card sees it: a position, a normal (which way the surface faces there), a tangent and a point on the texture. Triangles are three vertex numbers each. If two faces need a different normal or texture point at the same spot, that spot becomes two vertices, and the count goes up without the shape changing. The limit is 65,535 per material.

A **bone** is one joint of the skeleton, with a parent. **Weights** say how much each bone drags a vertex, with up to four bones for each. A **locator** is a named point that hangs on a bone, such as `head`. The game can attach things there, for example a muzzle flash.

::drawing name="mesh" alt="The blocks of the German infantry mesh: 1,800 vertices, four weights a vertex, material with three textures, 33 bones, four locators and a collision box" caption="Read with the add-on's file reader from the GER_infantry.mesh of an installed game. The numbers are from the file."

## What is inside an .anim

An animation has no curves. It has a frame rate, a number of samples and, for every bone, a start position, turn and size. Bones that move put their values into long lists, one frame after the other. The add-on counts a clip as `(samples - 1) / fps` seconds. So the frame rate is part of the motion. If you animate for 30 and the file says 24, the same poses play a quarter longer, and sounds that you timed in seconds no longer meet the movement.

::drawing name="clip" alt="One clip holds fps, sample count, bone blocks and sample lists. With fps 24 instead of 30 the same 31 poses last 1.25 seconds instead of 1" caption="The top row is the infantry's moving clip from the game. The lower two bars are an example with 31 poses."

## One question, one real answer

The question to the checker: does the soldiers' own moving clip run at exactly 30?

:::sides caption="Run on the files of an installed game. The list of 33 bone names is cut from the answer."
```sh The question
python -m hoi4_blender_tools.cli check \
  GER_infantry_moving_rifle.anim \
  --rig GER_infantry.mesh \
  --fps 30
```
```json The answer
{"ok": false, "issues": [{
   "severity": "error", "code": "FPS",
   "where": "info/fps",
   "message": "Unexpected clip rate",
   "expected": 30.0, "observed": 30.75}],
 "type": "anim", "fps": 30.75,
 "samples": 41, "bones": ["Root", "Hip", "..."]}
```
:::

It does not. Most of the game's soldier clips carry a rate between 30.0 and 30.9, a few run at about 15. `--fps` is a strict comparison for clips you made yourself, so leave it out to accept the rate in the file. The add-on keeps 30.75 as it is.

## Why the test is byte for byte

A model that looks right after import can still have lost something: the order of a list, a second bone with the same name, a field with no values. You do not see that in a render. So the test is the strictest one I could think of. Read the file, write it again, compare every byte.

The reader and writer did that with 1,083 meshes and 1,208 animations from my installed game, and all 2,291 came out identical. One more file there declares 538,976,258 elements while being 25,163 bytes long, and the reader refuses it.

This proves reading and writing. It says nothing about how Blender shows a model. In a separate trial with 27 meshes and 27 clips in Blender 5.2.2, sampled vertex positions differed by less than 0.000027 model units.

## Looking at it the way a player does

**Check for HOI4** runs on the objects you selected. It reads them as the export would, so the fault shows before the file is written.

::figure src="scout-edges.webp" alt="The Scout with the edges of all its triangles drawn" caption="The Scout's 17,536 triangles in 15 material groups. Picture from the repository."

A model that is lovely up close can be a blob on the map. **Map Distance** turns the view to a fixed angle, without perspective, and zooms until the selection is 64 pixels tall. You can change the number. The light is Blender's, so the final look is still the game's.

::figure src="map-distance.webp" alt="The Scout up close and at map size" caption="The same model up close and small, as seen from far away. Picture from the repository."

## How a picture becomes a unit

The add-on opens and checks files. Making a new unit is the job of the 3D workflow in the [Agentic HOI4 Modding kit](/blog/agentic-hoi4-modding-kit): your coding agent runs it, and you make the decisions.

::drawing name="route" alt="Nine steps from reference picture to unit on the map, with who does each and what costs credits" caption="The route as the kit's 3D unit skill and guide describe it, for the Tripo generator."

::pair left="tank-picture.webp" leftAlt="Picture of a bronze and blue light tank" leftLabel="Picture" right="tank-model.webp" rightAlt="The 3D model made from that picture" rightLabel="Model" caption="The reference picture, made with hoi4-imagegen, and the model Tripo built from it, before the kit turns it into game files. From the kit's README."

::figure src="loop-unit.mp4" alt="A light tank from one picture to a model, its textures and a driving unit" caption="Another light tank of the kit: one picture, the model, its textures, and the unit driving. Rendered in Blender, not in the game."

A standard military unit reuses what the game already proves. A tank goes on the game's light tank skeleton with its idle, move, attack and death clips, and its entity is a copy of the game's. An **entity** is the text block that says which mesh and which clips a unit uses. Guns, ships and planes also lean on the game's clips. Soldiers are different: they get Tripo's rig and clips, and the Blender stage fits them to the game's size, ground and bone limit.

The export step of the kit still writes its files with the community add-on `io_pdx_mesh`, with the three workarounds from the top built into its scripts. HOI4 Blender Tools reads every exported file as a second, independent reader. When you open a finished unit to look at it, do it with my add-on. Export the kit's own units only through the kit.

### What costs money

The generator is a paid service with its own account. These are the kit's readings from a Tripo Pro plan in late 2026. Check the button before you press it.

- Model of a soldier from one picture: **30 credits**. The kit expects 65 to 130 for a tank and up to 120 for a gun, plane or ship.
- Auto-rig: **20 credits**
- One animation made from text: **20 credits**
- Preset animations in the web app, and the export: **free**

A foot unit with empty hands, where presets fit, comes to 50 credits. Through Tripo's server for agents (MCP) preset clips cost about 10 each, so the same unit is about 100. A free account can try the route, with public models for non-commercial use. The steps on your PC cost no credits. Your agent asks for a credit budget for each unit and stops there. Your coding agent's own plan is a separate cost.

## What it cannot do

- You can rename the parts and locators of an imported model. You cannot add new ones to it.
- An imported mesh must keep its material groups, skeleton, rest pose and locators, or the export is refused.
- It is tested in Blender 5.1.2 and 5.2.2 LTS only.
- A passed check means the file is sound. It does not mean the unit looks good.

> [!LIMIT]
> Not every kind of unit is proven in the kit's workflow. A light tank has passed. Planes and ships have passed only with test models, winged four-legged beasts not at all, and weapons in a soldier's hands are still the open part. The table at the top of the kit's [3D units guide](https://github.com/hoopsmc/Agentic-HOI4-Modding/blob/main/docs/3d-units.md) is the current list. Read it before you spend credits.

## How to start

To open and check models:

1. Download `hoi4_blender_tools-0.1.0.zip` from the [latest release](https://github.com/hoopsmc/hoi4-blender-tools/releases/latest). Do not unpack it.
2. In Blender, open **Edit → Preferences → Get Extensions**, open the menu at the top right, choose **Install from Disk** and pick the ZIP.
3. In the 3D Viewport press **N**, open the **HOI4** tab, then **File → Import → Hearts of Iron IV (.mesh)**.

To make new units, tick **3D models workflow** in [HOI4 Agentic Setup](/blog/hoi4-agentic-setup), which installs this add-on too, and tell your agent: "Make a 3D unit for ... with the hoi4-3d-model-pipeline skill."

## What happens next

The kit's wiring step writes the `.gfx` and `.asset` files and checks that every entity, mesh, animation and texture name resolves. If the game later logs a missing model, [HOI4 Agent Tools](/blog/hoi4-agent-tools) can explain the line. The unit on the map you see when the game loads it, when you play or through [HOI4 Live Tools](/blog/hoi4-live-tools).

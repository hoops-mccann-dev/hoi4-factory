---
name: results-panel
description: "Use when a lane has finished visual work and reports it, such as 3D models, portraits, a small icon set, an interface window, event pictures, flags, maps, a website or a video. Write one small file per result, run one command, and update the one private page of the project, where each result stands beside its reference. For things to decide use review-panel."
---

# Results panel

## Trigger and inputs

Use this when a lane has finished visual work and reports it: 3D models, portraits, a small icon set, an interface window, event pictures, flags, maps, a website or a video. Each project has one panel on one link. Every finished result is added to it, never a new page and never one page per picture. It shows and asks nothing. When something has to be decided, use `review-panel` instead.

Only finished work goes in. Somebody else looked at it and passed it, and you looked at it yourself. Work with a known fault stays out until it is repaired. When a fault shows up later, `repair` says so on the page until a new pass. You write one small file per result and run one command. Never write or change page code for a panel.

## Procedure

### 1. Write one file per result

The project's folder is `.work/results-panels/<project>/` in the main checkout. Its files and pages are private and are never committed. Add `results/<id>.json` with its pictures beside it, or paths from that folder. Several chats can add results at the same time, because nobody edits a common file. A filled example with invented pictures is `scripts/results-panel/example/`.

```json
{
  "group": "Portraits", "name": "The lighthouse keeper", "text": "Leader of the harbour town.",
  "state": "in the mod", "finished": "2026-03-02", "reviewed": {"by": "asset-review", "on": "2026-03-02"},
  "views": [
    {"role": "reference", "label": "Original", "src": "keeper-1.png"},
    {"role": "step", "label": "Restored", "src": "keeper-2.png"},
    {"role": "result", "label": "Final", "src": "keeper-3.png"}
  ]
}
```

| Field | Content |
|---|---|
| `group` | The filter button it belongs to, such as "3D units". Use a group that exists |
| `name`, `text` | What the maintainer would call it, and one plain line on what it is |
| `state` | A short name from `states` in `project.json`. The page shows its sentence |
| `finished`, `reviewed` | The day it was finished, and who else passed it on which day |
| `repair` | One sentence such as "Being repaired: the grip." It replaces the state and moves the result to the end. After the new pass, remove it and show the old picture as `before` beside the new `result` |
| `count` | How many pieces of this style exist, when a few stand for a family |
| `link` | The live thing, such as a website |

| `role` | What it is |
|---|---|
| `reference`, `before`, `step` | What came before. Stands left, in this order |
| `result` | The finished thing, right. A picture, or an MP4. Needed, except for an icon set |
| `icon` | One icon of a small set, at most 24. The page shows them at real size and enlarged |
| `real-size` | A picture at the size people see it, saved at twice that size for sharp screens |
| `model` | A GLB to turn. Its animations become buttons |
| `sheet` | A review sheet that opens on a tap |
| `try` | A working prototype: a web address, or one HTML file that needs no other file |

Typical results: a 3D unit has `reference`, `result`, `real-size`, `model` and `sheet` views: idle, walk, attack, defend, retreat, death, and at the end both hands at rest and in the attack if it carries something, and the view behind the shield. A portrait has original, restored and final. A window has the target picture as `reference`, the real result, and the prototype as `try`. Two pictures of the same shape get a slider by themselves.

A new project needs `project.json` once. For a HOI4 mod:

```json
{
  "title": "Harbour mod, finished work",
  "states": {
    "passed": "Passed review. Not in the mod and not seen in the game yet.",
    "in the mod": "In the mod. Not seen in the game yet.",
    "seen in the game": "In the mod and seen in the game."
  }
}
```

The state is the truth on the day you show it. A render or an offline check is never `seen in the game`. When it changes, change it in the result's file and update the page.

For a 3D unit, one command makes the model to turn, the large picture and the map-size picture from the unit's game files. It writes `model.glb`, `finished.png` and `map.png`:

`scripts/py.sh scripts/results-panel/unit_model.py <folder with the .mesh and .anim files> <project folder>/results/<id> --kit <the kit's .tools/3d_pipeline>`

For a unit that carries something it also writes `hands-idle.png` and `hands-attack.png`: the right hand above, the left hand below, each from two sides. `shield.png` shows the arm behind a shield. An archer is shown at full draw, and his flying arrow counts for nothing. The command prints the distance from shield to arm and warns with `LOOSE` when rivets or other pieces leave the body in a movement. Look at the pictures and turn the model before you add the unit. Fingers go around the grip and not through it, no hand is torn, the wrist is closed, a shield is held by a strap or a handle, and nothing floats. A unit that fails goes back to its lane.

For something that flies, add `--air <scale of its entity> --beside <.mesh of a game aircraft> <scale of that entity>`. The map-size picture then shows both at their true size.

For a rider, add `--mount <folder of the mount> <.asset with the entities of both>`. He then sits on the mount as in the game. Look at the saddle, at the boots in the stirrups and at both on the ground after the fall.

### 2. Run the one command

`scripts/py.sh scripts/results_panel.py .work/results-panels/<project>`

If it names faults, correct the file of that result and run it again. It gathers all results, newest first, gives each new one a lasting number, writes `out`, and prints the files to send.

### 3. Look, then show

1. Run the command with `--serve` in the background and look at the printed address at 390 and 1200 pixels. Stop it afterwards. Compare each new result with its reference.
2. Call `publish_files` of the `claude-artifacts` server with the printed arguments. The page is private. Pictures of an unreleased mod go nowhere else. After the first time, the command prints only what changed and the link stays.
3. Run the command with `--published <slug> <version>` from the answer.
4. Write the link and one plain line in the chat, or give both to the coordinator.

If the server answers that the version is no longer live, another chat updated the page. Run the command again and send its new list. From about 30 results on, delete the oldest files in `results`, because the page gets slow on a phone.

### 4. When something is wrong

The maintainer names the number, or presses "Something is wrong" and sends you `Something is wrong with number 12, "The lighthouse keeper" [keeper] in the results panel "Harbour mod, finished work" (panel 3f2a9c):` with their own words. Take the result out, repair it, have it reviewed again, and put it back under the same file name.

## Stop and error paths

- The command names faults: correct the result's file. Never edit the files in `out`.
- "The model did not load here" on the page: the pictures still show the unit. Check the GLB in a local browser.
- The `claude-artifacts` server is missing in your session: give the folder to the coordinator, who publishes it. Do not use a public place.

## Outputs and evidence

`results/`, `numbers.json`, `published.json` and `out/` in the project's folder, and the private link. After a change to the panel, run `scripts/py.sh scripts/test_results_panel.py` and `scripts/py.sh scripts/test_review_panel.py`, which share code, and look at the example at 1200 and 390 pixels, light and dark.

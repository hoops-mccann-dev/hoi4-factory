---
name: results-panel
description: "Use when a lane has finished visual work and reports it, such as 3D models, portraits, a small icon set, an interface window, event pictures, flags, maps or a website. Fill one file, run one command, and show one private page per finished batch with the reference beside the result, updated on the same link. For things to decide use review-panel."
---

# Results panel

## Trigger and inputs

Use this when a lane has finished visual work and reports it: 3D models, portraits, a small icon set, an interface window, event pictures, flags, maps or a website. One panel per finished batch, updated on the same link, never one per picture. It shows and asks nothing. When something has to be decided, use `review-panel` instead.

Only finished work goes in. It passed its fresh review and you looked at it yourself. Work with a known fault stays out until it is repaired. You write one file and run one command. Never write or change page code for a panel.

## Procedure

### 1. Write the results file

Save it as `.work/results-panels/<date>-<name>/results.json` in the main checkout. Picture paths are read from that folder. Files and panels are private and are never committed. A filled example with invented pictures is `scripts/results-panel/example/results.json`.

```json
{
  "title": "Finished 3D units",
  "items": [
    {"id": "guard", "kind": "model", "name": "Harbour guard", "text": "Foot soldier of the harbour towns.", "state": "passed",
     "reference": "guard-ref.png", "finished": "guard/finished.png", "map": "guard/map.png", "model": "guard/model.glb",
     "sheets": {"idle": "guard/idle.png", "move": "guard/walk.png", "attack": "guard/attack.png"}},
    {"id": "keeper", "kind": "portrait", "name": "Lighthouse keeper", "text": "Leader of the harbour town.", "state": "in the mod",
     "original": "keeper-1.png", "restored": "keeper-2.png", "final": "keeper-3.png"}
  ]
}
```

Every item needs `id`, `kind`, `name`, `text` (one plain line on what it is) and `state`.

| `kind` | Needed | Optional |
|---|---|---|
| `model` | `reference`, `finished` | `map` (at map size, drawn at twice that size), `model` (GLB), `sheets` (`idle`, `move`, `attack`, `defend`, `retreat`, `death`) |
| `portrait` | `original`, `restored`, `final` | |
| `icons` | `icons`: at most 24 files, each a text or `{"src", "name"}`. A small set, never a whole family | |
| `window` | `target`, `result` | `prototype`: a web address, or one HTML file that needs no other file |
| `picture` | `result` | `before` |

`state` is the truth on the day you show it: `passed` (not in the mod yet), `in the mod` (not seen in the game yet), `seen in the game`, and for work outside a game `finished` or `online`. The page writes the sentence. Never write `seen in the game` from a render or an offline check.

For a 3D unit, one command makes the model to turn, the large picture and the map-size picture from the unit's game files:

`scripts/py.sh scripts/results-panel/unit_model.py <folder with the .mesh and .anim files> <panel folder>/<id> --kit <the kit's .tools/3d_pipeline>`

It writes `model.glb`, `finished.png` and `map.png`. A picture that contains the figure on an even ground is cut to the figure on the page and stays whole in full screen.

### 2. Run the one command

`scripts/py.sh scripts/results_panel.py .work/results-panels/<date>-<name>/results.json`

If it names faults, correct the file and run it again. It writes `out` and prints the files to send.

### 3. Look, then show

1. Look at `out/index.html` through a local server at 390 and 1200 pixels. Compare each result with its reference.
2. Call `publish_files` of the `claude-artifacts` server with the printed title, icon and files. The page is private. Pictures of an unreleased mod go nowhere else.
3. Write the link and one plain line in the chat, or give both to the coordinator. Note the link beside the results file in `LINK.md`.

To add finished work later, add the item, run the command, and publish to the same link with its `slug` and `base_version`. File names stay the same, so send `index.html` and the files of new or changed items, and name the files of a removed item in `remove`.

### 4. When something is wrong

The maintainer can press "Something is wrong" and send you `Something is wrong with "Harbour guard" [guard] in the results panel "Finished 3D units" (panel 3f2a9c):` with their own words. Take the item out of the panel, repair it, have it reviewed again, and put it back on the same link.

## Stop and error paths

- The command names faults: correct the results file. Never edit the files in `out`.
- "The model did not load here" on the page: the pictures still show the unit. Check the GLB in a local browser.
- The `claude-artifacts` server is missing in your session: give the folder to the coordinator, who publishes it. Do not use a public place.

## Outputs and evidence

The results file, `out/` and `LINK.md` under `.work/results-panels/`, and the private link. After a change to the panel, run `scripts/py.sh scripts/test_results_panel.py` and `scripts/py.sh scripts/test_review_panel.py`, which share code, and look at the example at 1200 and 390 pixels, light and dark.

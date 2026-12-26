from kit import Drawing

LAYERS = [("game", "Base game", "the installed files", "game"), ("dlc", "DLC folders", "in the order of their ID", "game"),
          ("deps", "Dependencies", "mods your mod needs", "file"), ("mod", "Your mod", "loads last", "you")]

d = Drawing("overlay", 1000)
d.head(0, 0, "Load order")
for i, (k, t, b, c) in enumerate(LAYERS):
    d.box(k, 0, 40 + i * 104, 250, 76, t, b, c, 22, 17)
    if i:
        d.arrow(LAYERS[i - 1][0], k)
d.box("view", 330, 170, 250, 132, "One view", "what the game\nwould read", "tool", 24, 18)
for k, *_ in LAYERS:
    d.arrow(k, "view", sides=("right", "left"))
d.box("same", 690, 40, 310, 100, "Same path", "the later file wins,\nthe earlier one is shadowed", "plain", 21, 17)
d.box("replace", 690, 186, 310, 100, "replace_path", "a whole folder of the\nearlier layers is unloaded", "plain", 21, 17)
d.box("tools", 690, 332, 310, 100, "Lookup and renders", "answers name the layer\nand what is shadowed", "tool", 21, 17)
for k in ("same", "replace", "tools"):
    d.arrow("view", k, sides=("right", "left"))
d.save()

p = Drawing("overlay-phone", 370)
y = 0
for i, (k, t, b, c) in enumerate(LAYERS):
    p.box(k, 40, y, 290, 66, t, b, c, 20, 16)
    if i:
        p.arrow(LAYERS[i - 1][0], k)
    y += 92
p.box("view", 40, y, 290, 80, "One view", "what the game would read", "tool", 21, 16); p.arrow("mod", "view"); y += 104
p.head(40, y, "How it is put together", 18); y += 34
for k, t, b, c in [("same", "Same path", "the later file wins", "plain"), ("replace", "replace_path", "unloads a whole folder\nof the earlier layers", "plain"), ("tools", "Lookup and renders", "answers name the layer", "tool")]:
    p.box(k, 40, y, 290, 96, t, b, c, 20, 16); y += 110

p.save()

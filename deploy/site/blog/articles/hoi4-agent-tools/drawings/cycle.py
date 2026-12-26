from kit import Drawing

d = Drawing("cycle", 1000)
d.box("inspect", 0, 40, 210, 112, "Inspect", "what is there now,\nwith a hash of it", "tool", 23, 17)
d.box("plan", 260, 40, 210, 112, "Plan", "the agent says\nwhat changes", "agent", 23, 17)
d.box("write", 530, 40, 210, 112, "Write", "all files of the\nchange, or none", "tool", 23, 17)
d.box("check", 790, 40, 210, 112, "Check", "diagnostics and\na picture", "tool", 23, 17)
d.box("stale", 390, 230, 230, 90, "Refused", "the source changed\nsince the inspection", "bad", 21, 16)
d.box("game", 790, 230, 210, 90, "Game", "behaviour is\nproven only here", "game", 21, 16)
for a, b in (("inspect", "plan"), ("plan", "write"), ("write", "check")):
    d.arrow(a, b)
d.arrow("check", "game")
d.arrow([(610, 157), (540, 224)], kind="bad")
d.arrow([(385, 275), (105, 275), (105, 158)], label="inspect again", at=(180, 244))
d.save()

p = Drawing("cycle-phone", 370)
y = 0
for k, t, b, c in [("inspect", "Inspect", "what is there now, with a hash", "tool"), ("plan", "Plan", "the agent says what changes", "agent"), ("write", "Write", "all files of the change, or none", "tool"),
                   ("check", "Check", "diagnostics and a picture", "tool"), ("game", "Game", "behaviour is proven only here", "game")]:
    p.box(k, 40, y, 290, 72, t, b, c, 20, 16); y += 104
for a, b in (("inspect", "plan"), ("plan", "write"), ("write", "check"), ("check", "game")):
    p.arrow(a, b)
p.head(40, y, "If a file changed in between", 18)
p.box("stale", 40, y + 32, 290, 72, "Write refused", "stale hash, inspect again", "bad", 20, 16)
p.save()

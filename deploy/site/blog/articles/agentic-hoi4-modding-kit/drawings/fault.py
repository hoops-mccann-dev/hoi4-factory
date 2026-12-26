from kit import Drawing

d = Drawing("fault", 1000)
d.box("load", 0, 0, 300, 112, "A game load", "one benchmark mod,\n5 December", "game", 23, 18)
d.box("log", 350, 0, 300, 112, "error.log", "Unexpected token: id\ntwo commander roles refused", "bad", 23, 18)
d.box("cause", 700, 0, 300, 112, "The cause", "they copied id = -1 from\nthe country leader", "agent", 23, 18)
d.box("rule", 700, 190, 300, 112, "A rule and its test", "LOAD-LEADER-ID in\naudit_load_rules.py", "tool", 23, 18)
d.box("ship", 350, 190, 300, 112, "The next package", "the file travels with\nthe kit", "file", 23, 18)
d.box("all", 0, 190, 300, 112, "Every mod", "check.py stops the line\nbefore the game sees it", "game", 23, 18)
d.arrow("load", "log"); d.arrow("log", "cause"); d.arrow("cause", "rule"); d.arrow("rule", "ship"); d.arrow("ship", "all")
d.save()

p = Drawing("fault-phone", 370)
rows = [("load", "A game load", "one benchmark mod, 5 December", "game"), ("log", "error.log", "Unexpected token: id\ntwo commander roles refused", "bad"), ("cause", "The cause", "they copied id = -1 from\nthe country leader", "agent"),
        ("rule", "A rule and its test", "LOAD-LEADER-ID in\naudit_load_rules.py", "tool"), ("ship", "The next package", "the file travels with the kit", "file"), ("all", "Every mod", "check.py stops the line\nbefore the game sees it", "game")]
y = 0
for i, (k, t, b, c) in enumerate(rows):
    p.box(k, 25, y, 320, 92, t, b, c, 20, 16)
    if i:
        p.arrow(rows[i - 1][0], k)
    y += 122
p.save()

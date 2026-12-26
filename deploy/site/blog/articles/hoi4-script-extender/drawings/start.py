from kit import Drawing

d = Drawing("start", 1010)
d.box("load", 0, 0, 290, 104, "The game starts", "it loads winmm.dll\nfrom its own folder", "game", 22, 17)
d.box("hash", 360, 0, 290, 104, "Which build?", "SHA-256 of hoi4.exe", "tool", 22, 17)
d.box("off", 720, 0, 290, 104, "Unknown build", "no hook is placed,\nthe log says OFF", "bad", 22, 17)
d.box("core", 360, 182, 290, 104, "Check the places", "16 bytes at each address\nmust be the known ones", "tool", 22, 17)
d.box("mod", 360, 364, 290, 104, "Module by module", "all of its hooks,\nor none", "tool", 22, 17)
d.box("yes", 360, 546, 290, 104, "Answer the mods", "hse_feature_... = yes\nfor what works", "game", 22, 17)
d.box("plain", 720, 182, 290, 104, "The game runs", "as without the extender,\nmods read \"no\"", "game", 22, 17)
d.box("one", 720, 364, 290, 104, "One ability off", "its trigger says \"no\",\nthe others work", "bad", 22, 17)
d.arrow("load", "hash"); d.arrow("hash", "off", "other", "bad"); d.arrow("hash", "core"); d.arrow("core", "mod"); d.arrow("mod", "yes")
d.arrow("off", "plain"); d.arrow("mod", "one", "differs", "bad")
d.text(516, 134, "known", 17, "#5fd9a8")
d.save()

p = Drawing("start-phone", 370)
rows = [("load", "The game starts", "it loads winmm.dll", "game"), ("hash", "Which build?", "SHA-256 of hoi4.exe", "tool"),
        ("core", "Check the places", "known bytes at each address", "tool"), ("mod", "Module by module", "all of its hooks, or none", "tool"),
        ("yes", "Answer the mods", "\"yes\" for what works", "game")]
y = 0
for i, (k, t, b, c) in enumerate(rows):
    p.box(k, 0, y, 270, 80, t, b, c, 20, 16)
    if i:
        p.arrow(rows[i - 1][0], k)
    y += 118
p.box("off", 0, y + 6, 360, 96, "Unknown build or other bytes", "OFF, the game runs as usual,\nmods read \"no\"", "bad", 19, 16)
p.line([(276, 158), (300, 158)], "#ff8f8f")
p.arrow([(300, 158), (300, y + 2)], kind="bad")
p.text(308, 290, "other", 17, "#ff8f8f")
p.save()

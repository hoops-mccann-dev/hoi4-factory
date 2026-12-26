from kit import Drawing

d = Drawing("files", 1000)
d.box("one", 0, 0, 300, 92, "A chat today", "asks, decides, builds", "agent", 23, 18)
d.box("two", 700, 0, 300, 92, "A new chat tomorrow", "remembers nothing", "agent", 23, 18)
d.area(None, 0, 164, 1000, 172, "file", dash=True)
d.text(500, 178, "docs/mod/ in your mod", 19, "#aab4d8", "center", True)
for i, (k, t, b) in enumerate((("vision", "vision.md", "what the mod must\ndo, and must not"), ("ledger", "ledger.json", "features, checks,\nevidence, your words"), ("progress", "progress.md", "what was built,\nwhat comes next"), ("lessons", "lessons.md", "mistakes that must\nnot come back"))):
    d.box(k, 18 + i * 246, 212, 226, 106, t, b, "file", 22, 17)
d.arrow([(150, 98), (150, 158)], label="writes")
d.arrow([(850, 158), (850, 98)], label="reads first")
d.box("gate", 250, 408, 500, 92, "check.py gate", "may the work stop? it reads the ledger", "tool", 23, 18)
d.arrow([(377, 322), (377, 402)])
d.save()

p = Drawing("files-phone", 370)
p.box("one", 25, 0, 320, 76, "A chat today", "asks, decides, builds", "agent", 21, 16)
p.arrow([(185, 80), (185, 118)], label="writes")
p.text(185, 126, "docs/mod/ in your mod", 16, "#aab4d8", "center", True)
y = 156
for k, t, b in (("vision", "vision.md", "what the mod must do, and not"), ("ledger", "ledger.json", "features, checks, evidence"), ("progress", "progress.md", "what was built, what is next"), ("lessons", "lessons.md", "mistakes that must not return")):
    p.box(k, 25, y, 320, 76, t, b, "file", 20, 16)
    y += 88
p.box("two", 25, y + 40, 320, 76, "A new chat tomorrow", "reads these first", "agent", 21, 16)
p.arrow([(185, y - 6), (185, y + 36)])
p.box("gate", 25, y + 146, 320, 76, "check.py gate", "may the work stop?", "tool", 21, 16)
p.arrow([(358, 282), (366, 340), (366, y + 184), (350, y + 184)])
p.save()

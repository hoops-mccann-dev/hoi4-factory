from kit import Drawing

d = Drawing("test", 1000)
d.box("plan", 0, 0, 280, 108, "The order", "what changed, the claims,\na time budget", "agent", 23, 17)
d.box("val", 360, 0, 280, 108, "Validate", "every id against the files,\nbefore anything is typed", "tool", 23, 17)
d.box("files", 720, 0, 280, 108, "Files first", "missing text, sprites,\nunknown events", "tool", 23, 17)
d.box("mark", 720, 184, 280, 108, "Mark the log", "where error.log ends\nbefore the test", "file", 23, 17)
d.box("claim", 360, 184, 280, 108, "Run each claim", "setup, act, expect,\nrestore", "game", 23, 17)
d.box("around", 0, 184, 280, 108, "Look around", "neighbour events, every\noption, map modes", "game", 23, 17)
d.box("report", 0, 368, 280, 108, "The verdict", "PASS, FAIL, NOT_RUN,\nPENDING_LOOK ...", "tool", 23, 17)
d.box("fix", 360, 368, 280, 108, "Back to the kit", "the modding agent repairs.\nThe tester edits nothing", "agent", 23, 17)
d.arrow("plan", "val"); d.arrow("val", "files"); d.arrow("files", "mark"); d.arrow("mark", "claim"); d.arrow("claim", "around")
d.arrow("around", "report"); d.arrow("report", "fix")
d.save()

p = Drawing("test-phone", 370)
y = 0
for i, (k, t, b, c) in enumerate([("plan", "The order", "what changed, claims, budget", "agent"), ("val", "Validate", "every id, before typing", "tool"),
                                  ("files", "Files first", "missing text, sprites, events", "tool"), ("mark", "Mark the log", "where error.log ends now", "file"),
                                  ("claim", "Run each claim", "setup, act, expect, restore", "game"), ("around", "Look around", "neighbours, options, map modes", "game"),
                                  ("report", "The verdict", "PASS, FAIL, PENDING_LOOK ...", "tool"), ("fix", "Back to the kit", "the modding agent repairs", "agent")]):
    p.box(k, 20, y, 330, 76, t, b, c, 21, 17)
    if i:
        p.arrow([(185, y - 30), (185, y - 4)])
    y += 108
p.save()

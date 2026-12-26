from kit import Drawing, SOFT

d = Drawing("write", 1000)
d.box("fetch", 0, 20, 270, 100, "Fetch the kit", "one commit, only your parts,\nevery file hashed", "tool", 21, 17)
d.box("review", 365, 20, 270, 100, "You read the list", "create, update, skip,\nconflicts", "you", 21, 17)
d.box("backup", 730, 20, 270, 100, "Back up", "every file that\ncould change", "file", 21, 17)
d.box("stage", 730, 200, 270, 100, "Stage and validate", "built outside the mod,\nparsed there", "tool", 21, 17)
d.box("apply", 365, 200, 270, 100, "Write", "file by file,\nnoted in a journal", "tool", 21, 17)
d.box("check", 0, 200, 270, 100, "Check", "hashes, config,\ntool server answers", "tool", 21, 17)
d.box("lock", 0, 390, 270, 90, "Lock file", "written last", "file", 21, 17)
d.box("undo", 365, 390, 270, 90, "Undo changes", "old bytes come back", "bad", 21, 17)
d.arrow("fetch", "review"); d.arrow("review", "backup", "yes"); d.arrow("backup", "stage"); d.arrow("stage", "apply"); d.arrow("apply", "check"); d.arrow("check", "lock", "passed", "game")
d.arrow("apply", "undo", "it stops", "bad")
d.save()

p = Drawing("write-phone", 370)
rows = [("fetch", "Fetch the kit", "one commit, every file hashed", "tool"), ("review", "You read the list", "create, update, skip, conflicts", "you"), ("backup", "Back up", "every file that could change", "file"),
        ("stage", "Stage and validate", "outside the mod first", "tool"), ("apply", "Write", "file by file, noted in a journal", "tool"), ("check", "Check", "hashes, config, tool server", "tool"), ("lock", "Lock file", "written last", "file")]
y = 0
for i, (k, t, b, c) in enumerate(rows):
    p.box(k, 0, y, 300, 76, t, b, c, 19, 15)
    if i:
        p.arrow(rows[i-1][0], k)
    y += 104
p.box("undo", 0, y + 10, 300, 76, "Undo changes", "old bytes come back", "bad", 19, 15)
p.arrow([(306, 454), (344, 470), (344, y + 46), (306, y + 48)], kind="bad")
p.text(332, y - 24, "it stops", 15, "#ff8f8f", "right")
p.save()

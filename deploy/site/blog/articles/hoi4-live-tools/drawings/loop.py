from kit import Drawing

d = Drawing("loop", 1000)
d.legend(0, 0, {"agent": "the agent", "tool": "Live Tools", "game": "the game", "bad": "it did not take"}, 17)
d.box("read", 0, 52, 280, 108, "Read", "date, pause, speed,\nfrom the game", "tool", 23, 17)
d.box("decide", 360, 52, 280, 108, "Decide", "the agent picks\none action", "agent", 23, 17)
d.box("note", 720, 52, 280, 108, "Write it down", "a journal line on disk\nbefore any key goes out", "tool", 23, 17)
d.box("act", 720, 250, 280, 108, "Act", "a normal key press into\nthe front window", "game", 23, 17)
d.box("again", 360, 250, 280, 108, "Read again", "every 20 ms, until the\ntarget shows or time is up", "tool", 23, 17)
d.box("yes", 0, 204, 280, 88, "Verified", "the state shows it", "tool", 23, 17)
d.box("no", 0, 320, 280, 88, "NotApplied", "read, and it is not there", "bad", 23, 17)
d.arrow("read", "decide"); d.arrow("decide", "note"); d.arrow("note", "act"); d.arrow("act", "again")
d.arrow([(354, 280), (286, 248)]); d.arrow([(354, 328), (286, 364)], kind="bad")
d.save()

p = Drawing("loop-phone", 370)
p.legend(0, 0, {"agent": "agent", "tool": "Live Tools", "game": "game"}, 16)
y = 36
for i, (k, t, b, c) in enumerate([("read", "Read", "date, pause, speed", "tool"), ("decide", "Decide", "the agent picks one action", "agent"),
                                  ("note", "Write it down", "journal line on disk first", "tool"), ("act", "Act", "a key press into the game", "game"),
                                  ("again", "Read again", "every 20 ms until time is up", "tool")]):
    p.box(k, 20, y, 330, 76, t, b, c, 21, 17)
    if i:
        p.arrow([(185, y - 30), (185, y - 4)])
    y += 108
p.box("yes", 0, y + 14, 178, 100, "Verified", "the state\nshows it", "tool", 21, 16)
p.box("no", 192, y + 14, 178, 100, "NotApplied", "it is not\nthere", "bad", 21, 16)
p.arrow([(140, y - 28), (90, y + 10)]); p.arrow([(230, y - 28), (280, y + 10)], kind="bad")
p.save()

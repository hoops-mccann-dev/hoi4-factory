from kit import Drawing

d = Drawing("battle", 1010)
d.legend(0, 0, {"game": "the game", "tool": "the extender", "you": "your mod"}, 17)
d.box("fight", 0, 50, 290, 112, "A battle starts", "Italian divisions attack\nin Tigray", "game", 22, 17)
d.box("note", 360, 50, 290, 112, "Write it down", "two countries, one state.\nNo script runs yet", "tool", 22, 17)
d.box("hour", 720, 50, 290, 112, "The hour ends", "the game's own loops\nare finished", "game", 22, 17)
d.box("find", 720, 252, 290, 112, "Who listens?", "look up\nhse_on_battle_started", "tool", 22, 17)
d.box("scope", 360, 252, 290, 112, "Build the scopes", "ROOT, FROM, FROM.FROM\nwith the game's functions", "tool", 22, 17)
d.box("block", 0, 252, 290, 112, "Your block runs", "once for Italy,\nonce for Ethiopia", "you", 22, 17)
d.arrow("fight", "note"); d.arrow("note", "hour"); d.arrow("hour", "find"); d.arrow("find", "scope"); d.arrow("scope", "block")
d.save()

p = Drawing("battle-phone", 370)
p.legend(0, 0, {"game": "game", "tool": "extender", "you": "your mod"}, 16)
rows = [("fight", "A battle starts", "Italian divisions attack in Tigray", "game"), ("note", "Write it down", "two countries, one state", "tool"),
        ("hour", "The hour ends", "the game's loops are finished", "game"), ("find", "Who listens?", "hse_on_battle_started", "tool"),
        ("scope", "Build the scopes", "ROOT, FROM, FROM.FROM", "tool"), ("block", "Your block runs", "for Italy, then for Ethiopia", "you")]
y = 40
for i, (k, t, b, c) in enumerate(rows):
    p.box(k, 10, y, 350, 82, t, b, c, 21, 17)
    if i:
        p.arrow(rows[i - 1][0], k)
    y += 118
p.save()

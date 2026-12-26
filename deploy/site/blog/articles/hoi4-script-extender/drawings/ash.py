from kit import Drawing

d = Drawing("ash", 1010)
d.legend(0, 0, {"you": "your mod", "tool": "the extender", "game": "the game"}, 17)
d.box("flag", 0, 50, 290, 124, "A state flag", "hse_ground_burned\nvalue = 60", "you", 22, 18, True)
d.box("read", 360, 50, 290, 124, "Read every hour", "which states carry\nan hse_ flag", "tool", 22, 17)
d.box("list", 720, 50, 290, 124, "One entry per province", "a colour and a strength.\n60 percent becomes 250", "tool", 22, 17)
d.box("paint", 720, 264, 290, 124, "The stripe list", "the game draws occupation\nstripes from it", "game", 22, 17)
d.box("shader", 360, 264, 290, 124, "The ground shader", "added lines read 238 to 253\nas a new ground", "tool", 22, 17)
d.box("map", 0, 264, 290, 124, "Ash on the map", "brown and black spots,\nsoft edge at the border", "game", 22, 17)
d.arrow("flag", "read"); d.arrow("read", "list"); d.arrow("list", "paint"); d.arrow("paint", "shader"); d.arrow("shader", "map")
d.save()

p = Drawing("ash-phone", 370)
p.legend(0, 0, {"you": "your mod", "tool": "extender", "game": "game"}, 16)
rows = [("flag", "A state flag", "hse_ground_burned, value = 60", "you"), ("read", "Read every hour", "which states carry a flag", "tool"),
        ("list", "One entry per province", "colour and strength (250)", "tool"), ("paint", "The stripe list", "made for occupation stripes", "game"),
        ("shader", "The ground shader", "250 means new ground", "tool"), ("map", "Ash on the map", "with a soft edge", "game")]
y = 40
for i, (k, t, b, c) in enumerate(rows):
    p.box(k, 10, y, 350, 82, t, b, c, 21, 17)
    if i:
        p.arrow(rows[i - 1][0], k)
    y += 118
p.save()

from kit import Drawing, SOFT

COLS = [("val", "1. The file", ["size of all three files", "no see-through pixels", "style of the reference art", "TGA layout"], "tool"),
        ("van", "2. Next to the game", ["subject size and place", "width to height", "how much it fills", "left-right symmetry", "saturation"], "game"),
        ("rub", "3. The questions", ["is this the brief?", "same style as vanilla?", "clear at 82 x 52?", "still there at 10 x 7?", "unlike other flags?", "no text in it?"], "agent")]

d = Drawing("check", 1000)
for i, (k, t, l, c) in enumerate(COLS):
    d.panel(k, i * 345, 40, 310, 226, t, l, c, 22, 18, 1.5)
d.head(0, 0, "What has to be true before a flag is installed", 22)
d.text(0, 286, "measured by code", 18, SOFT); d.text(345, 286, "measured against vanilla files", 18, SOFT); d.text(690, 286, "answered by a reviewer", 18, SOFT)
d.save()

p = Drawing("check-phone", 370)
for i, (k, t, l, c) in enumerate(COLS):
    p.panel(k, 10, i * 244, 340, 216, t, l, c, 21, 17, 1.5)
p.save()

from kit import Drawing, SOFT

OUT = [("big", "82 x 52", "gfx/flags/HYB.tga"), ("mid", "41 x 26", "gfx/flags/medium/HYB.tga"), ("low", "10 x 7", "gfx/flags/small/HYB.tga")]

d = Drawing("ladder", 1000)
d.box("src", 0, 100, 250, 120, "One picture", "1575 x 999 PNG\nfrom the model", "file", 24, 19)
d.box("flat", 310, 100, 210, 120, "Flatten", "no see-through\npixels left", "tool", 24, 19)
d.arrow("src", "flat")
for i, (k, s, f) in enumerate(OUT):
    d.box(k, 640, i * 120, 360, 90, s, f, "game", 24, 17, mono=True)
    d.arrow("flat", k, sides=("right", "left"))
d.text(0, 350, "All three: 32-bit TGA, first row at the bottom. No .gfx entry, the game finds them by name.", 18, SOFT)
d.save()

p = Drawing("ladder-phone", 370)
p.box("src", 40, 0, 290, 96, "One picture", "1575 x 999 PNG", "file", 21, 17)
p.box("flat", 40, 130, 290, 96, "Flatten", "no see-through pixels", "tool", 21, 17)
p.arrow("src", "flat")
for i, (k, s, f) in enumerate(OUT):
    p.box(k, 40, 274 + i * 100, 320, 80, s, f, "game", 21, 16, mono=True)
p.line([(36, 178), (14, 200), (14, 514)])
for y in (314, 414, 514):
    p.arrow([(14, y), (36, y)])
p.text(40, 576, "32-bit TGA, found by file name", 16, SOFT)
p.save()

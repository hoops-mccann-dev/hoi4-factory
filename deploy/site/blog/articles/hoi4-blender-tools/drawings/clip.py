from kit import Drawing, SOFT, INK, KINDS

d = Drawing("clip", 1000)
d.head(0, 0, "GER_infantry_moving_rifle.anim")
d.panel("info", 0, 46, 250, 160, "info", ["fps: 30.75", "samples: 41", "bones: 33"], "file", 22, 19)
d.panel("bones", 290, 46, 300, 160, "one block per bone", ["start position, turn, size", "which of the three move", "22 move, 22 turn, 30 scale"], "file", 21, 17)
d.area("samples", 630, 46, 370, 160, "file")
d.text(648, 60, "samples", 22)
d.text(648, 98, "frame after frame", 17, SOFT)
for i in range(7):
    x = 648 + i * 48
    d.line([(x, 130), (x + 38, 130), (x + 38, 182), (x, 182), (x, 130)], KINDS["tool"][0], 2, KINDS["tool"][1])
    d.text(x + 19, 146, "41" if i == 6 else "..." if i == 5 else str(i + 1), 17, align="center")
d.head(0, 248, "The same 31 poses, a different number in fps")
for y, label, width, kind, note in ((300, "fps = 30", 480, "game", "1.00 s"), (368, "fps = 24", 600, "bad", "1.25 s, too slow")):
    d.text(0, y + 8, label, 20, KINDS[kind][0], mono=True)
    c, f = KINDS[kind]
    d.line([(150, y), (150 + width, y), (150 + width, y + 42), (150, y + 42), (150, y)], c, 2, f)
    for i in range(1, 31):
        x = 150 + width * i / 31
        d.line([(x, y + 8), (x, y + 34)], c, 1)
    d.text(150 + width + 20, y + 8, note, 20, c)
d.save()

p = Drawing("clip-phone", 370)
p.head(8, 0, "What one clip holds", 20)
p.panel("info", 8, 38, 354, 140, "info", ["fps: 30.75", "samples: 41", "bones: 33"], "file", 21, 17)
p.panel("bones", 8, 194, 354, 140, "one block per bone", ["start position, turn, size", "which of the three move", "22 move, 22 turn, 30 scale"], "file", 20, 16)
p.panel("samples", 8, 350, 354, 112, "samples", ["all moving values of frame 1,", "then frame 2, up to frame 41"], "tool", 21, 16)
p.head(8, 492, "The same 31 poses", 20)
for y, label, width, kind, note in ((534, "fps = 30", 280, "game", "1.00 s"), (624, "fps = 24", 350, "bad", "1.25 s, too slow")):
    c, f = KINDS[kind]
    p.text(8, y, label + "   " + note, 17, c)
    p.line([(8, y + 28), (8 + width, y + 28), (8 + width, y + 62), (8, y + 62), (8, y + 28)], c, 2, f)
    for i in range(1, 31):
        x = 8 + width * i / 31
        p.line([(x, y + 35), (x, y + 55)], c, 1)
p.save()

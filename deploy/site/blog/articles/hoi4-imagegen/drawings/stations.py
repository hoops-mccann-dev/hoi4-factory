from kit import Drawing

ROWS = [("brief", "Brief", "what the picture\nshould show", "you"), ("plan", "Plan", "family, prompt,\nreferences, cost", "tool"), ("gen", "Generate", "one provider call,\na large PNG", "tool"),
        ("proc", "Process", "the family's own\nsteps, in order", "tool"), ("val", "Validate", "size, alpha, margins,\nfile layout", "tool"), ("prev", "Preview", "game size, enlarged,\nbeside the game's art", "file"),
        ("rev", "Review", "another agent or you,\nquestion by question", "agent"), ("inst", "Install", "DDS or TGA,\nonly with approval", "tool"), ("gfx", "Register", "a sprite in .gfx,\nor a note to wire it", "game")]

d = Drawing("stations", 1000)
d.legend(0, 0, {"you": "you", "tool": "HOI4 Imagegen", "agent": "a reviewer", "file": "files", "game": "the game"}, 17)
spot = [(0, 48), (355, 48), (710, 48), (710, 212), (355, 212), (0, 212), (0, 376), (355, 376), (710, 376)]
for (k, t, b, c), (x, y) in zip(ROWS, spot):
    d.box(k, x, y, 280, 110, t, b, c, 23, 18)
for a, b in zip(ROWS, ROWS[1:]):
    d.arrow(a[0], b[0])
d.save()

p = Drawing("stations-phone", 370)
p.legend(0, 0, {"you": "you", "tool": "tool", "agent": "reviewer", "game": "game"}, 16)
for i, (k, t, b, c) in enumerate(ROWS):
    p.box(k, 20, 36 + i * 128, 330, 96, t, b, c, 21, 17)
    if i:
        p.arrow(ROWS[i - 1][0], k)
p.save()

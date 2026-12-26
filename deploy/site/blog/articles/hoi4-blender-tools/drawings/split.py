from kit import Drawing, SOFT, INK, KINDS


def square(d, x, y, s, split):
    """Two triangles of a square, joined along the diagonal or pulled apart."""
    gap = s * .26 if split else 0
    a = [(x, y), (x, y + s), (x + s, y + s)]
    b = [(x + gap, y), (x + s + gap, y), (x + s + gap, y + s)]
    for tri, kind in ((a, "tool"), (b, "bad" if split else "tool")):
        c, f = KINDS[kind]
        d.line(tri + [tri[0]], c, 2, f)
    pts = a + b if split else a + [b[1]]
    for px, py in pts:
        d.oval(px - 9, py - 9, 18, 18, INK, KINDS["you"][0])


d = Drawing("split", 1000)
d.head(40, 0, "Smooth corners are shared")
d.head(590, 0, "Flat faces split them")
square(d, 110, 62, 170, False)
square(d, 640, 62, 170, True)
d.arrow([(380, 150), (540, 150)], label="export", at=(428, 118))
d.text(195, 256, "2 triangles, 4 vertices", 22, align="center")
d.text(747, 256, "2 triangles, 6 vertices", 22, KINDS["bad"][0], "center")
d.box("limit", 40, 312, 920, 92, "One material holds at most 65,535 vertices",
      "A sharp box already needs 24 vertices where 8 corners would do", "file", 23, 18)
d.save()

p = Drawing("split-phone", 370)
p.head(20, 0, "Smooth corners are shared", 20)
square(p, 100, 48, 130, False)
p.text(185, 196, "2 triangles, 4 vertices", 19, align="center")
p.head(20, 252, "Flat faces split them", 20)
square(p, 100, 300, 130, True)
p.text(185, 448, "2 triangles, 6 vertices", 19, KINDS["bad"][0], "center")
p.box("limit", 8, 500, 354, 104, "65,535 vertices", "is the most one material\nholds", "file", 22, 17)
p.save()

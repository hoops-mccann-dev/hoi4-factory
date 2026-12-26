from kit import Drawing

STEPS = [("script", "Script", "x, y, prerequisite,\nicon name", "file"), ("grid", "Positions", "grid cells, 96 by 130\npixels in the base game", "tool"),
         ("art", "Art", "icon name to texture,\nkey to title, font", "game"), ("lines", "Connectors", "from prerequisite and\nexclusive links", "tool"),
         ("png", "Picture", "the focus screen,\nas a PNG", "you"), ("report", "Report", "what it could not\ndraw, by focus", "bad")]

d = Drawing("picture", 1000)
for i, (k, t, b, c) in enumerate(STEPS):
    col, row = (i, 0) if i < 3 else (5 - i, 1)
    d.box(k, col * 362, row * 174, 276, 108, t, b, c, 23, 17)
for a, b in (("script", "grid"), ("grid", "art"), ("art", "lines"), ("lines", "png"), ("png", "report")):
    d.arrow(a, b)
d.save()

p = Drawing("picture-phone", 370)
for i, (k, t, b, c) in enumerate(STEPS):
    p.box(k, 40, i * 124, 290, 92, t, b, c, 21, 16)
    if i:
        p.arrow(STEPS[i - 1][0], k)
p.save()

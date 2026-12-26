from kit import Drawing, KINDS, SOFT

data = [("first", "Load 1", "minute 77", 20, "oob in an if,\nname lists"), ("second", "Load 2", "minute 97", 0, "both repaired,\nwindow opens"), ("third", "Load 3", "minute 104", 0, "nothing new\nbroke"), ("fourth", "Load 4", "minute 123", 37, "nine constants\nas weights"), ("fifth", "Load 5", "the next day", 0, "weights are\nnumbers now")]

def chart(d, x0, w, gap, top, k, z):
    base = top + 37 * k
    for i, (key, t, m, n, why) in enumerate(data):
        x = x0 + i * (w + gap); line, fill = KINDS["bad" if n else "game"]; h = max(n * k, 5)
        d.add(type="rectangle", x=x, y=base - h, width=w, height=h, strokeColor=line, backgroundColor=fill, fillStyle="hachure" if n else "solid")
        d.spots[key] = (x - 8, top - 44, w + 16, 37 * k + 190)
        d.text(x + w / 2, base - h - 36, str(n), 26, line, "center"); d.text(x + w / 2, base + 12, t, z + 3, None, "center"); d.text(x + w / 2, base + 38, m, z, SOFT, "center"); d.text(x + w / 2, base + 70, why, z, "#d5dcf5", "center")

d = Drawing("loads", 1010)
d.head(0, 0, "Lines in error.log that name the mod")
chart(d, 20, 150, 50, 84, 5.4, 17)
d.save()

p = Drawing("loads-phone", 370)
p.text(0, 0, "Lines in error.log that name the mod", 18, SOFT)
y = 40
for key, t, m, n, why in data:
    line, fill = KINDS["bad" if n else "game"]
    p.text(0, y, t, 19); p.text(0, y + 25, m, 16, SOFT); w = max(n * 4.6, 5)
    p.add(type="rectangle", x=112, y=y + 4, width=w, height=36, strokeColor=line, backgroundColor=fill, fillStyle="hachure" if n else "solid")
    p.text(112 + w + 12, y + 6, str(n), 24, line); p.text(112, y + 48, why.replace("\n", " "), 16, "#d5dcf5"); p.spots[key] = (0, y, 362, 70); y += 92
p.save()

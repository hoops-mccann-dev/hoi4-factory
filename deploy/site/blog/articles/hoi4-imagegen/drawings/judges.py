from kit import Drawing, SOFT

ROWS = [("code", "The checks", "code, every file", "file right: yes", "tool"),
        ("rev", "The reviewer", "the same helper under\nanother name, six questions", "fits the brief: yes", "agent"),
        ("new", "A stranger", "knows the country\nonly as X", "closest to Bangladesh", "bad"),
        ("you", "You", "look at it in the game", "keep it or ask again", "you")]

d = Drawing("judges", 1000)
d.head(0, 0, "Who judged the first Hy-Brasil flag", 22)
d.head(720, 0, "what each one said", 18)
for i, (k, t, b, say, c) in enumerate(ROWS):
    x = i * 0
    y = 44 + i * 122
    d.box(k, 0, y, 270, 92, t, "", "agent" if c == "bad" else c, 23)
    d.text(300, y + 22, b, 19, "#d5dcf5")
    d.box(k + "say", 680, y, 320, 92, say, "", c, 21)
    d.arrow([(590, y + 46), (672, y + 46)])
    if i:
        d.arrow(ROWS[i - 1][0], k)
d.save()

p = Drawing("judges-phone", 370)
p.head(0, 0, "Who judged the first flag", 20)
for i, (k, t, b, say, c) in enumerate(ROWS):
    y = 40 + i * 196
    p.box(k, 10, y, 340, 104, t, b, "agent" if c == "bad" else c, 21, 16)
    p.box(k + "say", 40, y + 112, 310, 56, say, "", c, 19)
    if i:
        p.arrow([(24, y - 26), (24, y - 4)])
p.save()

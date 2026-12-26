from kit import Drawing

rows = [("guard", "Is every command real?", "a few seconds", "invented effects and triggers,\narguments an effect does not take", "tool"),
        ("render", "Does it look right?", "seconds to a minute", "crossed lines, missing icons,\ntext outside its window", "tool"),
        ("load", "Does the game accept it?", "4 to 8 minutes here", "oob inside an if, name lists,\nconstants used as weights", "game"),
        ("play", "Does it work in play?", "minutes to hours", "a bar nobody understands, a dull\nchoice, a country too strong", "you")]
d = Drawing("sieves", 1010)
d.head(0, 0, "asks"); d.head(480, 0, "finds, for example"); d.head(836, 0, "takes")
y = 42
for i, (k, t, w, f, c) in enumerate(rows):
    d.box(k, i * 26, y, 380, 84, t, "", c, 23)
    d.text(480, y + 18, f, 18); d.text(836, y + 28, w, 18, "#aab4d8")
    if i < 3: d.arrow([(190 + i * 26, y + 90), (200 + i * 26, y + 124)])
    y += 130
d.text(0, y - 16, "Cheap checks come first, so that a slow one is not spent on a typing mistake.", 19, "#aab4d8")
d.save()
p = Drawing("sieves-phone", 370)
y = 0
for i, (k, t, w, f, c) in enumerate(rows):
    p.area(k, 0, y, 362, 132, c); p.text(16, y + 12, t, 21); p.text(16, y + 44, w, 16, "#aab4d8"); p.text(16, y + 74, f, 17)
    if i < 3: p.arrow([(181, y + 137), (181, y + 164)])
    y += 170
p.save()

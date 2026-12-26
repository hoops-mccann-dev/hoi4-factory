from kit import Drawing, SOFT

d = Drawing("reads", 1000)
d.head(0, 0, "macOS, native runtime")
d.panel("mem", 0, 44, 480, 196, "From the game's memory", ["clock, economy, research, focus", "armies, fronts, fleets, air wings", "every open window and its widgets", "whether an action took effect"], "tool", 22, 18)
d.panel("mscr", 520, 44, 480, 196, "From the screen and the logs", ["screenshots, on request", "the console's reply, as a picture", "new lines in error.log and game.log", "is the console open"], "file", 22, 18)
d.head(0, 272, "Windows, Python server")
d.panel("ocr", 0, 316, 480, 164, "From the screen (OCR)", ["date, pop-ups, the top bar", "tooltips, open panels, console", "what changed after a click"], "game", 22, 18)
d.panel("file", 520, 316, 480, 164, "From files", ["error.log since a mark", "plain-text saves", "the mod's and the game's script"], "file", 22, 18)
d.save()

p = Drawing("reads-phone", 370)
y = 0
for k, head, t, lines, c in [("mem", "macOS", "Game memory", ["clock, economy, focus", "armies, fleets, air wings", "open windows, widgets", "did the action take effect"], "tool"),
                             ("mscr", None, "Screen and logs", ["screenshots", "console reply as picture", "error.log, game.log"], "file"),
                             ("ocr", "Windows", "Screen (OCR)", ["date, pop-ups, top bar", "tooltips, panels, console", "what changed on a click"], "game"),
                             ("file", None, "Files", ["error.log since a mark", "plain-text saves", "mod and game script"], "file")]:
    if head:
        p.head(0, y, head, 21); y += 36
    h = 58 + len(lines) * 26
    p.panel(k, 0, y, 370, h, t, lines, c, 20, 17)
    y += h + 14
p.save()

from kit import Drawing, SOFT

rows = [("build", "A game build it has no table for", "refuses to attach"), ("front", "Another window is in front", "no input is sent"),
        ("cost", "A click that cannot be undone", "needs an explicit confirm"), ("camp", "A test tool during a campaign", "refused"),
        ("quiet", "No call from the agent, 15 min", "game paused, 45 min ends it"), ("dialog", "A macOS prompt stays 5 min", "the run ends")]
d = Drawing("stops", 1000)
for i, (k, a, b) in enumerate(rows):
    y = i * 80
    d.box(k, 0, y, 460, 60, a, "", "plain", 21)
    d.box(k + "2", 560, y, 440, 60, b, "", "bad", 21)
    d.arrow(k, k + "2")
d.save()

p = Drawing("stops-phone", 370)
for i, (k, a, b) in enumerate(rows):
    p.box(k, 0, i * 98, 370, 80, a, b, "bad", 18, 17)
p.save()

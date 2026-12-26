from kit import Drawing, SOFT

d = Drawing("loop", 1010)
d.legend(0, 0, {"you": "you", "agent": "the agent", "tool": "a tool", "file": "files", "game": "the game"}, 17)
d.person(10, 92, 64)
d.box("ask", 92, 70, 236, 104, "One sentence", "\"Make me a\nHy-Brasil mod.\"", "you", 23, 17)
d.box("plan", 402, 70, 236, 104, "Plan", "research, three directions,\nyou pick one", "agent", 23, 17)
d.box("draft", 712, 70, 280, 104, "Pictures of the plan", "the island and the focus\ntree, before any of it exists", "tool", 23, 17)
d.box("write", 712, 262, 280, 112, "Write", "map, focuses, events,\nwindows, flags, portraits", "agent", 23, 17)
d.box("check", 402, 262, 236, 112, "Check", "seconds, without\nthe game", "tool", 23, 17)
d.box("run", 92, 262, 236, 112, "Load it", "start as the new country,\nread the error log", "game", 23, 17)
d.box("repair", 92, 466, 236, 104, "Repair", "one message, one cause,\nevery place that has it", "agent", 23, 17)
d.box("next", 402, 466, 236, 104, "Your word", "\"fine\" or \"the bar\ndoes not move\"", "you", 23, 17)
d.box("mod", 712, 466, 280, 104, "The mod folder", "plan, script, art, a list of\nwhat is done and what is not", "file", 23, 17)
d.arrow("ask", "plan"); d.arrow("plan", "draft"); d.arrow("draft", "write", "you say yes", "you", (868, 204)); d.arrow("write", "check"); d.arrow("check", "run")
d.arrow("run", "repair", "a fault", "bad", (226, 408)); d.arrow([(340, 372), (420, 460)], label="it runs", kind="game", at=(394, 398)); d.arrow("next", "mod"); d.arrow("mod", "write", sides=("top", "bottom"))
d.arrow([(86, 518), (28, 450), (28, 380), (86, 322)], label="again", at=(44, 420))
d.save()

p = Drawing("loop-phone", 370)
p.legend(0, 0, {"you": "you", "agent": "agent", "tool": "tool", "game": "game"}, 16)
y = 36
rows = [("ask", "One sentence", "\"Make me a Hy-Brasil mod.\"", "you", 76), ("plan", "Plan", "research, three directions,\nyou pick one", "agent", 96), ("draft", "Pictures of the plan", "island and focus tree,\nbefore any of it exists", "tool", 96),
        ("write", "Write", "map, focuses, events,\nwindows, flags, portraits", "agent", 96), ("check", "Check", "seconds, without the game", "tool", 76), ("run", "Load it", "start as the new country,\nread the error log", "game", 96)]
for i, (k, t, b, c, h) in enumerate(rows):
    p.box(k, 46, y, 316, h, t, b, c, 21, 17)
    if i:
        p.arrow(rows[i - 1][0], k)
    y += h + 34
p.box("repair", 46, y + 24, 150, 104, "Repair", "one message,\none cause", "agent", 21, 16)
p.box("next", 212, y + 24, 150, 104, "Your word", "\"fine\", or\nwhat is wrong", "you", 21, 16)
p.arrow([(130, y - 28), (120, y + 20)], label="a fault", kind="bad", at=(46, y - 14)); p.arrow([(278, y - 28), (288, y + 20)], label="it runs", kind="game", at=(298, y - 14))
p.arrow([(40, y + 76), (6, y + 10), (6, y - 60), (40, y - 80)])
p.box("mod", 46, y + 166, 316, 76, "The mod folder", "what is done, what is not", "file", 21, 17)
p.arrow([(288, y + 132), (288, y + 162)])
p.save()

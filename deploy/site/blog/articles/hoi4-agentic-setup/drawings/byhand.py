from kit import Drawing, SOFT

hand = [("A Git repository with descriptor.mod", "and a .mod file for the launcher"),
        ("CLAUDE.md from the template", "replace four placeholders"),
        ("Copy the kit into the mod", "skills, agents, tools, wiki, .mcp.json"),
        ("Install Git, Python, Node.js", "in versions the tools accept"),
        ("Run the Agent Tools bootstrap", "approve the server in your client"),
        ("Run check.py setup", "read the report, commit")]
app = [("Name the mod", "or pick the folder you have"),
       ("Tick your client", "and the parts you want"),
       ("Read the list of changes", "nothing is written yet"),
       ("Start installation", "approve the server in your client")]

d = Drawing("byhand", 1000)
d.head(0, 0, "By hand, for Claude Code")
d.head(560, 0, "With Setup")
for i, (t, b) in enumerate(hand):
    d.box(f"h{i}", 0, 44 + i * 92, 440, 74, t, b, "file", 20, 17)
for i, (t, b) in enumerate(app):
    d.box(f"a{i}", 560, 44 + i * 138, 440, 92, t, b, "you" if i < 3 else "tool", 21, 17)
    if i:
        d.arrow(f"a{i-1}", f"a{i}")
d.arrow([(448, 318), (550, 318)], label="one app", at=(462, 290))
d.save()

p = Drawing("byhand-phone", 370)
p.head(0, 0, "By hand, for Claude Code", 21)
y = 38
for i, (t, b) in enumerate(hand):
    p.box(f"h{i}", 0, y, 370, 70, t, b, "file", 18, 15)
    y += 80
p.head(0, y + 20, "With Setup", 21)
y += 58
for i, (t, b) in enumerate(app):
    p.box(f"a{i}", 0, y, 370, 70, t, b, "you" if i < 3 else "tool", 19, 15)
    if i:
        p.arrow(f"a{i-1}", f"a{i}")
    y += 96
p.save()

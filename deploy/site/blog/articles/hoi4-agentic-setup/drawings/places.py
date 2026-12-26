from kit import Drawing, SOFT

d = Drawing("places", 1000)
d.head(0, 0, "In the mod folder")
d.panel("mod", 0, 40, 540, 250, "Inside your mod", ["CLAUDE.md, AGENTS.md: instructions", ".claude/, .agents/: skills and agents", "hoi4_wiki/: the offline wiki", ".tools/: checks, hoi4-imagegen",
        ".mcp.json and friends: the tool entries", ".hoi4-mod-setup/: the lock file"], "file", 22, 18)
d.head(600, 0, "Outside it")
d.box("launch", 600, 40, 400, 76, "my_mod.mod", "in the game's mod folder, so the launcher sees it", "game", 20, 15)
d.box("prog", 600, 126, 400, 76, "Programs for your user", "Agent Tools, and Git, Python, Node.js if missing", "tool", 20, 15)
d.box("back", 600, 212, 400, 76, "App data", "downloads, backups, journal", "file", 20, 15)
d.box("keys", 600, 298, 400, 76, "Credential store of your system", "API keys, never inside the mod", "you", 20, 15)
d.save()

p = Drawing("places-phone", 370)
p.head(0, 0, "In the mod folder", 21)
p.panel("mod", 0, 36, 370, 224, "Inside your mod", ["CLAUDE.md, AGENTS.md", ".claude/, .agents/: skills", "hoi4_wiki/: offline wiki", ".tools/: checks, imagegen", ".mcp.json: tool entries", ".hoi4-mod-setup/: lock"], "file", 19, 16)
p.head(0, 284, "Outside it", 21)
for i, (k, t, b, c) in enumerate([("launch", "my_mod.mod", "in the game's mod folder", "game"), ("prog", "Programs for your user", "Agent Tools, and Git, Python,\nNode.js if missing", "tool"), ("back", "App data", "downloads, backups, journal", "file"), ("keys", "Credential store", "API keys, never inside the mod", "you")]):
    p.box(k, 0, 320 + i * 94, 370, 82, t, b, c, 19, 15)
p.save()

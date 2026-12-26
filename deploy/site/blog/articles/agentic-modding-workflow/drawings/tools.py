from kit import Drawing

d = Drawing("tools", 1060)
d.box("setup", 0, 0, 1000, 74, "HOI4 Agentic Setup", "finds the game and your mod, installs most of the rest, connects your AI client", "tool", 22, 17)
d.box("agent", 340, 216, 320, 118, "The agent", "Claude Code, Codex and others,\nworking by the rules of the kit", "agent", 24, 17)
d.box("kit", 0, 216, 230, 118, "Modding kit", "skills, specialists,\noffline wiki, checks", "file", 22, 17)
d.box("at", 770, 216, 230, 118, "Agent Tools", "read, write and draw\nscript, trees, maps", "tool", 22, 17)
d.box("img", 0, 452, 230, 104, "Imagegen", "flags, portraits, icons\nin the game's format", "tool", 22, 17)
d.box("mod", 340, 452, 320, 104, "Your mod folder", "plain script and textures", "file", 24, 18)
d.box("bl", 770, 452, 230, 104, "Blender Tools", "check and convert\n3D models", "tool", 22, 17)
d.box("live", 0, 674, 230, 104, "Live Tools", "play it, look,\nread the log", "tool", 22, 17)
d.box("game", 340, 674, 320, 104, "Hearts of Iron IV", "loads the mod, writes error.log", "game", 24, 17)
d.box("ext", 770, 674, 230, 104, "Script Extender", "adds commands the\ngame does not have", "tool", 22, 17)
d.arrow([(500, 78), (500, 210)], label="prepares", at=(512, 130))
d.arrow("kit", "agent", "how"); d.arrow([(666, 262), (764, 262)], label="asks", at=(694, 234)); d.arrow([(764, 296), (666, 296)], label="answers", at=(684, 302))
d.arrow("agent", "mod", "writes"); d.arrow("img", "mod", "art"); d.arrow("bl", "mod", "models"); d.arrow("mod", "game", "is loaded"); d.arrow("live", "game", "plays"); d.arrow("ext", "game", "extends")
d.arrow([(-6, 726), (-40, 690), (-40, 400), (-40, 200), (20, 172), (380, 172), (420, 210)], label="findings", at=(-26, 610))
d.save()

p = Drawing("tools-phone", 370)
y = 0
p.box("setup", 0, y, 362, 74, "HOI4 Agentic Setup", "installs and connects most of the rest", "tool", 20, 16); y += 108
p.box("kit", 0, y, 362, 74, "Modding kit", "skills, specialists, wiki, checks", "file", 20, 16); y += 108
p.box("agent", 0, y, 362, 74, "The agent", "in Claude Code, Codex and others", "agent", 21, 16); y += 118
p.box("at", 0, y, 362, 74, "Agent Tools", "read, write and draw script and maps", "tool", 20, 16); y += 86
p.box("img", 0, y, 175, 92, "Imagegen", "flags, icons,\nportraits", "tool", 20, 16); p.box("bl", 187, y, 175, 92, "Blender Tools", "3D models", "tool", 20, 16); y += 128
p.box("mod", 0, y, 362, 74, "Your mod folder", "plain script and textures", "file", 21, 16); y += 118
p.box("game", 0, y, 362, 74, "Hearts of Iron IV", "loads it, writes error.log", "game", 21, 16); y += 118
p.box("live", 0, y, 175, 92, "Live Tools", "play it, look,\nread the log", "tool", 20, 16); p.box("ext", 187, y, 175, 92, "Script\nExtender", "new commands", "tool", 19, 16)
p.arrow("setup", "kit"); p.arrow("kit", "agent", "how"); p.arrow("agent", "at", "uses"); p.arrow([(181, 498), (181, 530)]) if False else None
p.arrow([(88, 484 + 32), (88, 484 + 60)]); p.arrow([(274, 484 + 32), (274, 484 + 60)]); p.arrow("mod", "game", "is loaded")
p.arrow([(88, y - 5), (88, y - 40)]); p.arrow([(274, y - 5), (274, y - 40)])
p.save()

from kit import Drawing, SOFT

d = Drawing("find", 1000)
d.head(0, 0, "The game")
d.box("steam", 0, 40, 210, 110, "Where Steam is", "registry SteamPath,\nProgram Files", "tool", 20, 16)
d.box("libs", 260, 40, 210, 110, "Every library", "libraryfolders.vdf", "file", 20, 16)
d.box("game", 520, 40, 210, 110, "The game folder", "steamapps/common/\nHearts of Iron IV", "game", 20, 16)
d.arrow("steam", "libs"); d.arrow("libs", "game")
d.head(0, 190, "Your mod")
d.box("docs", 0, 230, 210, 110, "Launcher folder", "Documents/Paradox\nInteractive/.../mod", "file", 20, 16)
d.box("pick", 260, 230, 210, 110, "The mod", "new: a name\nold: pick a folder", "you", 20, 16)
d.box("desc", 520, 230, 210, 110, "Descriptors", "the .mod file whose\npath= matches", "tool", 20, 16)
d.arrow("docs", "pick"); d.arrow("pick", "desc")
d.box("claude", 800, 40, 200, 300, "Instructions", "CLAUDE.md\nAGENTS.md\n\nname, prefix,\nboth folders", "agent", 21, 17)
d.arrow([(736, 95), (794, 95)]); d.arrow([(736, 285), (794, 285)])
d.save()

p = Drawing("find-phone", 370)
y = 0
def col(title, rows):
    global y
    p.head(0, y, title, 21)
    y += 36
    prev = None
    for k, t, b, c in rows:
        p.box(k, 0, y, 370, 84, t, b, c, 19, 15)
        if prev:
            p.arrow(prev, k)
        prev = k
        y += 112
col("The game", [("steam", "Where Steam is", "registry key SteamPath, then Program Files", "tool"), ("libs", "Every Steam library", "libraryfolders.vdf", "file"), ("game", "The game folder", "steamapps/common/Hearts of Iron IV", "game")])
col("Your mod", [("docs", "The launcher's folder", "Documents/Paradox Interactive/\nHearts of Iron IV/mod", "file"), ("pick", "The mod", "new: a name. old: you pick the folder", "you"), ("desc", "Two descriptors", "the .mod file beside it,\nand its path= line", "tool")])
p.box("claude", 0, y + 4, 370, 80, "Instructions for the agent", "name, prefix, both folders", "agent", 19, 15)
p.arrow("desc", "claude")
p.save()

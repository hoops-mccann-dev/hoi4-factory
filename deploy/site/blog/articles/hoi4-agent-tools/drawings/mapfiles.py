from kit import Drawing

G = [("shape", "Provinces", "provinces.bmp\ndefinition.csv"), ("height", "Height", "heightmap.bmp\nworld_normal.bmp"), ("ground", "Ground", "terrain, rivers,\ntrees, cities .bmp"),
     ("paint", "Colour and water", "4 .dds textures"), ("states", "States", "7 new state files"), ("region", "Sea region", "1 strategic\nregion file"),
     ("places", "Positions", "buildings, unitstacks,\nweatherpositions"), ("names", "Names", "1 localisation file")]

d = Drawing("mapfiles", 1000)
d.box("call", 340, 170, 320, 120, "add_landmass", "one call,\n24 files", "tool", 25, 19)
where = [(0, 0), (370, 0), (740, 0), (0, 180), (740, 180), (0, 360), (370, 360), (740, 360)]
for (k, t, b), (x, y) in zip(G, where):
    d.box(k, x, y, 260, 100, t, b, "file", 22, 17)
    d.arrow("call", k)
d.save()

p = Drawing("mapfiles-phone", 370)
p.box("call", 35, 0, 300, 82, "add_landmass", "one call, 24 files", "tool", 22, 17)
for i, (k, t, b) in enumerate(G):
    p.box(k, 6 + (i % 2) * 180, 126 + (i // 2) * 112, 170, 98, t, b.replace("buildings, unitstacks,\nweatherpositions", "buildings, units,\nweather").replace("terrain, rivers,\ntrees, cities .bmp", "terrain, rivers,\ntrees, cities"), "file", 18, 15)
p.arrow([(185, 87), (185, 121)])
p.save()

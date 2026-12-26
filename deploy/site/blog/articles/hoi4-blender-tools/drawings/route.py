from kit import Drawing

d = Drawing("route", 1000)
d.legend(0, 0, {"you": "you", "agent": "your agent", "tool": "a service or tool", "file": "files", "game": "the game"}, 17)
B = [("pic", "1. Reference picture", "from real references,\nyou approve it", "you"),
     ("gen", "2. Model", "Tripo builds it,\nfrom 30 credits", "tool"),
     ("rig", "3. Rig and clips", "Tripo, rig 20 credits\n(tanks use the game's)", "tool"),
     ("fit", "4. Fit to HOI4", "Blender: size, ground,\nbones, clips", "agent"),
     ("exp", "5. Export", ".mesh, .anim and\nDDS textures", "file"),
     ("chk", "6. Checks", "file checks and a\nfresh reviewer", "agent"),
     ("ent", "7. Entity files", "names that tie mesh,\nclips and unit", "file"),
     ("see", "8. Preview", "stills and short videos,\nyou pass or list faults", "you"),
     ("map", "9. On the map", "you see it when\nthe game loads it", "game")]
for i, (k, t, b, c) in enumerate(B):
    row, col = divmod(i, 3)
    col = 2 - col if row == 1 else col
    d.box(k, col * 352, 46 + row * 156, 296, 108, t, b, c, 22, 17)
for a, b in zip(B, B[1:]):
    d.arrow(a[0], b[0])
d.save()

p = Drawing("route-phone", 370)
p.legend(0, -28, {"you": "you", "agent": "agent", "tool": "service"}, 15); p.legend(0, -2, {"file": "files", "game": "game"}, 15)
for i, (k, t, b, c) in enumerate(B):
    p.box(k, 8, 34 + i * 118, 354, 92, t, b, c, 20, 16)
    if i:
        p.arrow(B[i - 1][0], k)
p.save()

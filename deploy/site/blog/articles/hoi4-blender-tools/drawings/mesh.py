from kit import Drawing, SOFT

d = Drawing("mesh", 1000)
d.head(0, 0, "GER_infantry.mesh, the German soldier of the game")
d.panel("verts", 0, 46, 310, 208, "body: 1,800 vertices", ["p   position, 3 numbers", "n   normal, 3 numbers", "ta  tangent, 4 numbers", "u0  texture point, 2 numbers", "tri 2,687 triangles"], "file", 22, 17)
d.panel("skin", 345, 46, 310, 208, "skin: 4 slots a vertex", ["first vertex of the body:", "Hip          0.84", "RightUpLeg   0.13", "LeftUpLeg    0.03", "back_mid     0.00"], "file", 22, 17)
d.panel("mat", 690, 46, 310, 208, "material", ["shader PdxMeshAdvanced", "diffuse texture", "normal texture", "specular texture"], "file", 22, 17)
d.panel("bones", 0, 286, 310, 168, "skeleton: 33 bones", ["name and number", "parent bone", "inverse bind, 12 numbers"], "file", 22, 17)
d.panel("loc", 345, 286, 310, 168, "4 locators", ["named points on a bone", "head, left_foot,", "right_foot and one more"], "file", 22, 17)
d.panel("box", 690, 286, 310, 168, "collision box", ["a second shape", "8 corners", "no textures"], "file", 22, 17)

d.save()

p = Drawing("mesh-phone", 370)
p.head(8, 0, "GER_infantry.mesh", 20)
rows = [("verts", 168, "body: 1,800 vertices", ["position, normal, tangent", "texture point", "2,687 triangles"]),
        ("skin", 190, "skin: first vertex", ["Hip          0.84", "RightUpLeg   0.13", "LeftUpLeg    0.03", "back_mid     0.00"]),
        ("bones", 140, "skeleton: 33 bones", ["name, parent,", "inverse bind"]),
        ("loc", 116, "4 locators", ["named points on a bone"]),
        ("mat", 140, "material", ["shader and three", "textures"]),
        ("box", 116, "collision box", ["8 corners"])]
y = 38
for k, h, t, lines in rows:
    p.panel(k, 8, y, 354, h, t, lines, "file", 21, 17)
    y += h + 14
p.save()

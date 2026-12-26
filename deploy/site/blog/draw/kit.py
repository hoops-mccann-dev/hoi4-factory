"""Makes the hand-drawn .excalidraw files of the blog from a few words. Text is measured with Excalidraw's own font.

A drawing program lies beside the drawings of its article (articles/<slug>/drawings/<name>.py):

    from kit import Drawing
    d = Drawing("loop", 1000)                       # name, width of the sheet
    d.box("ask", 0, 40, 220, 90, "One sentence", "you write it", "you")
    d.arrow("ask", "plan", "reads")                 # between two boxes, or a list of points
    d.save()

Run it with  python <blog>/draw/draw.py <article folder> [name].  Every drawing has a wide version (about 1000 units, no
text under 17) and a phone version (<name>-phone, 370 units wide, no text under 15) with the same keys.
Colours say who acts, the same in every article: you, agent, tool, file, game, bad (what goes wrong), plain.
"""
import json, os, random
from PIL import ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "node_modules/@excalidraw/utils/dist/prod/assets/")
FONT = {5: "Excalifont.ttf", 3: "Cascadia Code.ttf"}
INK, SOFT, GROUND = "#eef1ff", "#aab4d8", "#0c1124"
# kind: (line, fill)
KINDS = {
    "you": ("#f2c46b", "#4a3810"),
    "agent": ("#b79bff", "#33256b"),
    "tool": ("#7fa2ff", "#1c3470"),
    "file": ("#a9b4d6", "#1d2544"),
    "game": ("#5fd9a8", "#134536"),
    "bad": ("#ff8f8f", "#4a1d26"),
    "plain": ("#dfe5ff", "transparent"),
}


class Drawing:
    def __init__(self, name, width=1000, seed=None, out=None):
        self.name, self.width, self.e, self.spots = name, width, [], {}
        self.r = random.Random(seed if seed is not None else name)
        self.out = out or os.environ.get("DRAW_OUT") or "."

    def add(self, **k):
        b = dict(id=f"e{len(self.e)}", angle=0, strokeColor=INK, backgroundColor="transparent", fillStyle="solid", strokeWidth=2,
                 strokeStyle="solid", roughness=1.3, opacity=100, groupIds=[], frameId=None, roundness=None, seed=self.r.randrange(1, 2**30),
                 version=1, versionNonce=1, isDeleted=False, boundElements=None, updated=1, link=None, locked=False, index=f"a{len(self.e):04d}")
        b.update(k)
        self.e.append(b)
        return b

    @staticmethod
    def size(t, z, f=5):
        font = ImageFont.truetype(FONTS + FONT[f], 100)
        lines = t.split("\n")
        return max(font.getlength(l) for l in lines) * z / 100, len(lines) * z * 1.25

    def text(self, x, y, t, z=18, color=None, align="left", mono=False):
        f = 3 if mono else 5
        w, h = self.size(t, z, f)
        x = x - w / 2 if align == "center" else x - w if align == "right" else x
        self.add(type="text", x=x, y=y, width=w, height=h, text=t, originalText=t, fontSize=z, fontFamily=f, textAlign=align,
                 verticalAlign="top", containerId=None, autoResize=True, lineHeight=1.25, strokeColor=color or INK)
        return w, h

    def head(self, x, y, t, z=24):
        """A heading inside the drawing."""
        self.text(x, y, t, z, SOFT)

    def area(self, key, x, y, w, h, kind="plain", dash=False):
        line, fill = KINDS[kind]
        self.add(type="rectangle", x=x, y=y, width=w, height=h, strokeColor=line, backgroundColor=fill, roundness={"type": 3},
                 strokeStyle="dashed" if dash or kind == "bad" else "solid")
        if key:
            self.spots[key] = (x, y, w, h)

    def box(self, key, x, y, w, h, title, body="", kind="plain", z=21, bz=None, mono=False, dash=False):
        """A box with a title and a small text, both centred. mono writes the text in the code font."""
        self.area(key, x, y, w, h, kind, dash)
        bz = bz or max(15, z - 4)
        tw, th = self.size(title, z)
        bw, bh = self.size(body, bz, 3 if mono else 5) if body else (0, 0)
        gap = 6 if body else 0
        for a, b, what in ((tw, w, title), (bw, w, body), (th + bh + gap, h, title)):
            if a > b - 14:
                print(f"  {self.name}: too tight: {what!r} {a:.0f} in {b:.0f}")
        top = y + (h - th - bh - gap) / 2
        self.text(x + w / 2, top, title, z, INK, "center")
        if body:
            self.text(x + w / 2, top + th + gap, body, bz, "#d5dcf5", "center", mono)

    def panel(self, key, x, y, w, h, title, lines, kind="plain", z=21, lz=17, gap=1.55, mono=False):
        """A box with a title and a list on the left."""
        self.area(key, x, y, w, h, kind)
        self.text(x + 18, y + 14, title, z)
        for i, l in enumerate(lines):
            if self.size(l, lz, 3 if mono else 5)[0] > w - 32:
                print(f"  {self.name}: too wide: {l!r}")
            self.text(x + 18, y + 14 + z * 1.25 + 10 + i * lz * gap, l, lz, "#d5dcf5", mono=mono)
        if 14 + z * 1.25 + 10 + len(lines) * lz * gap > h:
            print(f"  {self.name}: list too tall: {title!r}")

    def diamond(self, key, x, y, w, h, title, kind="plain", z=19):
        line, fill = KINDS[kind]
        self.add(type="diamond", x=x, y=y, width=w, height=h, strokeColor=line, backgroundColor=fill, roundness={"type": 2})
        tw, th = self.size(title, z)
        if tw / w + th / h > .98:
            print(f"  {self.name}: too tight in a diamond: {title!r}")
        self.text(x + w / 2, y + h / 2 - th / 2, title, z, INK, "center")
        self.spots[key] = (x, y, w, h)

    def arrow(self, a, b=None, label="", kind=None, at=None, dash=False, z=17, bend=0, sides=None):
        """arrow("ask", "plan") finds the two nearest sides. arrow([(x, y), ...]) follows points. bend moves the middle sideways.
        at places the label, sides=("right", "left") chooses the sides."""
        line = KINDS[kind][0] if kind else INK
        if isinstance(a, str):
            pts = self._between(a, b, sides)
            if bend:
                (x1, y1), (x2, y2) = pts
                n = ((x2 - x1) ** 2 + (y2 - y1) ** 2) ** .5 or 1
                pts = [pts[0], ((x1 + x2) / 2 - (y2 - y1) / n * bend, (y1 + y2) / 2 + (x2 - x1) / n * bend), pts[1]]
        else:
            pts = list(a)
        x, y = pts[0]
        q = [[px - x, py - y] for px, py in pts]
        self.add(type="arrow", x=x, y=y, width=max(p[0] for p in q) - min(p[0] for p in q), height=max(p[1] for p in q) - min(p[1] for p in q),
                 points=q, lastCommittedPoint=None, startBinding=None, endBinding=None, startArrowhead=None, endArrowhead="arrow", elbowed=False,
                 roundness={"type": 2}, strokeColor=line, strokeStyle="dashed" if dash else "solid")
        if label:
            m = pts[len(pts) // 2] if len(pts) % 2 else ((pts[0][0] + pts[-1][0]) / 2, (pts[0][1] + pts[-1][1]) / 2)
            w, h = self.size(label, z)
            flat = abs(pts[-1][0] - pts[0][0]) >= abs(pts[-1][1] - pts[0][1])
            tx, ty = at or ((m[0] - w / 2, m[1] - h - 7) if flat else (m[0] + 12, m[1] - h / 2))
            self.text(tx, ty, label, z, line if kind else SOFT)

    def _between(self, a, b, sides):
        def side(k, s):
            x, y, w, h = self.spots[k]
            return {"left": (x - 5, y + h / 2), "right": (x + w + 5, y + h / 2), "top": (x + w / 2, y - 5), "bottom": (x + w / 2, y + h + 5)}[s]
        if not sides:
            ax, ay, aw, ah = self.spots[a]
            bx, by, bw, bh = self.spots[b]
            gx = max(bx - ax - aw, ax - bx - bw)
            gy = max(by - ay - ah, ay - by - bh)
            sides = (("right", "left") if bx > ax else ("left", "right")) if gx >= gy else (("bottom", "top") if by > ay else ("top", "bottom"))
        return [side(a, sides[0]), side(b, sides[1])]

    # small hand-drawn signs, s is the height
    def line(self, pts, color=INK, width=2, fill="transparent"):
        x, y = pts[0]
        q = [[px - x, py - y] for px, py in pts]
        self.add(type="line", x=x, y=y, width=max(p[0] for p in q) - min(p[0] for p in q), height=max(p[1] for p in q) - min(p[1] for p in q), points=q,
                 lastCommittedPoint=None, startBinding=None, endBinding=None, startArrowhead=None, endArrowhead=None, strokeColor=color,
                 strokeWidth=width, backgroundColor=fill, roundness={"type": 2} if len(pts) > 5 else None)

    def oval(self, x, y, w, h, color=INK, fill="transparent", width=2):
        self.add(type="ellipse", x=x, y=y, width=w, height=h, strokeColor=color, backgroundColor=fill, strokeWidth=width)

    def person(self, x, y, s=56, kind="you"):
        c, f = KINDS[kind]
        self.oval(x + s * .28, y, s * .44, s * .44, c, f)
        self.line([(x, y + s), (x + s * .08, y + s * .68), (x + s * .3, y + s * .54), (x + s * .7, y + s * .54), (x + s * .92, y + s * .68), (x + s, y + s), (x, y + s)], c, 2, f)

    def robot(self, x, y, s=56, kind="agent"):
        c, f = KINDS[kind]
        self.add(type="rectangle", x=x + s * .1, y=y + s * .26, width=s * .8, height=s * .62, strokeColor=c, backgroundColor=f, roundness={"type": 3})
        self.line([(x + s / 2, y + s * .26), (x + s / 2, y + s * .08)], c)
        self.oval(x + s * .43, y - s * .02, s * .14, s * .14, c, c)
        for k in (.3, .58):
            self.oval(x + s * k, y + s * .45, s * .13, s * .13, c, c)
        self.line([(x + s * .36, y + s * .74), (x + s * .64, y + s * .74)], c)

    def page(self, x, y, s=56, kind="file"):
        c, f = KINDS[kind]
        w = s * .78
        self.line([(x, y), (x + w * .68, y), (x + w, y + s * .26), (x + w, y + s), (x, y + s), (x, y)], c, 2, f)
        for k in (.4, .58, .76):
            self.line([(x + w * .18, y + s * k), (x + w * .8, y + s * k)], c, 1.5)

    def screen(self, x, y, s=56, kind="game"):
        c, f = KINDS[kind]
        self.add(type="rectangle", x=x, y=y, width=s * 1.3, height=s * .78, strokeColor=c, backgroundColor=f, roundness={"type": 3})
        self.line([(x + s * .4, y + s), (x + s * .9, y + s)], c)
        self.line([(x + s * .65, y + s * .78), (x + s * .65, y + s)], c)

    def island(self, x, y, s=56, kind="game"):
        c, f = KINDS[kind]
        p = [(0, .5), (.12, .22), (.4, .06), (.7, .14), (.98, .3), (1.1, .6), (.86, .86), (.5, .96), (.2, .82), (0, .5)]
        self.line([(x + a * s, y + b * s) for a, b in p], c, 2, f)

    def legend(self, x, y, kinds, z=15, across=True):
        """What the colours mean: legend(0, 0, {"you": "you", "agent": "the agent"})."""
        for k, t in kinds.items():
            c, f = KINDS[k]
            self.add(type="rectangle", x=x, y=y + 1, width=20, height=16, strokeColor=c, backgroundColor=f, strokeWidth=1.5, roundness={"type": 3})
            w, _ = self.text(x + 28, y - 1, t, z, SOFT)
            if across:
                x += 28 + w + 26
            else:
                y += 26

    def bounds(self):
        xs, ys, xe, ye = [], [], [], []
        for e in self.e:
            pts = e.get("points") or [[0, 0], [e["width"], e["height"]]]
            xs.append(e["x"] + min(p[0] for p in pts)); xe.append(e["x"] + max(p[0] for p in pts))
            ys.append(e["y"] + min(p[1] for p in pts)); ye.append(e["y"] + max(p[1] for p in pts))
        return min(xs), min(ys), max(xe), max(ye)

    def save(self):
        x0, y0, x1, y1 = self.bounds()
        if x1 - x0 > self.width + 8:
            print(f"  {self.name}: {x1 - x0:.0f} wide, the sheet has {self.width}")
        pad = 14
        os.makedirs(self.out, exist_ok=True)
        doc = dict(type="excalidraw", version=2, source="https://excalidraw.com", elements=self.e,
                   appState=dict(viewBackgroundColor=GROUND, gridSize=None), files={})
        with open(os.path.join(self.out, self.name + ".excalidraw"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(doc, f, ensure_ascii=False, indent=1)
        w, h = x1 - x0 + 2 * pad, y1 - y0 + 2 * pad
        spots = {k: [round(v, 2) for v in ((a - x0 + pad) / w * 100, (b - y0 + pad) / h * 100, c / w * 100, e / h * 100)] for k, (a, b, c, e) in self.spots.items()}
        with open(os.path.join(self.out, self.name + ".spots.json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(spots, f)
        print(f"{self.name}  {w:.0f} x {h:.0f}")

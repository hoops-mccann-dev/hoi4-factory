#!/usr/bin/env python3
"""Turn one finished 3D unit into what a results panel shows: the game's own model with its movements, and two pictures.

Run: scripts/py.sh scripts/results-panel/unit_model.py <unit folder> <out folder> --kit <the kit's .tools/3d_pipeline>
The unit folder holds <stem>.mesh, <stem>_diffuse.dds, <stem>_<movement>.anim and, if the unit carries something,
<stem>_weapon.mesh and <stem>_shield.mesh. --air <entity scale> is for what flies: framed by its wings, without a shadow,
and with --beside <mesh of a game aircraft> <its entity scale> next to that aircraft in the map picture.
--mount <mount folder> <.asset with both entities> puts a rider on his mount as the game does it: on the bone, at the scale and with the
pairs of movements that the entities name. Writes model.glb, finished.png and map.png,
and for a unit that carries something hands-idle.png and hands-attack.png, and shield.png from behind a shield.
It also names pieces that leave the body, such as a rivet that floats behind the back in the attack. Needs numpy, scipy and Pillow.
"""
import argparse
import io
import json
import re
import struct
import sys
from pathlib import Path
from types import SimpleNamespace

import numpy as np
from PIL import Image, ImageFilter

MOVES = {"idle": "Idle", "move": "Walk", "attack": "Attack", "defend": "Defend", "retreat": "Retreat", "death": "Death"}  # file ending: name on the page
MIRROR = np.diag([1.0, 1.0, -1.0, 1.0])  # the game's space is left-handed, glTF's is right-handed
SHADE = (0.31, 0.31, 0.305)  # of the shadow in the model to turn, before the viewer brightens it
AIR_VIEW = "150deg 55deg 105%"  # where the reader starts to look at what flies: from behind and above
AIR_PIXELS = 17.3  # one unit of the game world on the map picture of what flies, saved at twice the size
BACKDROP, GROUND = (199, 199, 198), (96, 104, 84)


def surface(pdx, path):
    """Triangles, texture places and normals of a .mesh, without its selection box and unpainted parts."""
    mesh, uv, painted = pdx.load_mesh(path), [], []
    for shape in pdx.read(path).child("object").children:
        for part in (x for x in shape.children if x.name == "mesh"):
            count, u = len(part.properties["p"]) // 3, part.properties.get("u0")
            uv.append(np.array(u, float).reshape(-1, 2) if u else np.zeros((count, 2)))
            painted.append(np.full(count, bool(u)))
    seen = np.concatenate(painted) & ~mesh.collision
    tris = mesh.triangles[seen[mesh.triangles].all(1)]
    return mesh, tris, np.vstack(uv)


def texture(folder, stem, part, kind="diffuse"):
    """The part's own texture, else the body's."""
    for name in (f"{stem}{part}_{kind}.dds", f"{stem}_{kind}.dds"):
        if (folder / name).is_file():
            return Image.open(folder / name).convert("RGBA")
    return None


def load(pdx, folder):
    """A unit from its folder. A single .mesh file gives that body alone, standing still."""
    still = folder.is_file()
    meshes = [folder] if still else sorted(folder.glob("*.mesh"), key=lambda f: len(f.name))
    if not meshes:
        sys.exit(f"no .mesh in {folder}")
    stem, folder = meshes[0].stem, meshes[0].parent
    body, tris, uv = surface(pdx, meshes[0])
    unit = {"stem": stem, "air": False, "free": np.zeros(len(body.positions), bool), "strike": 0.5, "names": MOVES, "body": body, "bind": np.linalg.inv(body.inverse_bind), "moves": {},
            "parts": [{"tris": tris, "uv": uv, "mesh": body, "bone": None, "tex": texture(folder, stem, "")
                       , "normal": texture(folder, stem, "", "normal")}]}
    names = [b.split(":")[-1].lower() for b in body.bones]
    for file in meshes[1:]:
        part = file.stem[len(stem):]
        if part.strip("_") not in names:
            sys.exit(f"{file.name}: the body has no bone named {part.strip('_')}")
        mesh, tris, uv = surface(pdx, file)
        own = (folder / f"{stem}{part}_normal.dds").is_file() or not (folder / f"{stem}{part}_diffuse.dds").is_file()
        unit["parts"].append({"tris": tris, "uv": uv, "mesh": mesh, "bone": names.index(part.strip("_")), "tex": texture(folder, stem, part),
                              "normal": texture(folder, stem, part, "normal") if own else None})
    if still:
        unit["moves"]["idle"] = (1, np.eye(4)[None, None].repeat(len(body.bones), 1))
        return unit
    if "arrow" in names:  # a bow: the arrow flies away, so it counts for no frame, and the full draw stands for the attack
        flies = [i for i, n in enumerate(names) if n.startswith(("arrow", "string"))]
        unit.update(free=(body.weights * np.isin(body.joints, flies)).sum(1) > 0.5, strike=0.4)
    for move in MOVES:
        file = folder / f"{stem}_{move}.anim"
        if file.is_file():
            anim = pdx.load_anim(file)
            unit["moves"][move] = (anim.fps, pdx.skinning_matrices(body, anim))
    if "idle" not in unit["moves"]:
        sys.exit(f"{stem}_idle.anim is missing")
    return unit


def mounted(pdx, unit, mount, asset):
    """The rider and his mount as one unit. The game loops both on their own, so a movement repeats until both come round together."""
    entities = re.findall(r"^entity\s*=\s*\{.*?^\}", asset.read_text(encoding="utf-8-sig"), re.S | re.M)
    named = {re.search(r'name\s*=\s*"([^"]+)"', e)[1]: e for e in entities}
    rider = next(e for e in entities if re.search(rf'pdxmesh\s*=\s*"{unit["stem"]}_mesh"', e))
    link = next(m for e in entities for m in re.finditer(r'attach\s*=\s*\{[^}]*?(\w+)\s*=\s*"([^"]+)"\s*\}', e) if named.get(m[2]) is rider)
    carrier = next(e for e in entities if link[0] in e)
    pair = dict(re.findall(r'state\s*=\s*\{\s*name\s*=\s*"(\w+)"\s*animation\s*=\s*"(\w+)"', carrier))
    scale = float(re.search(r"^\tscale\s*=\s*([\d.]+)", rider, re.M)[1])
    body, under, count = unit["body"], load(pdx, mount), len(unit["body"].bones)
    seat = [b.split(":")[-1] for b in under["body"].bones].index(link[1])
    for move, (fps, own) in unit["moves"].items():
        pace, below = under["moves"][pair[move]]
        if move == "death":
            total = max(len(own), round(len(below) * fps / pace))
            mine, his = np.minimum(np.arange(total), len(own) - 1), np.minimum((np.arange(total) * pace / fps).round().astype(int), len(below) - 1)
        else:
            lap, turn = len(own) - 1, (len(below) - 1) * fps / pace
            times = min(range(1, 6), key=lambda n: (round(abs(n * lap / turn - max(1, round(n * lap / turn))) / n, 2), n))
            total = times * lap
            mine, his = np.arange(total + 1) % lap, (np.arange(total + 1) / total * max(1, round(total / turn)) * (len(below) - 1)).round().astype(int) % (len(below) - 1)
            if move == "attack":
                unit["strike"] *= 1 / times
        place = below[his][:, seat] @ under["bind"][seat] @ np.diag([scale, scale, scale, 1])
        unit["moves"][move] = (fps, np.concatenate([place[:, None] @ own[mine], below[his]], 1))
    unit["body"] = SimpleNamespace(**{**vars(body), "bones": list(body.bones) + [f"{b} mount" for b in under["body"].bones], "inverse_bind": np.concatenate([body.inverse_bind, under["body"].inverse_bind])})
    unit["parts"][0]["mesh"] = unit["body"]
    unit["bind"] = np.linalg.inv(unit["body"].inverse_bind)
    skin = under["parts"][0]
    skin["mesh"] = SimpleNamespace(**{**vars(skin["mesh"]), "joints": np.where(skin["mesh"].joints >= 0, skin["mesh"].joints + count, -1)})
    unit["parts"].append(skin)
    unit["tall"] = np.ptp(body.positions[:, 1]) * scale  # he sits, so his height is taken from him standing


def height(pdx, unit):
    """How tall the figure stands."""
    return unit.get("tall") or np.ptp(posed(pdx, unit, "idle", 0)[0][0][:, 1])


def extent(pdx, unit, move):
    """Where a movement takes place: its middle, its half height, and its half width seen from every 15 degrees of half a turn."""
    count = len(unit["moves"][move][1])
    points = np.vstack([q for f in range(0, count, max(1, count // 12)) for (body, *_), *others in [posed(pdx, unit, move, f)] for q in (body[~unit["free"]][::3], *(p[0][::3] for p in others))])
    low, high = points.min(0), points.max(0)
    middle = (low + high) / 2
    x, z = (points - middle)[:, [0, 2]].T
    wide = [np.abs(x * np.cos(a) - z * np.sin(a)).max() for a in np.radians(np.arange(0, 180, 15))]
    return [round(float(v), 3) for v in (*middle, (high[1] - low[1]) / 2, *wide)]


# ---- the model for the browser

class Glb:
    """Collects the pieces of one glTF file."""

    def __init__(self):
        self.blob, self.views, self.access, self.images = bytearray(), [], [], []

    def view(self, data, target=None):
        self.blob.extend(b"\0" * (-len(self.blob) % 4))
        self.views.append({"buffer": 0, "byteOffset": len(self.blob), "byteLength": len(data), **({"target": target} if target else {})})
        self.blob.extend(data)
        return len(self.views) - 1

    def put(self, array, kind, code, target=None, limits=False):
        array = np.ascontiguousarray(array)
        entry = {"bufferView": self.view(array.tobytes(), target), "componentType": code, "count": len(array), "type": kind}
        if limits:
            flat = array.reshape(len(array), -1)
            entry.update(min=[float(x) for x in flat.min(0)], max=[float(x) for x in flat.max(0)])
        self.access.append(entry)
        return len(self.access) - 1

    def picture(self, image):
        out = io.BytesIO()
        image.convert("RGB").save(out, "JPEG", quality=88)
        self.images.append({"bufferView": self.view(out.getvalue()), "mimeType": "image/jpeg"})
        return len(self.images) - 1

    def write(self, file, doc):
        doc = {"asset": {"version": "2.0"}, "scene": 0, **doc, "images": self.images, "textures": [{"source": i} for i in range(len(self.images))],
               "accessors": self.access, "bufferViews": self.views, "buffers": [{"byteLength": len(self.blob)}]}
        head = json.dumps(doc, separators=(",", ":")).encode()
        head += b" " * (-len(head) % 4)
        body = bytes(self.blob) + b"\0" * (-len(self.blob) % 4)
        file.write_bytes(struct.pack("<III", 0x46546C67, 2, 28 + len(head) + len(body)) + struct.pack("<II", len(head), 0x4E4F534A) + head
                         + struct.pack("<II", len(body), 0x004E4942) + body)


def paint(part, out):
    """The material of a part."""
    made = {"pbrMetallicRoughness": {"baseColorTexture": {"index": out.picture(part["tex"])}, "metallicFactor": 0, "roughnessFactor": 0.85}, "doubleSided": True}
    if part["normal"] is not None and part["normal"].size[0] > 64:
        n = np.asarray(part["normal"]).astype(float) / 127.5 - 1  # the game keeps x in green and y in alpha
        x, y = n[..., 1], n[..., 3]
        z = np.sqrt(np.clip(1 - x * x - y * y, 0, 1))
        made["normalTexture"] = {"index": out.picture(Image.fromarray(np.uint8(np.clip((np.stack([x, y, z], 2) + 1) * 127.5, 0, 255))))}
    return made


def shape(part, out, material):
    """The mesh of a part."""
    mesh = part["mesh"]
    used, tris = np.unique(part["tris"], return_inverse=True)
    tris = tris.reshape(-1, 3)[:, [0, 2, 1]]
    norm = mesh.normals[used] * [1, 1, -1]
    norm = norm / np.maximum(np.linalg.norm(norm, axis=1, keepdims=True), 1e-9)
    norm[np.linalg.norm(norm, axis=1) < 0.5] = [0, 1, 0]
    at = {"POSITION": out.put((mesh.positions[used] * [1, 1, -1]).astype("<f4"), "VEC3", 5126, 34962, True),
          "NORMAL": out.put(norm.astype("<f4"), "VEC3", 5126, 34962), "TEXCOORD_0": out.put(part["uv"][used].astype("<f4"), "VEC2", 5126, 34962)}
    if part["bone"] is None:
        weights = mesh.weights[used]
        at["JOINTS_0"] = out.put(np.where(weights > 0, mesh.joints[used], 0).astype("<u2"), "VEC4", 5123, 34962)
        at["WEIGHTS_0"] = out.put(weights.astype("<f4"), "VEC4", 5126, 34962)
    return {"primitives": [{"attributes": at, "indices": out.put(tris.ravel().astype("<u4"), "SCALAR", 5125, 34963), "material": material}]}


def pieces(matrix):
    """Places, turns and sizes of a stack of matrices."""
    from scipy.spatial.transform import Rotation
    size = np.linalg.norm(matrix[..., :3, :3], axis=-2)
    quat = Rotation.from_matrix((matrix[..., :3, :3] / size[..., None, :]).reshape(-1, 3, 3)).as_quat().reshape(*matrix.shape[:-2], 4)
    return matrix[..., :3, 3], quat, size


def figure(unit, first, nodes, meshes, name=""):
    """One node for each bone, the body on them and each carried part on its bone. Returns where the bones begin and the body's own node."""
    start, half = len(nodes), len(unit["parts"]) if name else 0
    bones = [b.split(":")[-1] + name for b in unit["body"].bones]
    nodes += [{"name": b, "translation": first[0][i].tolist(), "rotation": first[1][i].tolist(), "scale": first[2][i].tolist()} for i, b in enumerate(bones)]
    nodes.append({"name": "Body" + name, "mesh": half, "skin": 1 if name else 0})
    for number, part in enumerate(unit["parts"][1:], 1):
        nodes.append({"name": f"Part {number}{name}", "mesh": half + number, **({"skin": 1 if name else 0} if part["bone"] is None else {})})
        if part["bone"] is None:
            continue
        nodes[start + part["bone"]].setdefault("children", []).append(len(nodes) - 1)
    return start


def clip(name, fps, matrices, starts, out):
    """One movement, for the figure and for its shadow."""
    place, turn, size = pieces(matrices)
    for f in range(1, len(turn)):  # the shorter way round between two frames
        turn[f] *= np.where((turn[f] * turn[f - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    time = out.put((np.arange(len(place)) / fps).astype("<f4"), "SCALAR", 5126, None, True)
    made = {"name": name, "samplers": [], "channels": []}
    for bone in range(matrices.shape[1]):
        tracks = [("translation", place, "VEC3"), ("rotation", turn, "VEC4")] + ([("scale", size, "VEC3")] if np.ptp(size[:, bone]) > 1e-3 else [])
        for path, values, kind in tracks:
            made["samplers"].append({"input": time, "output": out.put(values[:, bone].astype("<f4"), kind, 5126)})
            made["channels"] += [{"sampler": len(made["samplers"]) - 1, "target": {"node": s + bone, "path": path}} for s in starts]
    return made


def glb(pdx, unit, file):
    """One skinned glTF: every bone is a node of its own that carries its place in the world, so no hierarchy is needed."""
    out, materials, meshes, nodes, drawn = Glb(), [], [], [], {}
    for part in unit["parts"]:
        key = part["tex"].tobytes()
        if key not in drawn:
            materials.append(paint(part, out))
            drawn[key] = len(materials) - 1
        meshes.append(shape(part, out, drawn[key]))
    body, bones = unit["body"], len(unit["body"].bones)
    world = {k: MIRROR @ (m @ unit["bind"]) @ MIRROR for k, (_, m) in unit["moves"].items()}
    first = pieces(world["idle"][0])
    figure(unit, first, nodes, meshes)
    starts = [0]
    if not unit["air"]:
        starts.append(shadow(unit, first, nodes, meshes, materials))
    children = {c for n in nodes for c in n.get("children", [])}
    inverse = out.put((MIRROR @ body.inverse_bind @ MIRROR).transpose(0, 2, 1).astype("<f4"), "MAT4", 5126)
    extras = {"frames": {unit["names"][move]: extent(pdx, unit, move) for move in unit["moves"]}, **({"view": AIR_VIEW} if unit["air"] else {})}
    out.write(file, {
        "asset": {"version": "2.0", "extras": extras},
        "scenes": [{"nodes": [i for i in range(len(nodes)) if i not in children]}], "nodes": nodes, "meshes": meshes, "materials": materials,
        "skins": [{"joints": list(range(s, s + bones)), "inverseBindMatrices": inverse} for s in starts],
        "animations": [clip(unit["names"][move], fps, world[move], starts, out) for move, (fps, _) in unit["moves"].items()],
        **({} if unit["air"] else {"extensionsUsed": ["KHR_materials_unlit"]})})


def shadow(unit, first, nodes, meshes, materials):
    """The same figure once more, dark and pressed flat on the ground by its parent, so it follows every movement. Returns where its bones begin."""
    materials.append({"pbrMetallicRoughness": {"baseColorFactor": [*SHADE, 1], "metallicFactor": 0, "roughnessFactor": 1}, "extensions": {"KHR_materials_unlit": {}}, "doubleSided": True})
    meshes += [{"primitives": [{**p, "material": len(materials) - 1} for p in mesh["primitives"]]} for mesh in meshes]
    twin = figure(unit, first, nodes, meshes, " shadow")
    nodes.append({"name": "Ground", "scale": [1, 0.001, 1], "translation": [0, -0.02, 0], "children": list(range(twin, twin + len(unit["body"].bones)))})
    return twin


# ---- the pictures

def posed(pdx, unit, move, frame):
    """Every part in one frame of a movement: points, normals, triangles, texture places, texture."""
    skins = unit["moves"][move][1][frame]
    out = []
    for part in unit["parts"]:
        mesh = part["mesh"]
        if part["bone"] is None:
            points = pdx.skin(mesh, skins)
            safe = np.where(mesh.joints >= 0, mesh.joints, 0)
            turned = np.einsum("vkij,vj->vki", skins[safe][..., :3, :3], mesh.normals)
            normals = (turned * mesh.weights[..., None]).sum(1)
        else:
            at = skins[part["bone"]] @ unit["bind"][part["bone"]]
            points, normals = mesh.positions @ at[:3, :3].T + at[:3, 3], mesh.normals @ at[:3, :3].T
        out.append((points * [1, 1, -1], normals * [1, 1, -1], part["tris"], part["uv"], np.asarray(part["tex"].convert("RGB")).astype(float)))
    return out


def triangle(xy, depth, wide, high):
    """The pixels of a triangle that lie before what is drawn already: where they are, which ones, and their share of the three corners."""
    a, b, d = xy
    area = (b[0] - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (b[1] - a[1])
    x0, y0 = np.maximum(np.floor(xy.min(0)).astype(int), 0)
    x1, y1 = np.minimum(np.ceil(xy.max(0)).astype(int) + 1, (wide, high))
    if abs(area) < 1e-9 or x0 >= x1 or y0 >= y1:
        return None
    gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
    wb = ((gx - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (gy - a[1])) / area
    wd = ((b[0] - a[0]) * (gy - a[1]) - (gx - a[0]) * (b[1] - a[1])) / area
    share = np.stack([1 - wb - wd, wb, wd], 2)
    z = share @ depth[1]
    spot = np.s_[y0:y1, x0:x1]
    inside = (share >= -1e-6).all(2) & (z > depth[0][spot])
    return (spot, inside, share[inside], z[inside]) if inside.any() else None


def read(tex, place):
    """The colour of a texture at places between its pixels."""
    th, tw = tex.shape[:2]
    fx, fy = (place[:, 0] % 1) * tw - 0.5, (place[:, 1] % 1) * th - 0.5
    ix, iy = np.floor(fx).astype(int), np.floor(fy).astype(int)
    rx, ry = (fx - ix)[:, None], (fy - iy)[:, None]
    return ((tex[iy % th, ix % tw] * (1 - rx) + tex[iy % th, (ix + 1) % tw] * rx) * (1 - ry)
            + (tex[(iy + 1) % th, ix % tw] * (1 - rx) + tex[(iy + 1) % th, (ix + 1) % tw] * rx) * ry)


def look(turn, tilt):
    """The turn of the world for a reader who looks from this side and height."""
    c, s, ct, st = np.cos(turn), np.sin(turn), np.cos(tilt), np.sin(tilt)
    return np.array([[1, 0, 0], [0, ct, -st], [0, st, ct]]) @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


def draw(parts, wide, high, scale, turn=-0.5, tilt=0.1, back=BACKDROP, floor=0.945, air=False, near=None):
    """A lit picture with every pixel read from the texture, drawn at twice the size and made smaller. With near, a close view of that point."""
    w, h, k = wide * 2, high * 2, scale * 2
    view = look(turn, tilt)
    colour, depth, hit = np.zeros((h, w, 3)), np.full((h, w), -np.inf), np.zeros((h, w), bool)
    low = min(p[0][:, 1].min() for p in parts)
    turned = [(p[0] - [0, low, 0]) @ view.T for p in parts]
    centre = (min(t[:, 0].min() for t in turned) + max(t[:, 0].max() for t in turned)) / 2
    base = h * floor
    if air:  # in the middle of the picture, over no ground
        base = h / 2 + (min(t[:, 1].min() for t in turned) + max(t[:, 1].max() for t in turned)) / 2 * k
    if near is not None:
        spot = (near - [0, low, 0]) @ view.T
        centre, base, air = spot[0], h / 2 + spot[1] * k, True
    key, fill = np.array([-0.45, 0.6, 0.66]), np.array([0.75, 0.15, 0.6])
    for (_, normals, tris, uv, tex), points in zip(parts, turned):
        xy = np.stack([w / 2 + (points[:, 0] - centre) * k, base - points[:, 1] * k], 1)
        n = normals @ view.T
        n = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
        corners = xy[tris]
        for t in tris[((corners.max(1) > 0) & (corners.min(1) < (w, h))).all(1)]:
            found = triangle(xy[t], (depth, points[t, 2]), w, h)
            if not found:
                continue
            spot, inside, share, z = found
            normal = share @ n[t]
            normal *= np.where(normal[:, 2:] < 0, -1, 1)
            light = 0.62 + 0.62 * np.clip(normal @ key, 0, 1) + 0.2 * np.clip(normal @ fill, 0, 1)
            colour[spot][inside] = 255 * (read(tex, share @ uv[t]) / 255) ** 0.8 * light[:, None]
            depth[spot][inside] = z
            hit[spot][inside] = True
    paper = np.ones((h, w, 3)) * np.array(back, float)
    dark = np.zeros((h, w), np.uint8)
    for points in turned if not air else []:  # each point dropped on the ground
        flat = np.linalg.solve(view, points.T).T * [1, 0, 1] @ view.T
        x, y = (w / 2 + (flat[:, 0] - centre) * k).astype(int), (base - flat[:, 1] * k).astype(int)
        ok = (x >= 0) & (x < w) & (y >= 0) & (y < h)
        dark[y[ok], x[ok]] = 255
    soft = Image.fromarray(dark).filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(max(2, k * 0.12)))
    paper *= 1 - 0.38 * (np.asarray(soft).astype(float) / 255)[..., None]
    out = np.where(hit[..., None], colour, paper)
    return Image.fromarray(np.uint8(np.clip(out, 0, 255))).resize((wide, high), Image.LANCZOS)


def scatter(points, tris, near, reach):
    """Points spread over the triangles around a hand, counted from it in hand sizes."""
    corners = (points[tris] - near) / reach
    corners = corners[(np.abs(corners.mean(1)) < 8).all(1)]
    steps = [(a, b, 6 - a - b) for a in range(7) for b in range(7 - a)]
    return np.einsum("gc,tcd->tgd", np.array(steps) / 6, corners).reshape(-1, 3)


def best_sides(parts, own, near, reach):
    """The two sides, opposite each other, from which most of a part of the body is seen."""
    points, _, tris = parts[0][:3]
    mine = own[tris].all(1)
    grains = [scatter(points, tris[mine], near, reach), scatter(points, tris[~mine], near, reach)] + [scatter(p[0], p[2], near, reach) for p in parts[1:]]
    is_mine = np.repeat([True, False], [len(grains[0]), sum(map(len, grains[1:]))])
    grains = np.vstack(grains)

    def shows(turn, tilt):  # how many of 24 by 24 fields it is in front of everything else
        seen = grains @ look(turn, tilt).T
        field = np.floor(seen[:, :2] * 12).astype(int) + 12
        ok = ((field >= 0) & (field < 24)).all(1)
        place, front = field[ok] @ [1, 24], np.full((2, 576), -np.inf)
        np.maximum.at(front, (np.where(is_mine[ok], 0, 1), place), seen[ok, 2])
        return int((front[0] > front[1]).sum())
    sides = sorted(((shows(a, b), a, b) for a in np.radians(range(0, 360, 30)) for b in (0.1, 0.7)), reverse=True)
    return sides[0][1:], next(s for s in sides if np.cos(s[1] - sides[0][1]) < -0.4)[1:]


def hands(pdx, unit, out):
    """Both hands close, in rest and in the attack, each from the two sides that show most of it. A bad grip is seen here first."""
    body = unit["body"]
    names = [b.split(":")[-1].lower() for b in body.bones]
    for move, at in (("idle", 0.0), ("attack", unit["strike"])):
        if move not in unit["moves"]:
            continue
        parts = posed(pdx, unit, move, int(at * (len(unit["moves"][move][1]) - 1)))
        picture = Image.new("RGB", (1400, 1400), BACKDROP)
        for row, side in enumerate(("right", "left")):
            own = (body.weights * (body.joints == names.index(side + "hand"))).sum(1) > 0.5
            points = parts[0][0]
            near, reach = (points[own].min(0) + points[own].max(0)) / 2, np.ptp(points[own], axis=0).max()
            sides = best_sides(parts, own, near, reach)
            for column, (turn, tilt) in enumerate(sides):
                picture.paste(draw(parts, 694, 694, 320 / reach, turn, tilt, near=near), (column * 706, row * 706))
        picture.save(out / f"hands-{move}.png")


def shield(pdx, unit, out):
    """The arm behind the shield, in rest and in the attack, and how far the shield is from the arm at worst. From the front a floating shield looks right."""
    from scipy.spatial import cKDTree
    body = unit["body"]
    names = [b.split(":")[-1].lower() for b in body.bones]
    held = next((i for i, p in enumerate(unit["parts"]) if p["bone"] is not None and names[p["bone"]] == "shield"), None)
    if held is None or unit["free"].any():
        return ""
    arms = {}
    for side in ("left", "right"):
        bones = [names.index(side + b) for b in ("hand", "forearm")]
        arms[side] = (body.weights * np.isin(body.joints, bones)).sum(1) > 0.5
    picture = Image.new("RGB", (1400, 1400), BACKDROP)
    gaps, tall = {}, height(pdx, unit)
    for move, (_, frames) in unit["moves"].items():
        for f in range(0, 0 if move == "death" else len(frames), 3):
            parts = posed(pdx, unit, move, f)
            plate = parts[held][0]
            where = cKDTree(scatter(plate, parts[held][2], plate.mean(0), np.ptp(plate, axis=0).max()) * np.ptp(plate, axis=0).max() + plate.mean(0))
            for side, own in arms.items():
                gaps.setdefault(side, []).append((where.query(parts[0][0][own])[0].min() / tall * 180, move))
    side = min(gaps, key=lambda s: np.mean([g for g, _ in gaps[s]]))
    for row, (move, at) in enumerate(s for s in (("idle", 0.0), ("attack", unit["strike"])) if s[0] in unit["moves"]):
        parts = posed(pdx, unit, move, int(at * (len(unit["moves"][move][1]) - 1)))
        arm = parts[0][0][arms[side]]
        near, reach = (arm.min(0) + arm.max(0)) / 2, np.ptp(arm, axis=0).max()
        for column, (turn, tilt) in enumerate(best_sides(parts, arms[side], near, reach)):
            picture.paste(draw(parts, 694, 694, 400 / reach, turn, tilt, near=near), (column * 706, row * 706))
    picture.save(out / "shield.png")
    gap, move = max(gaps[side])
    return f", shield.png: the shield is at most {gap:.1f} cm from the {side} arm, in {move}, death left out, on a figure of 180 cm"


def loose(pdx, unit):
    """Rivets, discs and other separate pieces of the body, but not the string and the arrow of a bow, that move away from it by more than 1 cm, counted from where they are at rest."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    from scipy.spatial import cKDTree
    start, tris = unit["body"].positions, unit["parts"][0]["tris"]
    tall = height(pdx, unit)
    spot = np.unique(np.round(start / np.ptp(start[:, 1]) * 2e4), axis=0, return_inverse=True)[1].ravel()  # corners at one place belong together
    edges, count = spot[np.vstack([tris[:, :2], tris[:, 1:]])], spot.max() + 1
    piece = connected_components(coo_matrix((np.ones(len(edges)), edges.T), shape=(count, count)), directed=False)[1][spot[tris[:, 0]]]
    ids, sizes = np.unique(piece, return_counts=True)
    small = [(np.unique(tris[piece == i]), tris[piece != i]) for i, n in zip(ids, sizes) if n >= 4 and n < sizes.max() and not unit["free"][tris[piece == i]].any()]
    share = np.array([[2, 2, 2], [4, 1, 1], [1, 4, 1], [1, 1, 4]]) / 6
    rest_gap, worst = {}, {}  # idle comes first, and its first frame is the rest
    for move, (_, frames) in unit["moves"].items():
        for f in np.linspace(0, len(frames) - 1, 5).astype(int):
            points = posed(pdx, unit, move, f)[0][0]
            for number, (own, rest) in enumerate(small):
                near, reach = points[own].mean(0), np.ptp(points[own], axis=0).max() + tall * 0.12
                body = np.vstack([points[np.unique(rest)], np.einsum("gc,tcd->tgd", share, points[rest]).reshape(-1, 3)])
                body = body[(np.abs(body - near) < reach).all(1)]
                gap = cKDTree(body).query(points[own])[0].min() / tall * 180 if len(body) else 99
                worst[number] = max(worst.get(number, (0, "")), (gap - rest_gap.setdefault(number, gap), move))
    away = sorted((w for w in worst.values() if w[0] > 1), reverse=True)
    return f"\nLOOSE: {len(away)} pieces leave the body, on a figure of 180 cm: " + ", ".join(f"{g:.1f} cm in {m}" for g, m in away) if away else ""


def air_pictures(pdx, unit, out, scale, beside):
    """What flies: large from behind and above, and at map size with an aircraft of the game beside it for the size."""
    stand = posed(pdx, unit, "idle", 0)
    span = np.ptp(stand[0][0][:, 0])
    draw(stand, 1500, 1000, 1500 * 0.94 / span, turn=np.pi - 0.45, tilt=0.6, air=True).save(out / "finished.png")
    shown = [(unit, scale)] + ([(load(pdx, beside[0]), beside[1])] if beside else [])
    strip = Image.new("RGB", (350 * len(shown), 200), GROUND)
    for i, (one, size) in enumerate(shown):
        strip.paste(draw(posed(pdx, one, "idle", 0), 350, 200, AIR_PIXELS * size, turn=-0.45, tilt=0.95, back=GROUND, air=True), (i * 350, 0))
    strip.save(out / "map.png")


def pictures(pdx, unit, out):
    stand = posed(pdx, unit, "idle", 0)
    points = np.vstack([p[0] for p in stand])
    tall = np.ptp(points[:, 1])
    high, scale = 1500, 1500 * 0.86 / (tall * 1.05)
    turn = -0.9 if "tall" in unit else -0.5  # a mount is long, so more of its side is shown
    wide = int(np.clip(np.ptp((points @ look(turn, 0.1).T if "tall" in unit else points)[:, 0]) * scale * 1.25, 1000, 1500))
    draw(stand, wide, high, scale, turn).save(out / "finished.png")
    # map size: the body about 52 pixels tall, saved at twice that for sharp screens
    body = height(pdx, unit)
    shots = [("idle", 0.0), ("move", 0.25), ("attack", unit["strike"])]
    down = 300 if "tall" in unit else 200  # never wider, or the page would show it smaller than the others
    strip = Image.new("RGB", (700, down), GROUND)
    for i, (move, at) in enumerate(s for s in shots if s[0] in unit["moves"]):
        frames = len(unit["moves"][move][1])
        strip.paste(draw(posed(pdx, unit, move, int(at * (frames - 1))), 233, down, 104 / body, turn=-0.6, tilt=0.35, back=GROUND, floor=0.78), (i * 233, 0))
    strip.save(out / "map.png")


def main():
    parser = argparse.ArgumentParser(description="Make the model and the pictures of a finished unit for a results panel.")
    parser.add_argument("unit", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--kit", type=Path, required=True, help="the .tools/3d_pipeline folder of the modding kit, which reads the game's files")
    parser.add_argument("--air", type=float, metavar="SCALE", help="it flies: the scale of its entity")
    parser.add_argument("--beside", nargs=2, metavar=("MESH", "SCALE"), help="with --air: the .mesh of an aircraft of the game and the scale of its entity")
    parser.add_argument("--mount", nargs=2, type=Path, metavar=("FOLDER", "ASSET"), help="he rides: the folder of the mount and the .asset with the entities of both")
    args = parser.parse_args()
    if not (args.kit / "lib" / "pdx_deform.py").is_file():
        sys.exit(f"{args.kit} has no lib/pdx_deform.py")
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(args.kit))
    from lib import pdx_deform as pdx
    args.out.mkdir(parents=True, exist_ok=True)
    unit = load(pdx, args.unit)
    if args.mount:
        mounted(pdx, unit, *args.mount)
    if args.air:
        unit.update(air=True, names={**MOVES, "idle": "Flight"})
    glb(pdx, unit, args.out / "model.glb")
    held = ""
    if args.air:
        air_pictures(pdx, unit, args.out, args.air, args.beside and (Path(args.beside[0]), float(args.beside[1])))
    else:
        pictures(pdx, unit, args.out)
        if len(unit["parts"]) > 1:
            hands(pdx, unit, args.out)
            held = shield(pdx, unit, args.out)
        held += loose(pdx, unit)
    print(f"{unit['stem']}: movements {', '.join(unit['moves'])}, model.glb {(args.out / 'model.glb').stat().st_size / 1e6:.1f} MB, finished.png, map.png{held}")


if __name__ == "__main__":
    main()

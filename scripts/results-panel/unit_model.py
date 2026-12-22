#!/usr/bin/env python3
"""Turn one finished 3D unit into what a results panel shows: the game's own model with its movements, and two pictures.

Run: scripts/py.sh scripts/results-panel/unit_model.py <unit folder> <out folder> --kit <the kit's .tools/3d_pipeline>
The unit folder holds <stem>.mesh, <stem>_diffuse.dds, <stem>_<movement>.anim and, if the unit carries something,
<stem>_weapon.mesh and <stem>_shield.mesh. Writes model.glb, finished.png and map.png. Needs numpy, scipy and Pillow.
"""
import argparse
import io
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

MOVES = {"idle": "Idle", "move": "Walk", "attack": "Attack", "defend": "Defend", "retreat": "Retreat", "death": "Death"}  # file ending: name on the page
MIRROR = np.diag([1.0, 1.0, -1.0, 1.0])  # the game's space is left-handed, glTF's is right-handed
SHADE = (0.31, 0.31, 0.305)  # of the shadow in the model to turn, before the viewer brightens it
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
    meshes = sorted(folder.glob("*.mesh"), key=lambda f: len(f.name))
    if not meshes:
        sys.exit(f"no .mesh in {folder}")
    stem = meshes[0].stem
    body, tris, uv = surface(pdx, meshes[0])
    unit = {"stem": stem, "body": body, "bind": np.linalg.inv(body.inverse_bind), "moves": {},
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
    for move in MOVES:
        file = folder / f"{stem}_{move}.anim"
        if file.is_file():
            anim = pdx.load_anim(file)
            unit["moves"][move] = (anim.fps, pdx.skinning_matrices(body, anim))
    if "idle" not in unit["moves"]:
        sys.exit(f"{stem}_idle.anim is missing")
    return unit


def extent(pdx, unit, move):
    """Where a movement takes place: its middle, its half height, and its half width seen from every 15 degrees of half a turn."""
    count = len(unit["moves"][move][1])
    points = np.vstack([p[0][::3] for f in range(0, count, max(1, count // 12)) for p in posed(pdx, unit, move, f)])
    low, high = points.min(0), points.max(0)
    middle = (low + high) / 2
    x, z = (points - middle)[:, [0, 2]].T
    wide = [np.abs(x * np.cos(a) - z * np.sin(a)).max() for a in np.radians(np.arange(0, 180, 15))]
    return [round(float(v), 3) for v in (*middle, (high[1] - low[1]) / 2, *wide)]


# ---- the model for the browser

def glb(pdx, unit, file):
    """One skinned glTF: every bone is a node of its own that carries its place in the world, so no hierarchy is needed."""
    from scipy.spatial.transform import Rotation
    blob, views, access = bytearray(), [], []

    def view(data, target=None):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), **({"target": target} if target else {})})
        blob.extend(data)
        return len(views) - 1

    def put(array, kind, code, target=None, limits=False):
        array = np.ascontiguousarray(array)
        entry = {"bufferView": view(array.tobytes(), target), "componentType": code, "count": len(array), "type": kind}
        if limits:
            flat = array.reshape(len(array), -1)
            entry.update(min=[float(x) for x in flat.min(0)], max=[float(x) for x in flat.max(0)])
        access.append(entry)
        return len(access) - 1

    images, materials, meshes = [], [], []

    def picture(image):
        out = io.BytesIO()
        image.convert("RGB").save(out, "JPEG", quality=88)
        images.append({"bufferView": view(out.getvalue()), "mimeType": "image/jpeg"})
        return len(images) - 1

    drawn = {}
    for part in unit["parts"]:
        key = id(part["tex"]) if part["bone"] is None else part["tex"].tobytes()[:4096] + bytes(str(part["tex"].size), "ascii")
        if key not in drawn:
            made = {"pbrMetallicRoughness": {"baseColorTexture": {"index": picture(part["tex"])}, "metallicFactor": 0, "roughnessFactor": 0.85}, "doubleSided": True}
            if part["normal"] is not None and part["normal"].size[0] > 64:
                n = np.asarray(part["normal"]).astype(float) / 127.5 - 1  # the game keeps x in green and y in alpha
                x, y = n[..., 1], n[..., 3]
                z = np.sqrt(np.clip(1 - x * x - y * y, 0, 1))
                made["normalTexture"] = {"index": picture(Image.fromarray(np.uint8(np.clip((np.stack([x, y, z], 2) + 1) * 127.5, 0, 255))))}
            materials.append(made)
            drawn[key] = len(materials) - 1
        mesh = part["mesh"]
        used, tris = np.unique(part["tris"], return_inverse=True)
        tris = tris.reshape(-1, 3)[:, [0, 2, 1]]
        norm = mesh.normals[used] * [1, 1, -1]
        norm = norm / np.maximum(np.linalg.norm(norm, axis=1, keepdims=True), 1e-9)
        norm[np.linalg.norm(norm, axis=1) < 0.5] = [0, 1, 0]
        at = {"POSITION": put((mesh.positions[used] * [1, 1, -1]).astype("<f4"), "VEC3", 5126, 34962, True),
              "NORMAL": put(norm.astype("<f4"), "VEC3", 5126, 34962), "TEXCOORD_0": put(part["uv"][used].astype("<f4"), "VEC2", 5126, 34962)}
        if part["bone"] is None:
            weights = mesh.weights[used]
            at["JOINTS_0"] = put(np.where(weights > 0, mesh.joints[used], 0).astype("<u2"), "VEC4", 5123, 34962)
            at["WEIGHTS_0"] = put(weights.astype("<f4"), "VEC4", 5126, 34962)
        meshes.append({"primitives": [{"attributes": at, "indices": put(tris.ravel().astype("<u4"), "SCALAR", 5125, 34963), "material": drawn[key]}]})

    body, bones = unit["body"], len(unit["body"].bones)
    world = {k: MIRROR @ (m @ unit["bind"]) @ MIRROR for k, (_, m) in unit["moves"].items()}

    def pieces(matrix):
        size = np.linalg.norm(matrix[..., :3, :3], axis=-2)
        quat = Rotation.from_matrix((matrix[..., :3, :3] / size[..., None, :]).reshape(-1, 3, 3)).as_quat().reshape(*matrix.shape[:-2], 4)
        return matrix[..., :3, 3], quat, size

    first = pieces(world["idle"][0])
    nodes = [{"name": body.bones[i].split(":")[-1], "translation": first[0][i].tolist(), "rotation": first[1][i].tolist(), "scale": first[2][i].tolist()} for i in range(bones)]
    nodes.append({"name": "Body", "mesh": 0, "skin": 0})
    for number, part in enumerate(unit["parts"][1:], 1):
        nodes.append({"name": part["mesh"].bones[0] if part["mesh"].bones else f"Part{number}", "mesh": number})
        nodes[part["bone"]].setdefault("children", []).append(len(nodes) - 1)
    # The shadow: the same figure once more, dark and pressed flat on the ground by its parent, so it follows every movement.
    materials.append({"pbrMetallicRoughness": {"baseColorFactor": [*SHADE, 1], "metallicFactor": 0, "roughnessFactor": 1}, "extensions": {"KHR_materials_unlit": {}}, "doubleSided": True})
    for mesh in meshes[:]:
        meshes.append({"primitives": [{**p, "material": len(materials) - 1} for p in mesh["primitives"]]})
    twin = len(nodes)
    for node in nodes[:bones]:
        nodes.append({**node, "name": node["name"] + " shadow", "children": []})
    nodes.append({"name": "Body shadow", "mesh": len(unit["parts"]), "skin": 1})
    for number, part in enumerate(unit["parts"][1:], 1):
        nodes.append({"name": f"Part {number} shadow", "mesh": len(unit["parts"]) + number})
        nodes[twin + part["bone"]]["children"].append(len(nodes) - 1)
    for node in nodes[twin:twin + bones]:
        if not node["children"]:
            del node["children"]
    nodes.append({"name": "Ground", "scale": [1, 0.001, 1], "translation": [0, -0.02, 0], "children": list(range(twin, twin + bones))})
    children = {c for n in nodes for c in n.get("children", [])}
    inverse = MIRROR @ body.inverse_bind @ MIRROR
    skin = {"joints": list(range(bones)), "inverseBindMatrices": put(inverse.transpose(0, 2, 1).astype("<f4"), "MAT4", 5126)}
    clips = []
    for move, (fps, _) in unit["moves"].items():
        place, turn, size = pieces(world[move])
        for f in range(1, len(turn)):  # the shorter way round between two frames
            turn[f] *= np.where((turn[f] * turn[f - 1]).sum(-1, keepdims=True) < 0, -1, 1)
        time = put((np.arange(len(place)) / fps).astype("<f4"), "SCALAR", 5126, None, True)
        clip = {"name": MOVES[move], "samplers": [], "channels": []}
        for bone in range(bones):
            tracks = [("translation", place, "VEC3"), ("rotation", turn, "VEC4")] + ([("scale", size, "VEC3")] if np.ptp(size[:, bone]) > 1e-3 else [])
            for path, values, kind in tracks:
                clip["samplers"].append({"input": time, "output": put(values[:, bone].astype("<f4"), kind, 5126)})
                clip["channels"] += [{"sampler": len(clip["samplers"]) - 1, "target": {"node": n, "path": path}} for n in (bone, twin + bone)]
        clips.append(clip)
    frames = {MOVES[move]: extent(pdx, unit, move) for move in unit["moves"]}
    doc = {"asset": {"version": "2.0", "extras": {"frames": frames}}, "scene": 0, "scenes": [{"nodes": [i for i in range(len(nodes)) if i not in children]}], "nodes": nodes,
           "meshes": meshes, "skins": [skin, {**skin, "joints": list(range(twin, twin + bones))}], "extensionsUsed": ["KHR_materials_unlit"], "animations": clips, "materials": materials, "images": images,
           "textures": [{"source": i} for i in range(len(images))], "accessors": access, "bufferViews": views, "buffers": [{"byteLength": len(blob)}]}
    head = json.dumps(doc, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    blob.extend(b"\0" * (-len(blob) % 4))
    file.write_bytes(struct.pack("<III", 0x46546C67, 2, 28 + len(head) + len(blob)) + struct.pack("<II", len(head), 0x4E4F534A) + head
                     + struct.pack("<II", len(blob), 0x004E4942) + bytes(blob))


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


def draw(parts, wide, high, scale, turn=-0.5, tilt=0.1, back=BACKDROP, shadow=True, centre=None, floor=0.945):
    """A lit picture with every pixel read from the texture, drawn at twice the size and made smaller."""
    w, h, k = wide * 2, high * 2, scale * 2
    c, s, ct, st = np.cos(turn), np.sin(turn), np.cos(tilt), np.sin(tilt)
    view = np.array([[1, 0, 0], [0, ct, -st], [0, st, ct]]) @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
    colour, depth, hit = np.zeros((h, w, 3)), np.full((h, w), -np.inf), np.zeros((h, w), bool)
    low = min(p[0][:, 1].min() for p in parts)
    turned = [(p[0] - [0, low, 0]) @ view.T for p in parts]
    if centre is None:
        centre = (min(t[:, 0].min() for t in turned) + max(t[:, 0].max() for t in turned)) / 2
    base = h * floor
    key, fill = np.array([-0.45, 0.6, 0.66]), np.array([0.75, 0.15, 0.6])
    for (_, normals, tris, uv, tex), points in zip(parts, turned):
        xy = np.stack([w / 2 + (points[:, 0] - centre) * k, base - points[:, 1] * k], 1)
        n = normals @ view.T
        n = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
        th, tw = tex.shape[:2]
        for t in tris:
            a, b, d = xy[t]
            area = (b[0] - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (b[1] - a[1])
            if abs(area) < 1e-9:
                continue
            x0, y0 = np.maximum(np.floor(np.minimum(np.minimum(a, b), d)).astype(int), 0)
            x1, y1 = np.ceil(np.maximum(np.maximum(a, b), d)).astype(int) + 1
            x1, y1 = min(x1, w), min(y1, h)
            if x0 >= x1 or y0 >= y1:
                continue
            gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
            wb = ((gx - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (gy - a[1])) / area
            wd = ((b[0] - a[0]) * (gy - a[1]) - (gx - a[0]) * (b[1] - a[1])) / area
            wa = 1 - wb - wd
            z = wa * points[t[0], 2] + wb * points[t[1], 2] + wd * points[t[2], 2]
            inside = (wa >= -1e-6) & (wb >= -1e-6) & (wd >= -1e-6) & (z > depth[y0:y1, x0:x1])
            if not inside.any():
                continue
            part = np.stack([wa[inside], wb[inside], wd[inside]], 1)
            place, normal = part @ uv[t], part @ n[t]
            normal *= np.where(normal[:, 2:] < 0, -1, 1)
            fx, fy = (place[:, 0] % 1) * tw - 0.5, (place[:, 1] % 1) * th - 0.5
            ix, iy = np.floor(fx).astype(int), np.floor(fy).astype(int)
            rx, ry = (fx - ix)[:, None], (fy - iy)[:, None]
            texel = ((tex[iy % th, ix % tw] * (1 - rx) + tex[iy % th, (ix + 1) % tw] * rx) * (1 - ry)
                     + (tex[(iy + 1) % th, ix % tw] * (1 - rx) + tex[(iy + 1) % th, (ix + 1) % tw] * rx) * ry)
            light = 0.62 + 0.62 * np.clip(normal @ key, 0, 1) + 0.2 * np.clip(normal @ fill, 0, 1)
            colour[y0:y1, x0:x1][inside] = 255 * (texel / 255) ** 0.8 * light[:, None]
            depth[y0:y1, x0:x1][inside] = z[inside]
            hit[y0:y1, x0:x1][inside] = True
    paper = np.ones((h, w, 3)) * np.array(back, float)
    if shadow:
        dark = np.zeros((h, w), np.uint8)
        for points in turned:  # each point dropped on the ground
            flat = np.linalg.solve(view, points.T).T * [1, 0, 1] @ view.T
            x, y = (w / 2 + (flat[:, 0] - centre) * k).astype(int), (base - flat[:, 1] * k).astype(int)
            ok = (x >= 0) & (x < w) & (y >= 0) & (y < h)
            dark[y[ok], x[ok]] = 255
        soft = Image.fromarray(dark).filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(max(2, k * 0.12)))
        paper *= 1 - 0.38 * (np.asarray(soft).astype(float) / 255)[..., None]
    out = np.where(hit[..., None], colour, paper)
    return Image.fromarray(np.uint8(np.clip(out, 0, 255))).resize((wide, high), Image.LANCZOS)


def pictures(pdx, unit, out):
    stand = posed(pdx, unit, "idle", 0)
    points = np.vstack([p[0] for p in stand])
    tall = np.ptp(points[:, 1])
    high, scale = 1500, 1500 * 0.86 / (tall * 1.05)
    wide = int(np.clip(np.ptp(points[:, 0]) * scale * 1.25, 1000, 1500))
    draw(stand, wide, high, scale).save(out / "finished.png")
    # map size: the body about 52 pixels tall, saved at twice that for sharp screens
    body = np.ptp(posed(pdx, unit, "idle", 0)[0][0][:, 1])
    shots = [("idle", 0.0), ("move", 0.25), ("attack", 0.5)]
    strip = Image.new("RGB", (700, 200), GROUND)
    for i, (move, at) in enumerate(s for s in shots if s[0] in unit["moves"]):
        frames = len(unit["moves"][move][1])
        strip.paste(draw(posed(pdx, unit, move, int(at * (frames - 1))), 233, 200, 104 / body, turn=-0.6, tilt=0.35, back=GROUND, floor=0.78), (i * 233, 0))
    strip.save(out / "map.png")


def main():
    parser = argparse.ArgumentParser(description="Make the model and the pictures of a finished unit for a results panel.")
    parser.add_argument("unit", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--kit", type=Path, required=True, help="the .tools/3d_pipeline folder of the modding kit, which reads the game's files")
    args = parser.parse_args()
    if not (args.kit / "lib" / "pdx_deform.py").is_file():
        sys.exit(f"{args.kit} has no lib/pdx_deform.py")
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(args.kit))
    from lib import pdx_deform as pdx
    args.out.mkdir(parents=True, exist_ok=True)
    unit = load(pdx, args.unit)
    glb(pdx, unit, args.out / "model.glb")
    pictures(pdx, unit, args.out)
    print(f"{unit['stem']}: movements {', '.join(unit['moves'])}, model.glb {(args.out / 'model.glb').stat().st_size / 1e6:.1f} MB, finished.png, map.png")


if __name__ == "__main__":
    main()

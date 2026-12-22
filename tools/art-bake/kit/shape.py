"""Builds models out of simple pieces, and writes them as glTF that shares its textures.

Units are meters, y is up, and a model's front faces +z. Every piece gets softened edges and its own
place on its texture, so that no two boards match. Corners and undersides are darkened by casting
rays, because painted art carries its own soft shade.
"""
import json
import math
from pathlib import Path

import numpy as np

UP = np.array([0.0, 1.0, 0.0])
# The strongest tint a point can have.
BRIGHTEST = 1.6


def turned(yaw=0.0, pitch=0.0, roll=0.0):
    """A rotation: roll about z, then pitch about x, then yaw about y, in radians."""
    cy, sy, cx, sx, cz, sz = (f(a) for a in (yaw, pitch, roll) for f in (math.cos, math.sin))
    ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    rx = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    rz = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return ry @ rx @ rz


def noise(at, seed=0):
    """Smooth noise from -1 to 1 at each point of an (n, 3) array."""
    at = np.asarray(at, float) + seed * 17.31
    cell = np.floor(at).astype(np.int64)
    within = at - cell
    blend = within * within * (3 - 2 * within)

    def corner(dx, dy, dz):
        c = cell + (dx, dy, dz)
        h = (c[:, 0] * 374761393 + c[:, 1] * 668265263 + c[:, 2] * 2147483647 + seed * 1274126177)
        h = (h ^ (h >> 13)) * 1274126177 & 0xFFFFFFFF
        return ((h ^ (h >> 16)) & 0xFFFF) / 32767.5 - 1

    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                weight = 1
                for axis, d in enumerate((dx, dy, dz)):
                    weight = weight * (blend[:, axis] if d else 1 - blend[:, axis])
                out = out + weight * corner(dx, dy, dz)
    return out


class Shape:
    """A model under construction. Each material keeps its own triangles."""

    # How many meters one copy of each material's texture covers.
    TILE = {"planks": 1.6, "beam": 1.8, "thatch": 2.4, "daub": 3.0, "rubble": 2.2, "endgrain": 1.0,
            "sackcloth": 1.2, "iron": 1.0, "soil": 3.0, "bark": 3.0, "canvas": 2.0}

    def __init__(self, seed=1, cells=0.9):
        # How big a face can get before it's split up for shading.
        self.cells = cells
        self.random = np.random.default_rng(seed)
        self.seed = seed
        self.parts = {}

    def between(self, low, high):
        return float(self.random.uniform(low, high))

    # Pieces

    def add(self, material, points, normals, uvs, triangles, tint=1.0):
        points, normals = np.asarray(points, float), np.asarray(normals, float)
        tint = np.broadcast_to(np.asarray(tint, float), (len(points), 3)) if np.ndim(tint) else np.full((len(points), 3), float(tint))
        triangles = np.asarray(triangles, int).reshape(-1, 3)
        # Turn every triangle to face the way its normals do.
        a, b, c = (points[triangles[:, i]] for i in range(3))
        flipped = np.einsum("ij,ij->i", np.cross(b - a, c - a), normals[triangles].mean(1)) < 0
        triangles = triangles.copy()
        triangles[flipped] = triangles[flipped][:, ::-1]
        self.parts.setdefault(material, []).append([points, normals, np.asarray(uvs, float), triangles, tint])

    def quad(self, material, corners, normal, tint=1.0, grain=None, cells=None):
        """A flat four-sided face, split up so that shading has points to land on."""
        corners = [np.asarray(c, float) for c in corners]
        normal = np.asarray(normal, float) / np.linalg.norm(normal)
        across, along = corners[1] - corners[0], corners[3] - corners[0]
        cells = cells or self.cells
        nu = max(1, math.ceil(np.linalg.norm(across) / cells))
        nv = max(1, math.ceil(np.linalg.norm(along) / cells))
        u, v = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing="ij")
        u, v = u.ravel()[:, None], v.ravel()[:, None]
        points = (1 - u) * (1 - v) * corners[0] + u * (1 - v) * corners[1] + u * v * corners[2] + (1 - u) * v * corners[3]
        grain = along if grain is None else np.asarray(grain, float)
        grain = grain - normal * grain.dot(normal)
        grain = grain / max(np.linalg.norm(grain), 1e-9)
        side = np.cross(grain, normal)
        tile = self.TILE.get(material, 1.0)
        shift = self.random.uniform(0, 1, 2)
        uvs = np.stack([points @ side, -(points @ grain)], 1) / tile + shift
        index = lambda i, j: i * (nv + 1) + j
        triangles = [t for i in range(nu) for j in range(nv) for t in
                     ((index(i, j), index(i + 1, j), index(i + 1, j + 1)), (index(i, j), index(i + 1, j + 1), index(i, j + 1)))]
        self.add(material, points, np.tile(normal, (len(points), 1)), uvs, triangles, tint)

    def box(self, material, size, at, turn=None, bevel=0.015, tint=None, grain=None, ends=None, hide=""):
        """A block with softened edges. Grain runs along its longest side unless `grain` names an axis.

        `ends` is the material for the two ends of the grain. `hide` leaves out faces nobody sees,
        named by axis and sign, as in "-y".
        """
        half = np.asarray(size, float) / 2
        at = np.asarray(at, float)
        turn = np.eye(3) if turn is None else turn
        tint = self.between(0.82, 1.12) if tint is None else tint
        axis = "xyz".index(grain) if grain else int(np.argmax(half))
        bevel = min(bevel, half.min() * 0.6)
        inner = half - bevel
        place = lambda p: turn @ np.asarray(p) + at
        along = turn[:, axis]
        for a in range(3):
            for sign in (1, -1):
                if ("+" if sign > 0 else "-") + "xyz"[a] in hide:
                    continue
                b, c = (a + 1) % 3, (a + 2) % 3
                corners = []
                for sb, sc in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    p = np.zeros(3)
                    p[a], p[b], p[c] = sign * half[a], sb * inner[b], sc * inner[c]
                    corners.append(place(p))
                end = a == axis
                self.quad(ends if end and ends else material, corners, turn[:, a] * sign, tint,
                          grain=turn[:, b] if end else along)
        if bevel <= 0:
            return
        for a in range(3):
            b, c = (a + 1) % 3, (a + 2) % 3
            for sb in (1, -1):
                for sc in (1, -1):
                    corners = []
                    for sa, on_b in ((-1, True), (1, True), (1, False), (-1, False)):
                        p = np.zeros(3)
                        p[a] = sa * inner[a]
                        p[b] = sb * (half[b] if on_b else inner[b])
                        p[c] = sc * (inner[c] if on_b else half[c])
                        corners.append(place(p))
                    # Worn edges catch the light.
                    self.quad(material, corners, turn[:, b] * sb + turn[:, c] * sc, tint * 1.18, grain=along)

    def beam(self, start, end, thick, deep=None, material="beam", ends="endgrain", twist=0.0, **more):
        """A length of timber between two points."""
        start, end = np.asarray(start, float), np.asarray(end, float)
        way = end - start
        length = np.linalg.norm(way)
        way = way / length
        side = np.cross(UP, way) if abs(way[1]) < 0.99 else np.array([1.0, 0, 0])
        side = side / np.linalg.norm(side)
        up = np.cross(way, side)
        c, s = math.cos(twist), math.sin(twist)
        turn = np.stack([side * c + up * s, up * c - side * s, way], 1)
        self.box(material, (thick, deep or thick, length), (start + end) / 2, turn, ends=ends, grain="z", **more)

    def round(self, material, path, radii, sides=9, tint=None, cap=None, rough=0.0, start_cap=True, end_cap=True, squash=1.0):
        """A tube through a path of points, for logs, posts, trunks, and branches."""
        path = np.asarray(path, float)
        radii = np.broadcast_to(np.asarray(radii, float), (len(path),))
        tint = self.between(0.85, 1.1) if tint is None else tint
        ways = np.gradient(path, axis=0)
        ways /= np.linalg.norm(ways, axis=1)[:, None]
        side = np.cross(ways[0], UP)
        if np.linalg.norm(side) < 1e-3:
            side = np.array([1.0, 0, 0])
        angles = np.linspace(0, 2 * math.pi, sides + 1)
        rings, outs = [], []
        run, covered, tile = 0.0, [], self.TILE.get(material, 1.0)
        for i, (at, way, radius) in enumerate(zip(path, ways, radii)):
            side = side - way * side.dot(way)
            side /= np.linalg.norm(side)
            up = np.cross(way, side)
            out = np.cos(angles)[:, None] * side + np.sin(angles)[:, None] * up * squash
            bump = 1 + rough * noise(at + out * radius * 1.0 / max(radius, 0.05) * 0.8, self.seed)[:, None]
            bump[-1] = bump[0]
            rings.append(at + out * radius * bump)
            outs.append(out)
            run += np.linalg.norm(at - path[i - 1]) if i else 0
            covered.append(run)
        across = max(1, round(2 * math.pi * radii.mean() / tile))
        points, normals = np.concatenate(rings), np.concatenate(outs)
        normals /= np.linalg.norm(normals, axis=1)[:, None]
        shift = self.random.uniform(0, 1, 2)
        uvs = np.array([(a / (2 * math.pi) * across, -c / tile) for c in covered for a in angles]) + shift
        n = sides + 1
        triangles = [t for i in range(len(path) - 1) for j in range(sides) for t in
                     ((i * n + j, i * n + j + 1, (i + 1) * n + j + 1), (i * n + j, (i + 1) * n + j + 1, (i + 1) * n + j))]
        self.add(material, points, normals, uvs, triangles, tint)
        for ring, way, wanted in ((0, -ways[0], start_cap), (-1, ways[-1], end_cap)):
            if cap and wanted:
                edge, middle = rings[ring][:-1], path[ring]
                spread = edge - middle
                flat = np.stack([np.cos(angles[:-1]), np.sin(angles[:-1])], 1) * 0.47 + 0.5
                self.add(cap, np.vstack([middle, edge]), np.tile(way, (sides + 1, 1)), np.vstack([[0.5, 0.5], flat]),
                         [(0, k + 1, (k + 1) % sides + 1) for k in range(sides)], tint)
                del spread

    def blob(self, material, at, size, rough=0.15, tint=None, turn=None, detail=(10, 7), shape=None, wobble=1.5):
        """A lumpy ball, for stones, sacks, and hay."""
        tint = self.between(0.85, 1.1) if tint is None else tint
        turn = np.eye(3) if turn is None else turn
        around, up = detail
        points, uvs = [], []
        for j in range(up + 1):
            polar = math.pi * j / up
            for i in range(around + 1):
                a = 2 * math.pi * i / around
                points.append((math.sin(polar) * math.cos(a), math.cos(polar), math.sin(polar) * math.sin(a)))
                uvs.append((i / around * 2, j / up))
        ball = np.array(points)
        if shape:
            ball = shape(ball)
        ball = ball * (1 + rough * noise(ball * wobble + 1e-6, self.seed + int(self.random.integers(99))))[:, None]
        n = around + 1
        triangles = [t for j in range(up) for i in range(around) for t in
                     ((j * n + i, j * n + i + 1, (j + 1) * n + i + 1), (j * n + i, (j + 1) * n + i + 1, (j + 1) * n + i))]
        points = (ball * np.asarray(size)) @ turn.T + np.asarray(at)
        normals = smooth(points, np.array(triangles), (ball / np.asarray(size)) @ turn.T)
        self.add(material, points, normals, np.array(uvs) * np.mean(size) * 2 / self.TILE.get(material, 1.0) + self.random.uniform(0, 1, 2), triangles, tint)

    def sheet(self, material, grid, tint=1.0, thick=0.0, face=None):
        """A surface through an (n, m, 3) grid of points, with smooth normals. Cloth, thatch, and earth.

        It faces up, or out if it closes on itself, unless `face` says which way."""
        grid = np.asarray(grid, float)
        n, m, _ = grid.shape
        points = grid.reshape(-1, 3)
        index = lambda i, j: i * m + j
        triangles = np.array([t for i in range(n - 1) for j in range(m - 1) for t in
                              ((index(i, j), index(i + 1, j), index(i + 1, j + 1)), (index(i, j), index(i + 1, j + 1), index(i, j + 1)))])
        way = np.cross(grid[-1, 0] - grid[0, 0], grid[0, -1] - grid[0, 0])
        way = way if way[1] >= 0 else -way
        towards = np.tile(way, (len(points), 1))
        if face is not None:
            towards = np.tile(np.asarray(face, float), (len(points), 1))
        elif np.allclose(grid[0], grid[-1]):
            # It closes on itself, so it faces out from its middle.
            towards = (grid - grid[:-1].mean(0, keepdims=True)).reshape(-1, 3)
        normals = smooth(points, triangles, towards)
        tile = self.TILE.get(material, 1.0)
        u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(grid[:, m // 2], axis=0), axis=1))]) / tile
        v = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(grid[n // 2], axis=0), axis=1))]) / tile
        uvs = np.stack(np.meshgrid(u, v, indexing="ij"), -1).reshape(-1, 2) + self.random.uniform(0, 1, 2)
        self.add(material, points, normals, uvs, triangles, tint)
        if thick:
            self.add(material, points - normals * thick, -normals, uvs, triangles, np.asarray(tint) * 0.6)
            rim = [index(i, 0) for i in range(n)] + [index(n - 1, j) for j in range(1, m)] + \
                  [index(i, m - 1) for i in range(n - 2, -1, -1)] + [index(0, j) for j in range(m - 2, 0, -1)]
            middle = points.mean(0)
            for a, b in zip(rim, rim[1:] + rim[:1]):
                out = (points[a] + points[b]) / 2 - middle
                out -= normals[a] * out.dot(normals[a])
                self.add(material, [points[a], points[b], points[b] - normals[b] * thick, points[a] - normals[a] * thick],
                         np.tile(out / max(np.linalg.norm(out), 1e-9), (4, 1)),
                         [uvs[a], uvs[b], uvs[b] + (0, thick / tile), uvs[a] + (0, thick / tile)], [(0, 1, 2), (0, 2, 3)],
                         0.85 * (tint if np.ndim(tint) == 0 else 1.0))

    # Whole-model steps

    def bend(self, change):
        """Moves every point, with `change` taking and giving an (n, 3) array."""
        for pieces in self.parts.values():
            for piece in pieces:
                piece[0] = change(piece[0])

    def place(self, other, at=(0, 0, 0), turn=None, scale=1.0):
        """Adds another shape to this one."""
        turn = np.eye(3) if turn is None else turn
        for material, pieces in other.parts.items():
            for points, normals, uvs, triangles, tint in pieces:
                self.parts.setdefault(material, []).append([(points * scale) @ turn.T + np.asarray(at, float), normals @ turn.T, uvs, triangles, tint])

    def shade(self, reach=2.5, rays=28, floor=True, strength=0.85):
        """Darkens each point by how much around it is blocked, and near the ground."""
        pieces = [p for group in self.parts.values() for p in group]
        points = np.concatenate([p[0] for p in pieces])
        normals = np.concatenate([p[1] for p in pieces])
        offsets = np.cumsum([0] + [len(p[0]) for p in pieces])
        corners = np.concatenate([p[0][p[3]] for p in pieces])
        keys = np.round(np.hstack([points * 50, normals * 4])).astype(np.int64)
        _, first, back = np.unique(keys, axis=0, return_index=True, return_inverse=True)
        open_share = clear_share(points[first], normals[first], corners, reach, rays, floor)
        open_share = open_share[back.ravel()]
        low = 0.72 + 0.28 * np.clip(points[:, 1] / 0.9, 0, 1) if floor else 1.0
        light = (1 - strength + strength * open_share) * low
        for piece, a, b in zip(pieces, offsets, offsets[1:]):
            piece[4] = np.asarray(piece[4]) * light[a:b, None]

    def triangle_count(self):
        return sum(len(p[3]) for group in self.parts.values() for p in group)

    def write(self, path, materials):
        """Writes a .gltf and .bin. `materials` gives each one's glTF settings."""
        path = Path(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        blob, views, accessors, primitives = b"", [], [], []
        used = sorted(self.parts)
        textures = sorted({materials[m]["texture"] for m in used if "texture" in materials[m]})

        def store(array, kind, component, target, bounds=False, normal=False):
            nonlocal blob
            data = array.tobytes()
            views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), "target": target})
            accessor = {"bufferView": len(views) - 1, "componentType": component, "count": len(array), "type": kind}
            if normal:
                accessor["normalized"] = True
            if bounds:
                accessor |= {"min": array.min(0).tolist(), "max": array.max(0).tolist()}
            accessors.append(accessor)
            blob += data + b"\0" * (-len(data) % 4)
            return len(accessors) - 1

        for index, material in enumerate(used):
            pieces = self.parts[material]
            shift = np.cumsum([0] + [len(p[0]) for p in pieces])
            join = lambda k: np.concatenate([p[k] for p in pieces])
            normals = join(1)
            normals = normals / np.maximum(np.linalg.norm(normals, axis=1), 1e-9)[:, None]
            # A byte each keeps files small. Highlights go past 1, so the material scales them back up.
            colors = np.round(np.clip(join(4) / BRIGHTEST, 0, 1) * 255)
            primitives.append({
                "attributes": {
                    "POSITION": store(join(0).astype("<f4"), "VEC3", 5126, 34962, True),
                    "NORMAL": store(normals.astype("<f4"), "VEC3", 5126, 34962),
                    "TEXCOORD_0": store(join(2).astype("<f4"), "VEC2", 5126, 34962),
                    "COLOR_0": store(np.hstack([colors, np.full((len(colors), 1), 255)]).astype("u1"), "VEC4", 5121, 34962, normal=True),
                },
                "indices": store(*packed(np.concatenate([p[3] + s for p, s in zip(pieces, shift)]).ravel()), 34963),
                "material": index,
            })

        def described(name):
            m = materials[name]
            out = {"name": name, "pbrMetallicRoughness": {"metallicFactor": 0.0, "roughnessFactor": m.get("rough", 1.0),
                                                       "baseColorFactor": [*(c * BRIGHTEST for c in m.get("color", (1, 1, 1))), 1.0]}}
            if "texture" in m:
                out["pbrMetallicRoughness"]["baseColorTexture"] = {"index": textures.index(m["texture"])}
            if "glow" in m:
                out["emissiveFactor"] = m["glow"]
            if m.get("cut"):
                out |= {"alphaMode": "MASK", "alphaCutoff": 0.5}
            if m.get("cut") or m.get("both_sides"):
                out["doubleSided"] = True
            return out

        gltf = {
            "asset": {"version": "2.0", "generator": "tools/art-bake/kit"},
            "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": path.stem}],
            "meshes": [{"primitives": primitives, "name": path.stem}],
            "materials": [described(m) for m in used],
            "accessors": accessors, "bufferViews": views,
            "buffers": [{"byteLength": len(blob), "uri": path.stem + ".bin"}],
        }
        if textures:
            gltf |= {"textures": [{"source": i, "sampler": 0} for i in range(len(textures))],
                     "images": [{"uri": t} for t in textures],
                     "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}]}
        path.with_suffix(".bin").write_bytes(blob)
        path.write_text(json.dumps(gltf, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")


def packed(indices):
    """Indices in the smallest type that holds them, with how glTF names it."""
    if indices.max() < 65535:
        return indices.astype("<u2"), "SCALAR", 5123
    return indices.astype("<u4"), "SCALAR", 5125


def smooth(points, triangles, towards):
    """Normals averaged over the triangles around each point, sharing points in the same place."""
    a, b, c = (points[triangles[:, i]] for i in range(3))
    faces = np.cross(b - a, c - a)
    wrong = np.einsum("ij,ij->i", faces, towards[triangles].mean(1)) < 0
    faces[wrong] *= -1
    _, back = np.unique(np.round(points * 2000).astype(np.int64), axis=0, return_inverse=True)
    back = back.ravel()
    total = np.zeros((back.max() + 1, 3))
    for i in range(3):
        np.add.at(total, back[triangles[:, i]], faces)
    normals = total[back]
    length = np.linalg.norm(normals, axis=1)[:, None]
    fallback = towards / np.maximum(np.linalg.norm(towards, axis=1), 1e-9)[:, None]
    return np.where(length > 1e-9, normals / np.maximum(length, 1e-9), fallback)


def clear_share(points, normals, corners, reach, rays, floor):
    """The share of rays from each point that travel `reach` without entering a filled cell."""
    low, high = corners.reshape(-1, 3).min(0), corners.reshape(-1, 3).max(0)
    cell = max(0.07, reach / 30, float((high - low).max()) / 260)
    low = low - cell * 3
    shape = np.ceil((high - low) / cell).astype(int) + 4
    filled = np.zeros(shape, bool)
    a, b, c = corners[:, 0], corners[:, 1], corners[:, 2]
    steps = np.ceil(np.maximum(np.linalg.norm(b - a, axis=1), np.linalg.norm(c - a, axis=1)) / cell * 1.2).astype(int) + 1
    for n in np.unique(steps):
        some = steps == n
        u, v = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1))
        keep = u + v <= 1.0001
        u, v = u[keep][None, :, None], v[keep][None, :, None]
        spots = a[some][:, None] * (1 - u - v) + b[some][:, None] * u + c[some][:, None] * v
        filled[tuple(((spots.reshape(-1, 3) - low) / cell).astype(int).T)] = True

    golden = math.pi * (3 - math.sqrt(5))
    k = np.arange(rays)
    height = np.sqrt((k + 0.5) / rays)
    flat = np.sqrt(1 - height ** 2)
    helper = np.where(np.abs(normals[:, 1:2]) < 0.9, [[0.0, 1, 0]], [[1.0, 0, 0]])
    side = np.cross(helper, normals)
    side /= np.maximum(np.linalg.norm(side, axis=1), 1e-9)[:, None]
    up = np.cross(normals, side)
    clear = np.zeros(len(points))
    travel = np.geomspace(cell * 1.9, reach, 16)
    for x, y, z in zip(np.cos(k * golden) * flat, np.sin(k * golden) * flat, height):
        way = side * x + up * y + normals * z
        hit = np.zeros(len(points), bool)
        for far in travel:
            at = ((points + normals * cell * 0.6 + way * far - low) / cell).astype(int)
            inside = ((at >= 0) & (at < shape)).all(1)
            at = np.where(inside[:, None], at, 0)
            hit |= inside & filled[at[:, 0], at[:, 1], at[:, 2]]
        falls = floor & (points[:, 1] + way[:, 1] * reach < 0) & ~hit
        clear += np.where(hit, 0.0, np.where(falls, 0.45, 1.0))
    return clear / rays

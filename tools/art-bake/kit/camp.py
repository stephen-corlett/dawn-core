"""What the timber gangs left on the fells: stumps, trunks, log stacks, and an empty camp."""
import math

import numpy as np

from farm import _earth, _sack, _wheel
from shape import Shape, noise, turned

MODELS = ("oak_stump stump_small stump_split cut_trunk log_stack log_stack_rotten brushwood bramble_a bramble_b chips tent lean_to campfire "
          "crane sawpit log_wagon furrow scrape").split()


def _stump(seed, r, tall, sides=16, roots=7, tilt=0.06, tint=0.95):
    s = Shape(seed)
    flares = [s.between(0, 2 * math.pi) for _ in range(roots)]
    angles = np.linspace(0, 2 * math.pi, sides + 1)
    levels = [(-0.35, 1.55), (0.0, 1.32), (0.22, 1.1), (0.55, 1.0), (1.0, 0.97)]
    grid = np.zeros((sides + 1, len(levels), 3))
    for i, a in enumerate(angles):
        root = sum(max(0, math.cos(a - f)) ** 10 for f in flares)
        for j, (h, grow) in enumerate(levels):
            wide = r * (1 + (grow - 1) * (0.45 + 1.1 * root)) * (1 + 0.05 * math.sin(a * 5 + seed) + 0.04 * math.sin(a * 9))
            y = h * tall if h > 0 else h * tall * 1.0
            if h == 1.0:
                y += math.cos(a) * r * tilt
            grid[i, j] = (math.cos(a) * wide, y, math.sin(a) * wide)
    s.sheet("old_bark", grid, tint)
    top = grid[:-1, -1]
    middle = np.array([0, tall + 0.0, 0])
    flat = np.stack([np.cos(angles[:-1]), np.sin(angles[:-1])], 1)
    points, uvs, triangles = [middle], [[0.5, 0.5]], []
    for share in (0.55, 1.0):
        points += list(middle + (top - middle) * share)
        uvs += list(flat * 0.48 * share + 0.5)
    for k in range(sides):
        n = (k + 1) % sides
        triangles += [(0, 1 + k, 1 + n), (1 + k, 1 + sides + k, 1 + sides + n), (1 + k, 1 + sides + n, 1 + n)]
    s.add("old_cut", points, np.tile((0, 1, 0), (len(points), 1)), uvs, triangles, 1.05)
    return s


def oak_stump():
    s = _stump(201, 0.82, 0.95, sides=20, roots=8)
    # The hinge the trunk tore away from, and the wedge they drove.
    for k in range(9):
        x = -0.55 + k * 0.13
        s.beam((x, 0.9, -0.42 + 0.05 * math.sin(k)), (x + s.between(-0.03, 0.03), 0.98 + s.between(0.05, 0.3), -0.46), 0.07, 0.03, material="old_cut", tint=1.15, ends="old_cut")
    s.beam((0.3, 0.98, 0.35), (0.38, 1.08, 0.55), 0.09, 0.05, material="iron", ends="iron")
    return s


def stump_small():
    return _stump(202, 0.36, 0.5, sides=12, roots=5, tint=0.85)


def stump_split():
    s = _stump(203, 0.5, 0.42, sides=14, roots=6, tilt=0.2, tint=0.8)
    for k in range(5):
        s.beam((0.1 + k * 0.05, 0.38, -0.2 + k * 0.08), (0.16 + k * 0.05, s.between(0.6, 0.95), -0.2 + k * 0.08), 0.06, 0.03, material="old_cut", ends="old_cut")
    return s


def _log(s, a, b, r, tint=None, cap="old_cut", sides=11):
    a, b = np.asarray(a, float), np.asarray(b, float)
    path = [a + (b - a) * t for t in np.linspace(0, 1, 5)]
    s.round("old_bark", path, np.linspace(r * 1.06, r * 0.92, 5), sides=sides, cap=cap, rough=0.05, tint=tint)


def cut_trunk():
    s = Shape(204)
    path = [(x, 0.46 + 0.05 * math.sin(x), 0.12 * math.sin(x * 0.6)) for x in np.linspace(-5, 5, 9)]
    s.round("old_bark", path, np.linspace(0.54, 0.4, 9), sides=14, cap="old_cut", rough=0.06)
    for x, a, long, r in ((-1.5, 0.9, 0.7, 0.14), (1.0, 2.0, 0.9, 0.16), (2.6, 0.5, 0.6, 0.12), (4.0, 1.4, 0.75, 0.13)):
        out = np.array([0.35, math.sin(a), math.cos(a)])
        s.round("old_bark", [np.array([x, 0.5, 0]) + out * 0.35, np.array([x, 0.5, 0]) + out * (0.4 + long)], [r * 1.2, r], sides=8, cap="old_cut")
    return s


def _stack(seed, rows, long=6.0, r=0.36, tint=1.0, gone=0.0):
    s = Shape(seed)
    for row in range(rows):
        count = rows + 1 - row
        for k in range(count):
            if s.random.random() < gone:
                continue
            z = (k - (count - 1) / 2) * r * 2.02
            slide = s.between(-0.35, 0.35)
            size = r * s.between(0.86, 1.02)
            _log(s, (-long / 2 + slide, r + row * r * 1.74, z), (long / 2 + slide, r + row * r * 1.74 + s.between(-0.02, 0.02), z), size, tint=tint * s.between(0.8, 1.05))
    for x in (-long * 0.3, long * 0.3):
        for side in (-1, 1):
            z = side * ((rows + 1) * r + 0.08)
            s.round("beam", [(x, -0.4, z), (x, 1.5, z + side * 0.08)], 0.08, sides=7, cap="endgrain")
    return s


def log_stack():
    return _stack(205, 4)


def log_stack_rotten():
    """Three years in the rain. It's slumped, and grass has taken the gaps."""
    s = _stack(206, 3, tint=0.7, gone=0.15)
    _log(s, (-2.2, 0.33, 2.4), (3.1, 0.3, 1.9), 0.33, tint=0.65), _log(s, (-2.9, 0.3, -2.3), (1.8, 0.3, -2.8), 0.3, tint=0.7)
    s.bend(lambda p: p + np.stack([0 * p[:, 0], -0.16 * np.clip(p[:, 1], 0, 2) * (1 + np.sin(p[:, 0] * 0.8)) * 0.5, 0 * p[:, 0]], 1))
    return s


def _twigs(s, at, count, long, r=0.03, up=0.35, spread=1.0, tint=0.9):
    for _ in range(count):
        a = s.between(0, 2 * math.pi)
        way = np.array([math.cos(a), s.between(0.0, up), math.sin(a)])
        start = np.asarray(at) + np.array([s.between(-spread, spread), s.between(0, 0.35), s.between(-spread, spread)]) * 0.6
        bend = np.array([s.between(-0.25, 0.25), s.between(0, 0.2), s.between(-0.25, 0.25)]) * long
        s.round("bark", [start - way * long / 2, start + bend * 0.4, start + way * long / 2 + bend * 0.2], [r, r * 0.8, r * 0.3], sides=4, tint=tint * s.between(0.8, 1.15))


def brushwood():
    s = Shape(207)
    _twigs(s, (0, 0.3, 0), 46, 2.0, 0.035, 0.45, 1.6), _twigs(s, (0, 0.2, 0), 26, 1.2, 0.02, 0.6, 2.2)
    return s


def _bramble(seed, size, arches):
    """Arching canes with leaves along them."""
    s = Shape(seed)
    for _ in range(arches):
        a, reach, high = s.between(0, 2 * math.pi), s.between(0.5, 1.0) * size, s.between(0.45, 0.95)
        root = np.array([s.between(-0.3, 0.3), 0, s.between(-0.3, 0.3)]) * size
        out = np.array([math.cos(a), 0, math.sin(a)])
        path = [root + out * reach * t + (0, high * math.sin(min(t * 1.15, 1) * math.pi * 0.94) , 0) for t in np.linspace(0, 1, 7)]
        s.round("bark", path, np.linspace(0.02, 0.008, 7), sides=4, tint=np.array([0.7, 0.5, 0.45]))
        for t in range(1, 7):
            for _ in range(2):
                at = path[t] + np.array([s.between(-0.12, 0.12), s.between(-0.08, 0.1), s.between(-0.12, 0.12)])
                wide = s.between(0.2, 0.34)
                turn = turned(s.between(0, 6.28), s.between(-0.5, 0.5), s.between(-0.4, 0.4))
                corners = [at + turn @ np.array([x, 0.06 * x * z, z]) * wide for x, z in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                normal = (at - root) * (1, 0.6, 1) + (0, 0.8, 0)
                shade = s.between(0.6, 1.1)
                s.add("bramble", corners, np.tile(normal, (4, 1)), [(0.14, 0.12), (0.86, 0.12), (0.86, 0.88), (0.14, 0.88)], [(0, 1, 2), (0, 2, 3)], shade)
    return s


def bramble_a():
    return _bramble(208, 1.5, 22)


def bramble_b():
    return _bramble(209, 0.95, 13)


def chips():
    """Bark and chips, trodden in around a felling."""
    s = Shape(210)
    for _ in range(70):
        a, r = s.between(0, 6.28), s.between(0, 1.0) ** 0.6 * 1.5
        x, z = math.cos(a) * r, math.sin(a) * r
        s.box("endgrain" if s.random.random() < 0.6 else "bark", (s.between(0.07, 0.2), 0.025, s.between(0.04, 0.1)), (x, 0.025, z), turned(s.between(0, 6), s.between(-0.2, 0.2)), bevel=0, tint=s.between(0.8, 1.15), hide="-y")
    return s


def tent():
    """A gang's ridge tent, gone slack."""
    s = Shape(211)
    long, half, tall = 3.6, 1.35, 2.0
    for side in (-1, 1):
        n, m = 11, 7
        grid = np.zeros((n, m, 3))
        for i in range(n):
            for j in range(m):
                u, v = i / (n - 1), j / (m - 1)
                slack = 0.13 * math.sin(u * math.pi) * math.sin(v * math.pi)
                grid[i, j] = ((u - 0.5) * long, tall * (1 - v) - 0.16 * math.sin(u * math.pi) * (1 - v) - slack + 0.05, side * (half * v ** 0.93 - slack * 0.5))
        s.sheet("canvas", grid, np.array([0.85, 0.8, 0.68]), 0.015)
    s.sheet("canvas", [[(-long / 2 + 0.02, tall * (1 - v), side * half * v * w) for v in np.linspace(0, 1, 5)] for side, w in ((-1, 1), (0, 0), (1, 1))], 0.7)
    for x in (-long / 2, long / 2):
        s.round("beam", [(x, 0, 0), (x, tall + 0.2, 0)], 0.045, sides=6, cap="endgrain")
        s.round("rope", [(x, tall, 0), (x + math.copysign(1.2, x), 0.03, 0)], 0.012, sides=4)
    s.round("beam", [(-long / 2, tall + 0.03, 0), (0, tall - 0.1, 0), (long / 2, tall + 0.03, 0)], 0.035, sides=5)
    for x in (-1.4, 0, 1.4):
        for side in (-1, 1):
            s.beam((x, 0.18, side * (half + 0.18)), (x, -0.1, side * (half + 0.05)), 0.04)
    _sack(s, (0.9, 0.18, 0.4), (0.42, 0.25, 0.3)), s.box("sackcloth", (1.9, 0.09, 0.7), (-0.3, 0.06, -0.45), tint=0.7)
    return s


def lean_to():
    s = Shape(212)
    for x in (-1.7, 1.7):
        s.round("beam", [(x, 0, 0.9), (x, 2.1, 0.9)], 0.07, sides=6, cap="endgrain"), s.round("beam", [(x, 2.0, 0.9), (x, 0.0, -1.5)], 0.06, sides=6)
    s.round("bark", [(-2.0, 2.08, 0.9), (2.0, 2.1, 0.9)], 0.07, sides=7, cap="endgrain")
    for i in range(23):
        x = -1.9 + i * 0.173
        s.round("bark", [(x, 2.2, 1.0), (x + s.between(-0.05, 0.05), 1.0, -0.4), (x + s.between(-0.1, 0.1), 0.0, -1.65)], s.between(0.07, 0.11), sides=6, tint=s.between(0.7, 1.0), cap="endgrain")
    s.blob("thatch", (0, 0.05, -0.2), (1.4, 0.16, 0.7), tint=np.array([1.2, 1.0, 0.7]))
    return s


def campfire():
    s = Shape(213)
    for k in range(11):
        a = k / 11 * 6.28
        s.blob("rubble", (math.cos(a) * 0.68, 0.08, math.sin(a) * 0.68), (s.between(0.14, 0.2), s.between(0.11, 0.16), s.between(0.13, 0.18)), detail=(8, 6))
    s.blob("ash", (0, 0.0, 0), (0.58, 0.07, 0.58))
    for k in range(6):
        a = k / 6 * 6.28 + 0.3
        s.round("bark", [(math.cos(a) * 0.55, 0.08, math.sin(a) * 0.55), (math.cos(a) * 0.05, 0.3, math.sin(a) * 0.05)], [0.07, 0.05], sides=6, tint=0.45, cap="ember")
    for _ in range(12):
        s.blob("ember", (s.between(-0.28, 0.28), 0.09, s.between(-0.28, 0.28)), (0.05, 0.04, 0.05), detail=(5, 4))
    for side in (-1, 1):
        s.round("beam", [(side * 0.95, 0, 0), (side * 0.95, 1.1, 0)], 0.035, sides=5)
    s.round("iron", [(-1.0, 1.08, 0), (1.0, 1.08, 0)], 0.018, sides=5), s.round("iron", [(0, 1.08, 0), (0, 0.85, 0)], 0.008, sides=4)
    s.round("iron", [(0, 0.86, 0), (0, 0.8, 0), (0, 0.62, 0), (0, 0.52, 0)], [0.17, 0.2, 0.2, 0.1], sides=11, cap="iron")
    for a, long in ((0.6, 1.6), (2.7, 1.5), (4.4, 1.7)):
        c, d = math.cos(a), math.sin(a)
        _log(s, (c * 2.0 - d * long / 2, 0.2, d * 2.0 + c * long / 2), (c * 2.0 + d * long / 2, 0.2, d * 2.0 - c * long / 2), 0.2, sides=9)
    return s


def crane():
    """Three spars and a tackle, for lifting trunks onto a wagon."""
    s = Shape(214)
    top = np.array([0, 7.4, 0])
    for a in (0.5, 2.6, 4.7):
        s.round("beam", [(math.cos(a) * 2.7, -0.2, math.sin(a) * 2.7), top + (math.cos(a + 3.14) * 0.25, 0.5, math.sin(a + 3.14) * 0.25)], [0.16, 0.11], sides=8, cap="endgrain", tint=1.1)
    s.round("rope", [top - (0, 0.15, 0), top + (0, 0.15, 0)], 0.24, sides=9), s.box("beam", (0.24, 0.42, 0.3), top - (0, 0.75, 0))
    for x in (-0.07, 0.07):
        s.round("rope", [top - (x, 0.3, 0), (x, 2.9, 0)], 0.022, sides=5)
    s.box("beam", (0.22, 0.36, 0.26), (0, 2.75, 0)), s.round("iron", [(0, 2.6, 0), (0, 2.35, 0), (0.12, 2.2, 0), (0.16, 2.38, 0)], 0.035, sides=6)
    s.round("rope", [top - (0, 0.8, 0.1), (1.6, 1.0, 2.2), (2.0, 0.4, 2.6)], 0.02, sides=5)
    s.round("beam", [(1.5, 0.75, 2.7), (2.6, 0.75, 2.4)], 0.13, sides=9, cap="endgrain")
    for x, z in ((1.55, 2.68), (2.55, 2.42)):
        s.beam((x, 0, z - 0.4), (x, 0.85, z), 0.1), s.beam((x, 0, z + 0.4), (x, 0.85, z), 0.1)
    return s


def sawpit():
    s = Shape(215)
    _earth(s, 6.6, 1.5, 0.35, 31)
    back = Shape(216)
    _earth(back, 6.4, 1.3, 0.3, 32)
    s.bend(lambda p: p + (0, 0, 1.6)), s.place(back, (0, 0, -1.6))
    s.quad("dark", [(-2.7, 0.03, -0.85), (2.7, 0.03, -0.85), (2.7, 0.03, 0.85), (-2.7, 0.03, 0.85)], (0, 1, 0))
    for x in (-2.0, 0.2, 2.1):
        s.beam((x, 0.42, -1.4), (x, 0.42, 1.4), 0.2, 0.18)
    _log(s, (-3.0, 0.85, 0.1), (2.7, 0.85, -0.05), 0.34)
    s.box("iron", (0.02, 1.9, 0.2), (0.9, 1.15, 0.02)), s.beam((0.9, 2.1, -0.35), (0.9, 2.1, 0.4), 0.05)
    for i in range(3):
        s.box("planks", (3.6, 0.05, 0.3), (0.3 + i * 0.1, 0.08 + i * 0.055, 2.55), turned(0.04 * i), tint=1.15)
    return s


def log_wagon():
    s = Shape(217)
    for z in (-1.9, 1.7):
        s.beam((-1.05, 0.62, z), (1.05, 0.62, z), 0.2), s.beam((-0.9, 0.95, z), (0.9, 0.95, z), 0.22)
        for side in (-1, 1):
            if (side, z) != (1, 1.7):
                _wheel(s, (side * 1.15, 0.62, z), 0.6)
            s.beam((side * 0.85, 0.9, z), (side * 0.98, 1.75, z), 0.1)
    s.beam((0, 0.72, -2.2), (0, 0.72, 2.1), 0.2, 0.22), s.beam((0, 0.6, 2.0), (0.4, 0.1, 5.0), 0.13)
    _wheel(s, (1.75, 0.1, 2.3), 0.6, lean=1.45)
    for x, y in ((-0.45, 1.42), (0.42, 1.4), (-0.02, 2.1)):
        z = -3.2 + s.between(-0.2, 0.2)
        _log(s, (x, y, z), (x, y, z + 6.4), 0.38)
    s.bend(lambda p: p @ turned(roll=-0.05).T)
    return s


def furrow():
    """Turned earth, thrown up both sides of a trench no pig should be big enough to dig."""
    s = Shape(218)
    for side in (-1, 1):
        ridge = Shape(219 + side)
        _earth(ridge, 8.0, 0.95, 0.42, 40 + side)
        s.place(ridge, (0, 0, side * 0.62))
    s.quad("soil", [(-3.7, 0.02, -0.4), (3.7, 0.02, -0.4), (3.7, 0.02, 0.4), (-3.7, 0.02, 0.4)], (0, 1, 0), 0.5)
    for _ in range(34):
        s.blob("soil", (s.between(-4, 4), s.between(0, 0.08), s.between(-1.5, 1.5)), np.array([1, 0.7, 1]) * s.between(0.05, 0.17), detail=(6, 5), tint=s.between(0.7, 1.1))
    _twigs(s, (0, 0.2, 0.5), 9, 0.8, 0.018, 0.9, 5.0)
    return s


def scrape():
    s = Shape(220)
    _earth(s, 7.0, 1.2, 0.07, 44, tint=0.8)
    for _ in range(22):
        s.blob("soil", (s.between(-3.5, 3.5), 0.03, s.between(-0.75, 0.75)), np.array([1, 0.6, 1]) * s.between(0.04, 0.1), detail=(6, 4))
    return s

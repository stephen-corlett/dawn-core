"""The marks that Oakhallow's enemies leave: where they live, what they've broken, and the signs that
people put up to warn or point the way. Each reads by its shape from where a player first sees it."""
import math

import numpy as np

from buildings import house
from camp import _log, _stump, _twigs
from farm import ROOF, _carve, _earth, _wheel
from oak import _crown_mark
from shape import Shape, turned

MODELS = ("den_mouth bones pelt_frame watchtower rag_banner barricade drowned_mill mire reed_man snarl woken_stump charred_stack "
          "troll_lair waypost board_town board_oak board_yard board_mill board_wolves board_gate").split()

BONE_TINT = np.array([1.0, 0.95, 0.85])


def _bone(s, a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    s.round("bone", [a, a + (b - a) * 0.12, (a + b) / 2, b - (b - a) * 0.12, b], [r * 1.7, r, r * 0.9, r, r * 1.6], sides=6, tint=BONE_TINT, cap="bone")


def _skull(s, at, size, turn=None):
    turn = np.eye(3) if turn is None else turn
    at = np.asarray(at, float)
    s.blob("bone", at, (size * 0.5, size * 0.42, size * 0.55), rough=0.06, turn=turn, detail=(9, 6))
    s.blob("bone", at + turn @ np.array([0, -size * 0.12, size * 0.62]), (size * 0.26, size * 0.2, size * 0.48), rough=0.05, turn=turn, detail=(8, 5))
    for side in (-1, 1):
        s.blob("dark", at + turn @ np.array([side * size * 0.24, size * 0.06, size * 0.42]), (size * 0.11, size * 0.1, size * 0.1), rough=0, turn=turn, detail=(6, 4))


def _rag(s, top, long, wide, seed, material="cloth_red"):
    """A torn strip of cloth hanging from `top`, blown a little to +x."""
    n, m = 12, 5
    grid = np.zeros((n, m, 3))
    for i in range(n):
        for j in range(m):
            u, v = i / (n - 1), j / (m - 1)
            torn = 0.18 * math.sin(j * 2.6 + seed) * u
            grid[i, j] = (top[0] + v * wide * (1 - 0.35 * u), top[1] - u * long + torn, top[2] + 0.16 * math.sin(u * 5 + v * 2 + seed) * (0.3 + u))
    s.sheet(material, grid, 1.0, 0.012, face=(0, 0, 1))


def den_mouth():
    """The black gap under a crag, trodden and littered, facing +z. The rocks round it are the nature kit's."""
    s = Shape(501)
    s.blob("dark", (0, 0.7, 0.0), (1.9, 1.9, 1.5), rough=0.1, detail=(12, 8))
    _earth(s, 6.0, 3.0, 0.12, 55, tint=0.8)
    for side in (-1, 1):
        _skull(s, (side * 2.2, 0.22, 2.6), 0.42, turned(side * 0.6))
        _bone(s, (side * 1.2, 0.06, 2.9), (side * 0.6, 0.06, 3.5), 0.04)
    return s


def bones():
    """What wolves leave of a sheep."""
    s = Shape(502)
    path = [(x, 0.16 + 0.05 * math.sin(x * 4), 0.08 * math.sin(x * 3)) for x in np.linspace(-0.6, 0.6, 7)]
    s.round("bone", path, 0.045, sides=6, tint=BONE_TINT)
    for k in range(6):
        x = -0.4 + k * 0.15
        for side in (-1, 1):
            s.round("bone", [(x, 0.17, 0), (x + 0.03, 0.42 - k * 0.02, side * 0.18), (x + 0.05, 0.26, side * 0.34), (x + 0.03, 0.06, side * 0.3)], [0.022, 0.02, 0.016, 0.008], sides=5, tint=BONE_TINT)
    _skull(s, (0.98, 0.14, 0.12), 0.3, turned(1.2))
    for a, b in (((-1.1, 0.05, 0.5), (-0.7, 0.05, 0.75)), ((0.3, 0.05, -0.8), (0.75, 0.05, -0.65)), ((-0.9, 0.05, -0.5), (-0.62, 0.05, -0.85))):
        _bone(s, a, b, 0.028)
    for _ in range(9):
        s.blob("wool", (s.between(-1.2, 1.2), 0.05, s.between(-0.9, 0.9)), (s.between(0.1, 0.24), 0.06, s.between(0.1, 0.2)), detail=(7, 4))
    return s


def pelt_frame():
    """A wolf's hide stretched on a frame, skull above. The shepherds' warning, and their boast."""
    s = Shape(503)
    for side in (-1, 1):
        s.round("bark", [(side * 0.95, -0.4, 0), (side * 0.9, 1.6, 0), (side * 0.8, 3.1, 0)], [0.09, 0.08, 0.06], sides=7, cap="endgrain")
    for y in (0.7, 2.75):
        s.round("bark", [(-1.15, y, 0.03), (1.15, y + 0.06, 0.03)], 0.055, sides=6, cap="endgrain")
    grid = np.zeros((13, 9, 3))
    for i in range(13):
        for j in range(9):
            u, v = i / 12, j / 8 * 2 - 1
            wide = 0.42 + 0.22 * math.cos(u * 2 * math.pi) ** 2 + 0.05 * math.sin(i * 2.3)
            grid[i, j] = (v * wide, 2.62 - 1.85 * u - 0.05 * v * v, 0.1 + 0.05 * math.sin(v * 2 + u * 4))
    s.sheet("pelt", grid, 1.0, 0.02, face=(0, 0, 1))
    for x, y in ((-0.62, 2.55), (0.62, 2.55), (-0.62, 0.85), (0.62, 0.85)):
        s.round("rope", [(x * 0.9, y, 0.1), (x * 1.4, y + math.copysign(0.12, y - 1.7), 0.03)], 0.014, sides=4)
    _skull(s, (0, 3.05, 0.08), 0.36)
    s.round("bark", [(0, 2.7, 0), (0, 3.0, 0)], 0.04, sides=6)
    return s


def watchtower():
    """Rough poles, a floor, and a rag for a flag. The deserters see who's coming, and are seen."""
    s = Shape(504)
    for x in (-1, 1):
        for z in (-1, 1):
            s.round("bark", [(x * 1.9, -0.6, z * 1.9), (x * 1.35, 6.4, z * 1.35), (x * 1.25, 9.0, z * 1.25)], [0.19, 0.15, 0.12], sides=8, cap="endgrain")
    for y in (2.2, 4.4):
        r = 1.9 - y * 0.086
        for a, b in (((-r, -r), (r, -r)), ((r, -r), (r, r)), ((r, r), (-r, r)), ((-r, r), (-r, -r))):
            s.round("bark", [(a[0], y - 1.0, a[1]), (b[0], y + 0.9, b[1])], 0.075, sides=5)
    for k in range(9):
        s.box("planks", (3.7, 0.07, 0.38), (s.between(-0.12, 0.12), 6.2, -1.6 + k * 0.4), tint=s.between(0.7, 1.05), grain="x")
    for y in (6.75, 7.25):
        for a, b in (((-1.4, -1.4), (1.4, -1.4)), ((1.4, -1.4), (1.4, 1.4)), ((-1.4, 1.4), (-1.4, -1.4))):
            s.round("beam", [(a[0], y, a[1]), (b[0], y + s.between(-0.08, 0.08), b[1])], 0.06, sides=5, cap="endgrain")
    s.sheet("canvas", [[(x, 8.95 - 0.22 * math.cos(x) * math.cos(z * 0.8) + 0.12 * z, z) for z in np.linspace(-1.7, 1.7, 7)] for x in np.linspace(-1.7, 1.7, 7)], np.array([0.8, 0.72, 0.6]), 0.02)
    for side in (-0.28, 0.28):
        s.round("beam", [(side, 0, 2.9), (side, 6.7, 1.45)], 0.055, sides=5)
    for k in range(14):
        t = (k + 0.6) / 14.5
        s.beam((-0.33, 6.7 * t, 2.9 - 1.45 * t), (0.33, 6.7 * t, 2.9 - 1.45 * t), 0.05)
    s.round("bark", [(-1.25, 8.6, -1.25), (-1.25, 12.0, -1.25)], [0.08, 0.05], sides=6)
    _rag(s, (-1.2, 11.9, -1.25), 2.3, 1.7, 3.0)
    return s


def rag_banner():
    """A deserter's mark: a red rag on a long pole. Red cloth means the road isn't yours."""
    s = Shape(505)
    s.round("bark", [(0, -0.5, 0), (0.04, 3.4, 0), (-0.04, 7.0, 0)], [0.1, 0.085, 0.05], sides=7, cap="endgrain")
    s.round("bark", [(-0.25, 6.7, 0), (1.35, 6.75, 0)], 0.04, sides=5)
    _rag(s, (0.02, 6.68, 0.03), 2.9, 1.25, 1.0)
    for k in range(5):
        a = k * 1.26
        s.blob("rubble", (math.cos(a) * 0.28, 0.08, math.sin(a) * 0.28), (0.2, 0.17, 0.2), detail=(8, 6))
    return s


def barricade():
    """A trunk on crossed stakes, sharpened towards +z."""
    s = Shape(506)
    _log(s, (-3.4, 1.0, 0), (3.5, 1.1, 0.05), 0.24)
    for k in range(8):
        x = -3.1 + k * 0.88
        s.round("bark", [(x, 0, -0.95), (x + 0.05, 1.15, 0.12), (x + 0.1, 2.0, 0.95), (x + 0.1, 2.35, 1.25)], [0.1, 0.09, 0.07, 0.01], sides=6)
        if k % 2:
            s.round("bark", [(x, 0, 0.9), (x, 1.7, -0.65)], 0.08, sides=6, cap="endgrain")
            s.round("rope", [(x - 0.12, 0.9, 0.2), (x, 1.32, 0.18), (x + 0.12, 0.9, -0.2)], 0.03, sides=4)
    _rag(s, (1.3, 1.95, 0.75), 0.9, 0.6, 2.0)
    return s


def drowned_mill():
    """The hamlets' mill, with its race silted up. The wheel has dropped off its axle and leans on +x."""
    s = Shape(507)
    s.place(house(6.6, 5.6, 3.6, 3.0, 508, doors=((0.8, 0),), windows=((-1.4, 0, 2.0), (0.4, 2, 2.0)), missing=0.34, plinth=1.5, sag=0.3))
    s.bend(lambda p: p + np.stack([0.05 * p[:, 1], -0.03 * p[:, 0], 0.025 * p[:, 1]], 1))
    wheel, n, r = Shape(509), 16, 3.3
    ring = [np.array([0, math.cos(k / n * 2 * math.pi), math.sin(k / n * 2 * math.pi)]) for k in range(n)]
    for k, (a, b) in enumerate(zip(ring, ring[1:] + ring[:1])):
        if k in (4, 5, 11):
            continue
        for x in (-0.5, 0.5):
            wheel.beam(a * r + (x, 0, 0), b * r + (x, 0, 0), 0.12, 0.26, tint=0.7)
        wheel.box("planks", (1.1, 0.07, 0.75), a * r, turned(pitch=k / n * 2 * math.pi), tint=0.6)
    for k in range(0, n, 2):
        if k != 4:
            for x in (-0.45, 0.45):
                wheel.beam((x, 0, 0), ring[k] * r + (x, 0, 0), 0.13, tint=0.7)
    wheel.round("beam", [(-0.9, 0, 0), (0.9, 0, 0)], 0.24, sides=10, cap="endgrain")
    s.place(wheel, (4.75, 2.85, 0.3), turned(roll=0.17))
    for k in range(4):
        s.beam((-6.5 + k * 1.5, 2.4 - 0.35 * k * (k > 1), -3.6), (-5.2 + k * 1.5, 2.3 - 0.3 * k * (k > 1), -3.6), 0.9, 0.08, material="planks", tint=0.7)
        s.beam((-6.0 + k * 1.5, -0.3, -3.6), (-6.0 + k * 1.5, 2.2 - 0.3 * k * (k > 1), -3.6), 0.16)
    return s


def mire():
    """A pool of black water, with reeds round it."""
    s = Shape(510)
    n = 28
    edge = [6.4 + 1.1 * math.sin(k / n * 12.566 + 1) + 0.7 * math.sin(k / n * 31.4) for k in range(n)]
    ring = lambda share, y: [(math.cos(k / n * 6.2832) * edge[k % n] * share, y, math.sin(k / n * 6.2832) * edge[k % n] * share) for k in range(n)]
    for low, high, material, y0, y1 in ((0.0, 0.5, "water", 0.1, 0.1), (0.5, 0.93, "water", 0.1, 0.1), (0.9, 1.08, "soil", 0.08, 0.17), (1.08, 1.3, "soil", 0.17, -0.12)):
        inner, outer = ring(low, y0), ring(high, y1)
        for k in range(n):
            j = (k + 1) % n
            points = [inner[k], outer[k], outer[j], inner[j]]
            s.add(material, points, np.tile((0, 1, 0), (4, 1)), [(p[0] / 3, p[2] / 3) for p in points], [(0, 1, 2), (0, 2, 3)], 0.55 if material == "soil" else 1.0)
    for _ in range(150):
        k = int(s.random.integers(n))
        share, tall = s.between(0.78, 1.16), s.between(0.8, 1.9)
        a = (k + s.between(0, 1)) / n * 6.2832
        x, z = math.cos(a) * edge[k] * share, math.sin(a) * edge[k] * share
        lean = np.array([s.between(-0.25, 0.25), 0, s.between(-0.25, 0.25)])
        s.round("reed", [(x, 0, z), np.array([x, tall * 0.6, z]) + lean * 0.4, np.array([x, tall, z]) + lean], [0.022, 0.018, 0.006], sides=3, tint=s.between(0.7, 1.2))
        if s.random.random() < 0.3:
            s.round("bark", [np.array([x, tall * 0.8, z]) + lean * 0.7, np.array([x, tall * 0.98, z]) + lean * 0.97], 0.045, sides=5, tint=0.8)
    return s


def reed_man():
    """Reeds and bones bound to a pole in the shape of someone wading. Boggarts put them up, and they
    face whoever comes."""
    s = Shape(511)
    s.round("bark", [(0, -0.6, 0), (0.1, 2.0, 0), (0, 4.3, 0)], [0.1, 0.09, 0.07], sides=6)
    bundle = lambda a, b, r, count: [s.round("reed", [np.asarray(a) + d, (np.asarray(a) + b) / 2 + d * 0.5 + (0, 0.05, 0), np.asarray(b) + d * 1.5], [0.03, 0.03, 0.01], sides=3, tint=s.between(0.7, 1.15))
                                     for d in s.random.uniform(-r, r, (count, 3))]
    bundle((0, 3.6, 0), (0, 1.5, 0.05), 0.24, 60), bundle((-0.1, 3.4, 0), (-1.55, 2.5, 0.55), 0.12, 26), bundle((0.1, 3.4, 0), (1.5, 3.0, 0.7), 0.12, 26)
    bundle((-0.15, 1.7, 0), (-0.4, 0.0, 0.2), 0.13, 22), bundle((0.15, 1.7, 0), (0.45, 0.0, -0.1), 0.13, 22)
    for y in (1.75, 2.6, 3.35):
        s.round("rope", [(math.cos(a) * 0.33, y, math.sin(a) * 0.33) for a in np.linspace(0, 6.2832, 11)], 0.035, sides=5)
    _skull(s, (0, 4.15, 0.1), 0.75)
    for side in (-1, 1):
        s.round("bone", [(side * 0.18, 4.4, 0), (side * 0.6, 4.85, -0.1), (side * 0.5, 5.4, 0.05)], [0.05, 0.035, 0.01], sides=5, tint=BONE_TINT)
        s.round("bone", [(side * 0.57, 4.8, -0.1), (side * 0.95, 5.05, 0.05)], [0.03, 0.008], sides=5, tint=BONE_TINT)
    return s


def snarl():
    """Roots of a hundred stumps, knotted into a crown with a way in on +z. Tools hang where they were
    taken."""
    s = Shape(512)
    s.TILE = dict(s.TILE, bark=2.6)
    for k in range(17):
        a = 0.42 + k / 16 * (2 * math.pi - 0.84) + math.pi / 2
        out, along = np.array([math.cos(a), 0, math.sin(a)]), np.array([-math.sin(a), 0, math.cos(a)])
        high, sway, r = s.between(6.0, 10.5), s.between(-2.4, 2.4), s.between(0.34, 0.62)
        path = [out * 8.2 - (0, 0.8, 0), out * 7.0 + (0, high * 0.3, 0) + along * sway * 0.3, out * 5.4 + (0, high * 0.7, 0) + along * sway, out * 2.9 + (0, high, 0) + along * sway * 1.5, out * 0.7 + (0, high * 0.88, 0) + along * sway * 1.2]
        s.round("old_bark", path, np.array([1.25, 1.0, 0.75, 0.45, 0.12]) * r, sides=8, rough=0.14, tint=s.between(0.65, 0.95))
        for t in (1, 2, 3):
            tip = path[t] + out * s.between(0.8, 1.8) + along * s.between(-1.6, 1.6) + (0, s.between(0.3, 1.7), 0)
            s.round("old_bark", [path[t], (path[t] + tip) / 2 + (0, 0.25, 0), tip], [r * 0.4, r * 0.22, 0.02], sides=5, tint=0.8)
    for k in range(9):
        a = 0.9 + k * 0.62 + math.pi / 2
        b, y = a + s.between(0.8, 1.5), s.between(1.2, 5.0)
        if math.sin((a + b) / 2) > 0.75 and y < 3.6:
            continue
        s.round("old_bark", [(math.cos(t) * 6.6, y + 1.3 * math.sin((t - a) * 3), math.sin(t) * 6.6) for t in np.linspace(a, b, 6)], [0.1, 0.2, 0.24, 0.22, 0.18, 0.05], sides=6, rough=0.1, tint=0.75)
    _wheel(s, (3.4, 3.7, 5.6), 0.55, lean=0.5)
    s.round("beam", [(-3.8, 2.2, 5.9), (-3.1, 4.0, 5.6)], 0.035, sides=5), s.box("iron", (0.34, 0.22, 0.03), (-3.05, 4.1, 5.6), turned(0.3, roll=0.4))
    _twigs(s, (0, 0.3, 0), 70, 2.4, 0.04, 0.5, 5.5, tint=0.8)
    return s


def woken_stump():
    """A stump that has pulled itself half out of the ground on its own roots."""
    s = _stump(513, 0.55, 0.9, sides=14, roots=6, tilt=0.3, tint=0.85)
    s.bend(lambda p: p @ turned(roll=0.22, pitch=0.12).T + (0, 0.75, 0))
    for k in range(7):
        a = k / 7 * 6.2832 + s.between(-0.2, 0.2)
        out = np.array([math.cos(a), 0, math.sin(a)])
        long = s.between(1.3, 2.1)
        s.round("old_bark", [out * 0.4 + (0, 0.85, 0), out * long * 0.62 + (0, s.between(1.0, 1.5), 0), out * long + (0, 0.35, 0), out * long * 1.15 - (0, 0.2, 0)], [0.17, 0.12, 0.08, 0.03], sides=6, rough=0.1, tint=0.8)
    for side in (-1, 1):
        s.round("old_bark", [(side * 0.3, 1.5, 0), (side * 0.55, 2.2, 0.1), (side * 0.4, 2.9, 0)], [0.09, 0.06, 0.015], sides=5, tint=0.85)
        s.round("old_bark", [(side * 0.53, 2.1, 0.08), (side * 1.0, 2.5, 0.25)], [0.05, 0.01], sides=5, tint=0.85)
        s.blob("dark", (side * 0.2, 1.32, 0.58), (0.08, 0.11, 0.07), rough=0, detail=(7, 5))
    _earth(s, 3.4, 2.4, 0.2, 57, tint=0.75)
    return s


def charred_stack():
    """Good oak, burnt out of spite, and still hot."""
    s = Shape(514)
    for row in range(3):
        for k in range(4 - row):
            z = (k - (3 - row) / 2) * 0.76
            slide = s.between(-0.5, 0.5)
            s.round("char", [(-2.8 + slide, 0.36 + row * 0.6, z), (0, 0.36 + row * 0.56, z), (2.7 + slide, 0.36 + row * 0.6, z)], [0.36, 0.3, 0.35], sides=9, cap="ember" if (row + k) % 3 == 0 else "char", rough=0.14, tint=1.0)
    for _ in range(26):
        s.blob("ember", (s.between(-2.4, 2.4), s.between(0.05, 0.5), s.between(-1.4, 1.4)), np.ones(3) * s.between(0.05, 0.13), detail=(5, 4))
    s.blob("ash", (0, 0, 0), (3.6, 0.1, 2.3), rough=0.2, detail=(16, 5))
    return s


def troll_lair():
    """Whole pines torn up and leaned together, roots in the air, with a black gap on +z. It hangs up what
    it has eaten: collars and bells."""
    s = Shape(515)
    s.TILE = dict(s.TILE, bark=2.6)
    for k in range(13):
        a = 0.5 + k / 12 * (2 * math.pi - 1.0) + math.pi / 2
        out = np.array([math.cos(a), 0, math.sin(a)])
        side = np.array([-out[2], 0, out[0]]) * s.between(-0.7, 0.7)
        long, r = s.between(9.5, 12.5), s.between(0.3, 0.46)
        way = np.array([0, 0.86, 0]) - out * 0.5
        start = out * 5.0 - (0, 0.5, 0)
        path = [start + way * long * t + side * t * 2 for t in (0, 0.35, 0.7, 1.0)]
        s.round("bark", path, np.array([0.8, 0.9, 1.05, 1.4]) * r, sides=8, rough=0.1, tint=s.between(0.65, 0.95))
        for _ in range(6):
            tip = path[-1] + np.array([s.between(-1.3, 1.3), s.between(-0.1, 1.2), s.between(-1.3, 1.3)])
            s.round("bark", [path[-1], (path[-1] + tip) / 2 + (0, 0.2, 0), tip], [r * 0.55, r * 0.25, 0.02], sides=5, tint=0.7)
    s.blob("dark", (0, 1.2, -0.4), (3.0, 3.6, 2.6), rough=0.05, detail=(12, 8))
    for k, (x, y, z) in enumerate(((-2.7, 3.2, 3.9), (-1.9, 4.6, 3.1), (1.8, 4.5, 3.2), (2.7, 3.0, 4.0), (3.4, 4.0, 3.0))):
        s.round("rope", [(x, y + 1.1, z - 0.5), (x, y, z)], 0.02, sides=4)
        s.round("bronze", [(x, y, z), (x, y - 0.08, z), (x, y - 0.3, z), (x, y - 0.4, z)], [0.08, 0.15, 0.2, 0.26], sides=10, cap="bronze", end_cap=False)
    for x, z, r in ((3.6, 5.4, 0.4), (-3.4, 5.6, -0.5), (0.9, 6.4, 1.4)):
        place = Shape(int(s.random.integers(1e6)))
        _skull(place, (0, 0.24, 0), 0.6), _bone(place, (-0.6, 0.07, -0.5), (0.5, 0.07, -0.7), 0.06), _bone(place, (-0.7, 0.06, 0.1), (-0.3, 0.06, 0.9), 0.05)
        s.place(place, (x, 0, z), turned(r))
    return s


# Signs. A post holds one board for each way, and each board points along +z.

OAK = [[(-0.03, -0.09), (-0.02, 0.0)], [(0.03, -0.09), (0.02, 0.0)], [(-0.09, 0.02), (-0.07, 0.07), (0, 0.1), (0.07, 0.07), (0.09, 0.02), (0.05, -0.01), (-0.05, -0.01), (-0.09, 0.02)]]
AXE = [[(-0.05, -0.09), (0.03, 0.08)], [(0.0, 0.09), (0.09, 0.07), (0.075, -0.01), (0.0, 0.02)]]
MILL = [[(math.cos(a) * 0.08, math.sin(a) * 0.08) for a in np.linspace(0, 6.2832, 9)], [(-0.08, 0), (0.08, 0)], [(0, -0.08), (0, 0.08)]]
WOLF = [[(-0.09, 0.09), (-0.05, 0.03), (0.05, 0.03), (0.09, 0.09), (0.07, -0.01), (0.0, -0.09), (-0.07, -0.01), (-0.09, 0.09)], [(-0.035, 0.0), (-0.015, -0.01)], [(0.035, 0.0), (0.015, -0.01)]]


def waypost():
    s = Shape(520)
    s.round("beam", [(0, -0.5, 0), (0.02, 1.8, 0), (0.0, 3.75, 0)], [0.14, 0.12, 0.1], sides=8, cap="endgrain", rough=0.05)
    for k in range(7):
        a = k * 0.9
        s.blob("rubble", (math.cos(a) * 0.36, 0.1, math.sin(a) * 0.36), (0.25, 0.2, 0.25), detail=(8, 6))
    s.round("rope", [(math.cos(a) * 0.13, 3.55, math.sin(a) * 0.13) for a in np.linspace(0, 6.2832, 9)], 0.03, sides=5)
    return s


def _board(seed, y, picture, crown=False, warning=False):
    s = Shape(seed)
    board, long = Shape(seed + 50), 1.7
    board.box("planks", (long, 0.4, 0.06), (long / 2 - 0.25, 0, 0.14), tint=1.2)
    board.box("planks", (0.285, 0.285, 0.06), (long - 0.25, 0, 0.14), turned(roll=math.pi / 4), tint=1.2)
    for side in (-1, 1):
        if crown:
            _crown_mark(board, (long * 0.42, 0.02, 0.14 + side * 0.035), 0.13, turned(0 if side > 0 else math.pi))
        else:
            _carve(board, [[(px * 1.9, py * 1.9) for px, py in line] for line in picture], (long * 0.42, 0, 0.14 + side * 0.034), 0.03)
        if warning:
            for x in (0.05, long * 0.72):
                board.quad("paint", [(x, -0.2, 0.14 + side * 0.036), (x + 0.09, -0.2, 0.14 + side * 0.036), (x + 0.13, 0.2, 0.14 + side * 0.036), (x + 0.04, 0.2, 0.14 + side * 0.036)], (0, 0, side), 1.0, cells=9)
    s.place(board, (0, y, 0), turned(-math.pi / 2))
    return s


def board_town():
    return _board(521, 3.3, ROOF)


def board_oak():
    return _board(522, 2.88, OAK)


def board_yard():
    return _board(523, 2.46, AXE)


def board_mill():
    return _board(524, 2.04, MILL)


def board_wolves():
    return _board(525, 1.62, WOLF, warning=True)


def board_gate():
    return _board(526, 1.2, None, crown=True)

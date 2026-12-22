"""What only Oakhallow has: the great oak and its wound, the crown's tally fence, and the marks left by
something heavy on its way out of the wood."""
import math

import numpy as np

from camp import _log
from farm import _rail
from shape import Shape, noise, turned

MODELS = "great_oak scaffold palisade palisade_gate snag_with_collar rubbed_trunk marked_oak far_city".split()
HUGE = ("great_oak",)


def _trunk(s, levels, sides, roots, seed, wedge=None, tint=1.0, material="bark"):
    """A fluted trunk. Levels are (height, radius, middle x, middle z), and roots are (angle, strength)."""
    angles = np.linspace(0, 2 * math.pi, sides + 1)
    grid = np.zeros((sides + 1, len(levels), 3))
    base = levels[0][1]
    for i, a in enumerate(angles):
        root = sum(p * max(0, math.cos(a - f)) ** 8 for f, p in roots)
        for j, (y, r, x, z) in enumerate(levels):
            low = max(0, 1 - y / (base * 1.7))
            flute = 1 + 0.045 * math.sin(a * 7 + y * 0.03) + 0.03 * math.sin(a * 13 + 2)
            wide = r * flute * (1 + 0.62 * root * low ** 2)
            grid[i, j] = (x + math.cos(a) * wide, y, z + math.sin(a) * wide)
    s.sheet(material, grid, tint)
    return grid


def great_oak():
    """One hundred and twenty meters of oak. The wedge in its side is on +z, at a height men on
    scaffolds could reach."""
    s = Shape(301)
    s.TILE = dict(s.TILE, bark=13.0, endgrain=16.0, leaves=6.5)
    roots = [(k / 9 * 2 * math.pi + s.between(-0.2, 0.2), s.between(0.6, 1.1)) for k in range(9)]
    shape = [(-6, 11.5, 0, 0), (0, 10.2, 0, 0), (2.5, 9.0, 0, 0), (6, 8.1, 0, 0), (11, 7.4, 0.2, 0), (17, 7.0, 0.5, 0.1), (24, 6.8, 0.9, 0.2), (31, 7.0, 1.2, 0.2), (37, 6.6, 1.4, 0.2), (44, 5.2, 1.5, 0.1)]
    ys = sorted({y for y, *_ in shape} | set(np.arange(8.0, 16.6, 0.5)))
    levels = [(y, *(np.interp(y, [l[0] for l in shape], [l[k] for l in shape]) for k in (1, 2, 3))) for y in ys]
    _trunk(s, levels, 64, roots, 301)
    for a, p in roots:
        out = np.array([math.cos(a), 0, math.sin(a)])
        side = np.array([-out[2], 0, out[0]]) * s.between(-0.35, 0.35)
        path = [out * r + side * (r - 9) * 0.6 + (0, h, 0) for r, h in ((8, 3.6), (12, 2.0), (17, 0.8), (23, 0.1), (29, -1.4))]
        s.round("bark", path, np.array([2.4, 2.0, 1.4, 0.9, 0.4]) * p, sides=9, rough=0.1)
    # The wedge: flat below, sloping above, a third of the way through, and pale inside.
    low, high, lip, deep = 8.75, 15.0, 7.7, 6.2
    back = lambda y: lip - deep * np.clip((high - y) / (high - low - 0.5), 0, 1)

    def cut(p):
        p = p.copy()
        inside = (p[:, 1] > low) & (p[:, 1] < high) & (p[:, 2] > back(p[:, 1])) & (np.hypot(p[:, 0], p[:, 2]) < 11)
        p[inside, 2] = back(p[inside, 1])
        return p

    s.bend(cut)
    half = lambda y, z: math.sqrt(max(0.0, (np.interp(y, [l[0] for l in shape], [l[1] for l in shape]) * 1.03) ** 2 - z * z))
    s.sheet("endgrain", [[(x * half(low, z), low + 0.06, z) for x in np.linspace(-1, 1, 9)] for z in np.linspace(lip, lip - deep, 7)], 1.25)
    s.sheet("endgrain", [[(x * half(y, back(y)), y, back(y) + 0.07) for x in np.linspace(-1, 1, 9)] for y in np.linspace(low, high, 9)], 1.15, face=(0, -0.6, 1))
    crowns = []

    def limb(at, way, long, thick, depth):
        path, radii = [np.asarray(at, float)], [thick]
        way = np.asarray(way, float) / np.linalg.norm(way)
        steps = 5
        for k in range(steps):
            way = way + np.array([s.between(-0.22, 0.22), s.between(-0.02, 0.14), s.between(-0.22, 0.22)])
            way /= np.linalg.norm(way)
            path.append(path[-1] + way * long / steps)
            radii.append(thick * (1 - 0.62 * (k + 1) / steps))
        s.round("bark", path, radii, sides=(12, 8, 6)[min(depth, 2)], rough=0.08)
        if depth >= 2:
            crowns.append((path[-1], s.between(6.5, 10.0))), crowns.append((path[3], s.between(5.0, 7.5)))
            return
        for k in (2, 3, 4, 5):
            spin = s.between(0, 2 * math.pi)
            helper = np.cross(way, (0.3, 1, 0.2))
            helper /= np.linalg.norm(helper)
            sway = helper * math.cos(spin) + np.cross(way, helper) * math.sin(spin)
            limb(path[k], way * 0.75 + sway * 0.8 + (0, 0.16, 0), long * s.between(0.5, 0.68), radii[k] * 0.72, depth + 1)

    for k in range(8):
        a = k / 8 * 2 * math.pi + s.between(-0.25, 0.25)
        y = 30 + (k % 3) * 5
        limb((1.2 + math.cos(a) * 4.5, y, 0.2 + math.sin(a) * 4.5), (math.cos(a), s.between(0.35, 0.65), math.sin(a)), s.between(30, 37), 2.9, 0)
    for k in range(4):
        a = k / 4 * 2 * math.pi + 0.5
        limb((1.5, 41, 0.1), (math.cos(a) * 0.55, 1.0, math.sin(a) * 0.55), s.between(34, 40), 3.0, 0)
    green = np.array([1.0, 1.0, 1.0])
    for at, size in crowns:
        # A dark heart, so that no sky shows through the thick of the crown.
        s.blob("leafmass", at, (size * 0.5, size * 0.34, size * 0.5), rough=0.25, detail=(8, 5), tint=1.0)
        for _ in range(int(size * 7.5)):
            polar, a = math.acos(s.between(-0.75, 1)), s.between(0, 2 * math.pi)
            out = np.array([math.sin(polar) * math.cos(a), math.cos(polar) * 0.72, math.sin(polar) * math.sin(a)])
            spot = at + out * size * s.between(0.45, 1.05)
            wide = s.between(2.2, 3.4)
            turn = turned(a + s.between(-0.7, 0.7), s.between(-1.1, 0.3), s.between(-0.6, 0.6))
            corners = [spot + turn @ np.array([x, y, 0.12 * abs(x * y)]) * wide for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            high = 0.62 + 0.5 * np.clip((spot[1] - 38) / 75, 0, 1) + 0.12 * out[1]
            s.add("leaves", corners, np.tile(out * (1, 1.2, 1) + (0, 0.25, 0), (4, 1)), [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], [(0, 1, 2), (0, 2, 3)], green * high * s.between(0.8, 1.2))
    points = np.concatenate([p[0] for group in s.parts.values() for p in group])
    s.bend(lambda p: p * np.array([1, np.where(p[:, 1] > 44, 1, 1).mean(), 1]))
    grow = (120.0 - 44) / (points[:, 1].max() - 44)

    def fit(p):
        p = p.copy()
        up = p[:, 1] > 44
        p[up, 1] = 44 + (p[up, 1] - 44) * grow
        return p

    s.bend(fit)
    return s


def scaffold():
    """Two stages of rough scaffold, as tall as the wedge."""
    s = Shape(302)
    xs, zs = (-7.0, -3.5, 0.0, 3.5, 7.0), (-1.4, 1.4)
    for x in xs:
        for z in zs:
            s.round("beam", [(x + s.between(-0.1, 0.1), -0.8, z), (x, 13.2 + s.between(0, 1.2), z)], [0.17, 0.13], sides=7, cap="endgrain", tint=1.1)
    for y in (4.2, 8.3, 12.2):
        for z in zs:
            s.round("beam", [(-7.6, y, z + 0.15), (7.6, y + s.between(-0.1, 0.1), z + 0.15)], 0.1, sides=6, cap="endgrain")
        for x in xs:
            s.round("beam", [(x + 0.16, y, -1.9), (x + 0.16, y, 1.9)], 0.09, sides=6, cap="endgrain")
        for k in range(5):
            a, b = -7.4 + s.between(0, 0.4), 7.4 - s.between(0, 0.4)
            if y > 12 and k > 2:
                b = s.between(-1, 3)
            s.box("planks", (b - a, 0.06, 0.42), ((a + b) / 2, y + 0.13, -1.1 + k * 0.52), turned(s.between(-0.015, 0.015)), tint=s.between(0.75, 1.1), grain="x")
    for a, b in zip(xs, xs[1:]):
        for y in (0.2, 4.4, 8.5):
            if s.random.random() < 0.75:
                s.round("beam", [(a, y, 1.55), (b, y + 3.7, 1.55)], 0.075, sides=5)
    for x, y in ((-5.2, 0.0), (1.8, 4.3), (-1.7, 8.4)):
        for side in (-0.26, 0.26):
            s.round("beam", [(x + side, y, 2.35), (x + side, y + 4.6, 1.75)], 0.05, sides=5)
        for k in range(12):
            t = (k + 0.7) / 12.5
            s.beam((x - 0.3, y + 4.6 * t, 2.35 - 0.6 * t), (x + 0.3, y + 4.6 * t, 2.35 - 0.6 * t), 0.045)
    s.round("rope", [(5.4, 12.3, 1.9), (5.4, 6.0, 2.2), (5.5, 1.0, 2.1)], 0.03, sides=5)
    s.box("beam", (0.5, 0.35, 0.5), (5.5, 0.9, 2.1))
    return s


def _stakes(s, long, tall, seed_gap=None):
    x = -long / 2
    while x < long / 2 - 0.05:
        r = s.between(0.14, 0.2)
        if seed_gap and seed_gap[0] < x + r < seed_gap[1]:
            x += r * 2
            continue
        h = tall + s.between(-0.25, 0.2)
        lean = s.between(-0.015, 0.015)
        s.round("bark", [(x + r, -0.8, 0), (x + r, h * 0.5, 0), (x + r + lean * h, h, 0), (x + r + lean * h, h + 0.55, 0)], [r, r * 0.98, r * 0.95, 0.02], sides=7, tint=s.between(0.75, 1.05))
        x += r * 1.93
    for y in (1.3, tall - 0.9):
        s.round("beam", [(-long / 2, y, -0.24), (long / 2, y + s.between(-0.05, 0.05), -0.24)], 0.11, sides=6, cap="endgrain")
    for x in np.arange(-long / 2 + 0.9, long / 2, 2.4):
        for y in (1.3, tall - 0.9):
            s.round("rope", [(x, y - 0.14, -0.12), (x, y, -0.38), (x, y + 0.14, -0.12)], 0.035, sides=5)


def palisade():
    s = Shape(303)
    _stakes(s, 10.0, 4.5)
    for x in (-3.0, 2.6):
        s.round("beam", [(x, 3.3, -0.3), (x, -0.3, -2.3)], 0.13, sides=7, cap="endgrain")
    return s


def palisade_gate():
    """Barred, not planked, so the city shows through it."""
    s = Shape(304)
    _stakes(s, 14.0, 4.6, (-3.4, 3.4))
    for side in (-1, 1):
        s.round("bark", [(side * 3.5, -1, 0), (side * 3.5, 6.4, 0)], [0.42, 0.36], sides=11, cap="endgrain")
        s.round("beam", [(side * 3.5, 4.4, -0.4), (side * 3.5, -0.4, -3.2)], 0.17, sides=7)
        for k in range(8):
            x = side * (0.2 + k * 0.41)
            s.round("beam", [(x, 0.18, 0.02), (x, 4.3 + 0.1 * math.sin(k), 0.02)], 0.075, sides=6, cap="endgrain", tint=s.between(0.85, 1.05))
        for y in (0.7, 2.2, 3.8):
            s.beam((side * 0.08, y, 0.1), (side * 3.2, y, 0.1), 0.18, 0.12)
            s.beam((side * 2.4, y, 0.18), (side * 3.3, y, 0.18), 0.12, 0.03, material="iron", ends="iron")
        s.beam((side * 0.15, 0.8, 0.13), (side * 3.1, 3.7, 0.13), 0.14, 0.09)
    s.round("bark", [(-4.3, 6.1, 0), (4.3, 6.15, 0)], 0.3, sides=10, cap="endgrain")
    s.beam((-3.0, 1.45, 0.34), (3.0, 1.5, 0.34), 0.26, 0.22, tint=1.1)
    for side in (-1, 1):
        s.box("iron", (0.1, 0.42, 0.34), (side * 1.6, 1.47, 0.28), bevel=0.01)
    s.box("planks", (2.4, 1.0, 0.07), (0, 5.35, 0.26), tint=0.95)
    _crown_mark(s, (0, 5.35, 0.31), 0.34)
    for side in (-1, 1):
        s.round("rope", [(side * 0.95, 5.85, 0.26), (side * 0.95, 6.1, 0.1)], 0.025, sides=5)
    return s


def _crown_mark(s, at, size, turn=None):
    """Three points over a bar, daubed in red. The gangs put it on every oak they meant to take."""
    turn = np.eye(3) if turn is None else turn
    at = np.asarray(at, float)
    put = lambda x, y: at + turn @ np.array([x * size, y * size, 0])
    normal = turn @ np.array([0, 0, 1.0])
    for a, b, c, d in (((-1, -0.75), (1, -0.72), (1, -0.42), (-1, -0.46)), ((-1, -0.25), (-0.55, -0.25), (-0.72, 0.62), (-0.98, 0.7)), ((-0.28, -0.25), (0.28, -0.25), (0.12, 0.92), (-0.12, 0.95)), ((0.55, -0.25), (1, -0.25), (0.98, 0.68), (0.74, 0.6))):
        s.quad("paint", [put(*a), put(*b), put(*c), put(*d)], normal, s.between(0.85, 1.1), cells=9)
    for x, y, long in ((-0.8, -0.74, 0.35), (0.1, -0.73, 0.55), (0.75, -0.72, 0.25)):
        s.quad("paint", [put(x, y - long), put(x + 0.05, y - long), put(x + 0.09, y), put(x, y)], normal, 0.95, cells=9)


def snag_with_collar():
    """A broken dead trunk, with a bell collar torn open on it."""
    s = Shape(305)
    s.TILE = dict(s.TILE, bark=2.2)
    s.round("bark", [(0, -0.4, 0), (0.02, 0.0, 0), (0.05, 0.5, 0.0), (0.0, 1.3, 0.05), (-0.08, 2.0, 0.04)], [0.4, 0.33, 0.25, 0.22, 0.19], sides=11, rough=0.12, tint=0.8)
    for k in range(8):
        a = k / 8 * 6.28
        s.beam((-0.08 + math.cos(a) * 0.12, 1.9, 0.04 + math.sin(a) * 0.12), (-0.1 + math.cos(a) * 0.15, s.between(2.15, 2.6), 0.04 + math.sin(a) * 0.15), 0.08, 0.04, material="endgrain", tint=0.95)
    for y, a, long in ((0.95, 0.5, 0.75), (1.35, 2.6, 0.9), (0.6, 4.0, 0.5), (1.6, 5.2, 0.55)):
        out = np.array([math.cos(a), 0.55, math.sin(a)])
        s.round("bark", [(0, y, 0.03), out * long * 0.55 + (0, y, 0), out * long + (0, y + 0.1, 0)], [0.08, 0.05, 0.015], sides=6, tint=0.75)
    hook = np.array([0.42, 1.18, 0.42])
    ring = [hook + (0.24 * math.cos(t), -0.24 + 0.24 * math.sin(t), 0.06 * math.sin(t * 2)) for t in np.linspace(1.1, 6.1, 12)]
    grid = [[p + (0, 0, w) for w in (-0.055, 0.0, 0.055)] for p in ring]
    s.sheet("sackcloth", grid, np.array([0.55, 0.36, 0.25]), 0.022)
    bell = ring[7] - (0, 0.05, 0)
    s.round("bronze", [bell, bell - (0, 0.05, 0), bell - (0, 0.15, 0), bell - (0, 0.2, 0)], [0.05, 0.085, 0.11, 0.14], sides=12, cap="bronze", end_cap=False)
    s.round("iron", [bell - (0, 0.12, 0), bell - (0, 0.23, 0)], [0.012, 0.03], sides=6)
    return s


def rubbed_trunk():
    """Bark worn away between 1.5 and 2.6 meters, by something with a shoulder that high."""
    s = Shape(306)
    s.TILE = dict(s.TILE, bark=2.4)
    roots = [(k * 1.05 + 0.2, 0.7) for k in range(6)]
    levels = [(-0.5, 0.62, 0, 0), (0, 0.56, 0, 0), (0.5, 0.48, 0, 0), (1.1, 0.45, 0, 0), (1.5, 0.44, 0, 0)]
    _trunk(s, levels, 18, roots, 306)
    _trunk(s, [(1.5, 0.43, 0, 0), (1.62, 0.39, 0, 0), (2.05, 0.37, 0.01, 0), (2.45, 0.385, 0.01, 0), (2.6, 0.42, 0.01, 0)], 18, [], 306, tint=1.35, material="endgrain")
    _trunk(s, [(2.6, 0.435, 0.01, 0), (3.4, 0.42, 0.03, 0.02), (5.0, 0.38, 0.12, 0.04), (7.2, 0.31, 0.3, 0.1), (9.2, 0.2, 0.55, 0.2), (10.4, 0.05, 0.75, 0.3)], 18, [], 306)
    for y, a, long in ((4.6, 0.4, 2.4), (5.6, 2.7, 2.8), (6.6, 4.6, 2.2), (7.4, 1.6, 1.9), (8.3, 3.5, 1.5)):
        out = np.array([math.cos(a), 0.45, math.sin(a)])
        root = np.array([0.15, y, 0.06])
        path = [root, root + out * long * 0.5, root + out * long + (0, 0.3, 0)]
        s.round("bark", path, [0.13, 0.08, 0.03], sides=7)
        _spray(s, path[-1], 1.15, 26), _spray(s, path[1] + (0, 0.35, 0), 0.8, 14)
    _spray(s, np.array([0.7, 10.2, 0.3]), 1.4, 34)
    for _ in range(16):
        s.beam((s.between(-0.42, 0.42), s.between(1.55, 2.5), 0.4), (s.between(-0.3, 0.3), s.between(1.55, 2.5), 0.41), 0.012, 0.01, material="dark", ends="dark")
    return s


def _spray(s, at, size, count, tint=1.0):
    s.blob("leafmass", at, (size * 0.36, size * 0.26, size * 0.36), rough=0.25, detail=(7, 5))
    for _ in range(int(count * 1.9)):
        polar, a = math.acos(s.between(-0.8, 1)), s.between(0, 6.28)
        out = np.array([math.sin(polar) * math.cos(a), math.cos(polar) * 0.75, math.sin(polar) * math.sin(a)])
        spot, wide = np.asarray(at) + out * size * s.between(0.35, 1.0), s.between(0.34, 0.54)
        turn = turned(a + s.between(-0.7, 0.7), s.between(-1.0, 0.4), s.between(-0.6, 0.6))
        corners = [spot + turn @ np.array([x, y, 0.1 * abs(x * y)]) * wide for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        s.add("leaves", corners, np.tile(out + (0, 0.4, 0), (4, 1)), [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], [(0, 1, 2), (0, 2, 3)], tint * s.between(0.75, 1.15) * (0.85 + 0.25 * out[1]))


def marked_oak():
    """The one they marked, and never came back for."""
    s = Shape(307)
    s.TILE = dict(s.TILE, bark=2.8)
    roots = [(k * 0.9 + 0.35, 0.8) for k in range(7)]
    _trunk(s, [(-0.6, 0.95, 0, 0), (0, 0.86, 0, 0), (0.6, 0.72, 0, 0), (1.4, 0.64, 0.01, 0), (2.6, 0.6, 0.05, 0.02), (3.8, 0.58, 0.12, 0.05), (4.8, 0.5, 0.2, 0.08)], 22, roots, 307)
    s.box("endgrain", (0.72, 0.85, 0.1), (0.0, 1.62, 0.6), bevel=0.04, tint=1.2)
    _crown_mark(s, (0.0, 1.62, 0.665), 0.27)
    for k in range(6):
        a = k / 6 * 6.28 + 0.4
        out = np.array([math.cos(a), s.between(0.55, 1.0), math.sin(a)])
        root = np.array([0.18, 3.7 + (k % 3) * 0.45, 0.07])
        long = s.between(3.2, 4.2)
        path = [root, root + out * long * 0.5, root + out * long + (0, 0.4, 0)]
        s.round("bark", path, [0.3, 0.19, 0.07], sides=8, rough=0.08)
        _spray(s, path[-1], 1.9, 44), _spray(s, path[1] + (0, 0.7, 0), 1.5, 26)
    _spray(s, np.array([0.3, 8.0, 0.1]), 2.3, 56)
    return s


def far_city():
    """A kilometer of walls and towers, only ever seen through haze."""
    s = Shape(308, cells=60)
    x = -500.0
    while x < 500:
        wide = s.between(55, 95)
        end = min(x + wide, 500)
        s.box("far_wall", (end - x, 24, 9), ((x + end) / 2, 12, 30 * math.sin(x * 0.006)), bevel=0, tint=s.between(0.92, 1.05))
        for k in range(int((end - x) / 5)):
            s.box("far_wall", (2.6, 3, 9), (x + 2 + k * 5, 25.5, 30 * math.sin(x * 0.006)), bevel=0, tint=0.95, hide="-y")
        s.box("far_wall", (13, 36, 13), (x, 18, 30 * math.sin(x * 0.006) + 3), bevel=0, tint=1.02), _spire(s, x, 36, 30 * math.sin(x * 0.006) + 3, 7.5, 9)
        x = end
    for _ in range(210):
        x, z = s.between(-440, 440), s.between(-330, -20)
        high = 16 + 26 * math.exp(-(x / 210) ** 2) * math.exp(-((z + 170) / 130) ** 2) * 2
        w, h = s.between(10, 24), high + s.between(4, 16)
        s.box("far_wall", (w, h, w * 0.8), (x, h / 2, z), turned(s.between(0, 1.5)), bevel=0, tint=s.between(0.8, 1.1), hide="-y"), _spire(s, x, h, z, w * 0.62, s.between(5, 10), 4)
    for x, z, w, h in ((0, -170, 34, 92), (-48, -150, 20, 70), (52, -160, 22, 76), (-15, -215, 18, 112), (130, -120, 15, 62), (-160, -130, 16, 66), (260, -180, 14, 54), (-290, -170, 15, 58)):
        s.box("far_wall", (w, h, w), (x, h / 2, z), bevel=0, tint=s.between(0.95, 1.12)), _spire(s, x, h, z, w * 0.62, w * 0.95)
    s.box("dark", (13, 17, 1), (0, 8.5, 5.2), bevel=0)
    return s


def _spire(s, x, y, z, r, tall, sides=8):
    ring = [np.array([x + math.cos(k / sides * 6.283 + 0.785) * r, y, z + math.sin(k / sides * 6.283 + 0.785) * r]) for k in range(sides)]
    tip = np.array([x, y + tall, z])
    for a, b in zip(ring, ring[1:] + ring[:1]):
        normal = np.cross(b - a, tip - a)
        normal = normal * np.sign(normal.dot((a + b) / 2 - (x, y, z)) or 1)
        s.add("far_wall", [a, b, tip], np.tile(normal / np.linalg.norm(normal), (3, 1)), [(0, 0), (1, 0), (0.5, 1)], [(0, 1, 2)], np.array([0.75, 0.62, 0.6]))

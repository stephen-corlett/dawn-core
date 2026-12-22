"""What the hamlets own: fences, sacks, carts, wells, and the rest of a hard-worked yard."""
import math

import numpy as np

from buildings import _post, barrel, bench, crate, shingles
from shape import Shape, noise, turned

MODELS = ("fence_16 fence_7 fence_broken loose_door snapped_bar sack sack_split sacks well cart market_stall haystack "
          "notice_board pigsty beehives scarecrow crops_cabbage crops_grain trough signpost stone_wall lantern_post "
          "washing_line barrels crates").split()


def _rail(s, a, b, thick=0.085, split=False):
    """A split rail: a rough wedge of oak, never quite straight."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    middle = (a + b) / 2 + (0, s.between(-0.05, 0.03), s.between(-0.03, 0.03))
    r = thick * s.between(0.85, 1.15)
    s.round("beam", [a, a * 0.5 + middle * 0.5, middle, b * 0.5 + middle * 0.5, b], [r * 0.7, r, r * 1.05, r, r * (0.25 if split else 0.7)],
            sides=5, cap="endgrain", rough=0.1, squash=0.75, tint=s.between(0.95, 1.3))


def _fence(length, seed, height=1.15, broken=()):
    s = Shape(seed)
    bays = max(2, round(length / 2.1))
    xs = np.linspace(-length / 2 + 0.08, length / 2 - 0.08, bays + 1)
    for i, x in enumerate(xs):
        tall = height + s.between(-0.03, 0.14)
        lean = s.between(-0.04, 0.04) if i not in broken else s.between(0.35, 0.6)
        s.round("beam", [(x, -0.4, 0), (x + lean * tall * 0.4, tall * 0.5, s.between(-0.02, 0.02)), (x + lean * tall, tall, lean * 0.3)], [0.085, 0.08, 0.07],
                sides=6, cap="endgrain", rough=0.09, tint=s.between(0.85, 1.1))
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        for level in (0.28, 0.62, 0.96):
            if i in broken and level > 0.5:
                continue
            side = 0.075 if (i + int(level * 10)) % 2 else -0.075
            _rail(s, (a - 0.16, level + s.between(-0.04, 0.04), side), (b + 0.16, level + s.between(-0.04, 0.04), side))
    return s


def fence_16():
    return _fence(16.0, 101)


def fence_7():
    return _fence(7.0, 102)


def fence_broken():
    """Rails thrown flat, all pointing the way they were hit."""
    s = Shape(103)
    for i in range(6):
        a = s.between(-0.35, 0.35)
        x, z, long = s.between(-1.1, 1.1), s.between(-0.55, 0.55), s.between(1.4, 2.3)
        way = np.array([math.cos(a), 0, math.sin(a)]) * long / 2
        _rail(s, np.array([x, 0.07 + i * 0.02, z]) - way, np.array([x, 0.1 + i * 0.03, z]) + way, split=i % 2 == 0)
    s.round("beam", [(-1.9, 0.09, 0.2), (-0.7, 0.12, 0.35)], [0.08, 0.07], sides=6, cap="endgrain")
    for _ in range(14):
        x, z = s.between(-2.2, 2.2), s.between(-0.9, 0.9)
        s.beam((x, 0.03, z), (x + s.between(-0.25, 0.25), 0.05, z + s.between(-0.12, 0.12)), 0.03, 0.02, tint=1.3)
    return s


def loose_door():
    s = Shape(104)
    for i in range(6):
        w = 0.18
        s.box("planks", (2.1 - s.between(0, 0.22 if i > 3 else 0.03), 0.055, w - 0.012), (0, 0.09, (i - 2.5) * w), tint=s.between(0.75, 1.05), bevel=0.01)
    for x in (-0.65, 0.62):
        s.box("planks", (0.13, 0.05, 1.0), (x, 0.14, 0), tint=0.8)
        s.box("iron", (0.07, 0.015, 0.95), (x, 0.17, 0), bevel=0.004)
    s.beam((0.95, 0.12, -0.5), (1.3, 0.05, -0.62), 0.05, 0.03, tint=1.3)
    return s


def snapped_bar():
    s = Shape(105)
    for side in (-1, 1):
        s.beam((side * 0.06, 0.09, side * 0.04), (side * 0.82, 0.07, side * 0.16), 0.12, 0.1, tint=0.95)
        for k in range(4):
            y, z = 0.06 + 0.025 * k, 0.03 * k - 0.04
            s.beam((side * 0.08, y, z), (-side * s.between(0.02, 0.12), y + 0.01, z + 0.01), 0.022, 0.018, tint=1.5)
    return s


def _sack(s, at, size, turn=None, slump=0.25):
    def shape(ball):
        ball = ball.copy()
        ball[:, 1] = np.where(ball[:, 1] < 0, ball[:, 1] * (0.62 - slump * 0.4), ball[:, 1])
        neck = np.clip((ball[:, 0] - 0.72) / 0.28, 0, 1)
        ball[:, 1:] *= (1 - 0.6 * neck)[:, None]
        return ball

    turn = np.eye(3) if turn is None else turn
    s.blob("sackcloth", at, size, rough=0.13, turn=turn, shape=shape, detail=(14, 9), wobble=2.2, tint=s.between(0.9, 1.15))
    knot = np.asarray(at) + turn @ np.array([size[0] * 0.93, 0, 0])
    out = turn @ np.array([1.0, 0, 0])
    s.round("rope", [knot - out * 0.02, knot + out * 0.03], size[1] * 0.42, sides=8)
    s.round("sackcloth", [knot, knot + out * 0.09, knot + out * 0.17], [size[1] * 0.36, size[1] * 0.5, size[1] * 0.62], sides=9, tint=1.05)


def sack():
    s = Shape(106)
    _sack(s, (0, 0.19, 0), (0.42, 0.26, 0.3), turned(roll=0.08))
    return s


def sack_split():
    s = Shape(107)
    _sack(s, (-0.25, 0.13, 0), (0.45, 0.17, 0.33), slump=0.6)
    s.blob("soil", (0.42, -0.02, 0.1), (0.62, 0.13, 0.45), rough=0.2, tint=np.array([1.5, 1.1, 0.7]))
    for _ in range(46):
        a, r = s.between(0, 6.28), s.between(0.1, 0.85)
        at = (0.45 + math.cos(a) * r * 0.9, 0.05 + max(0, 0.09 - r * 0.1), 0.1 + math.sin(a) * r * 0.6)
        s.blob("soil", at, (0.028, 0.022, 0.022), rough=0, detail=(5, 4), tint=np.array([2.0, 1.3, 0.6]))
    return s


def sacks():
    s = Shape(108)
    for x, y, z, yaw in ((-0.42, 0.19, 0.0, 0.2), (0.42, 0.19, 0.08, 2.9), (0.0, 0.19, -0.55, 1.4), (0.02, 0.55, -0.1, 0.7)):
        _sack(s, (x, y, z), (0.42, 0.26, 0.3), turned(yaw, roll=0.05))
    return s


def well():
    s = Shape(109)
    for row in range(3):
        for k in range(11):
            a = (k + 0.5 * (row % 2)) / 11 * 2 * math.pi
            s.box("rubble", (0.5, 0.3, 0.3), (math.sin(a) * 0.85, 0.13 + row * 0.29, math.cos(a) * 0.85), turned(a + s.between(-0.05, 0.05)), bevel=0.05, tint=s.between(0.8, 1.05))
    s.round("dark", [(0, 0.5, 0), (0, 0.56, 0)], 0.72, sides=12, cap="dark")
    for side in (-1, 1):
        s.box("beam", (0.16, 2.3, 0.16), (side * 0.95, 1.15, 0), tint=0.9)
        for front in (-1, 1):
            s.beam((side * 0.95, 1.75, 0), (side * 0.95, 2.15, front * 0.55), 0.08)
    s.round("beam", [(-1.0, 1.65, 0), (1.15, 1.65, 0)], 0.09, sides=8, cap="endgrain")
    s.round("rope", [(x, 1.65, 0) for x in (-0.25, 0.25)], 0.12, sides=8)
    s.round("rope", [(0.1, 1.6, 0.1), (0.1, 1.15, 0.1)], 0.015, sides=5)
    s.round("planks", [(0.1, 0.92, 0.1), (0.1, 1.2, 0.1)], [0.11, 0.15], sides=9, cap="planks")
    s.beam((1.15, 1.65, 0), (1.15, 1.35, 0.14), 0.05), s.beam((1.12, 1.35, 0.14), (1.38, 1.35, 0.14), 0.045)
    for front in (-1, 1):
        shingles(s, 2.7, 2.1, 2.95, 1.0, 0.0, front)
    return s


def _wheel(s, at, r=0.55, lean=0.0):
    w = Shape(int(s.random.integers(1e6)))
    n = 14
    ring = [np.array([0, math.cos(k / n * 2 * math.pi), math.sin(k / n * 2 * math.pi)]) * r for k in range(n)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        w.beam(a, b * 1.0, 0.075, 0.09, tint=0.95, ends="beam")
        w.beam(a * 1.085, b * 1.085, 0.08, 0.02, material="iron", ends="iron")
    for k in range(8):
        a = k / 8 * 2 * math.pi
        w.beam((0, 0, 0), (0, math.cos(a) * r, math.sin(a) * r), 0.05, tint=1.0)
    w.round("beam", [(-0.14, 0, 0), (0, 0, 0), (0.14, 0, 0)], [0.08, 0.12, 0.08], sides=9, cap="iron")
    s.place(w, at, turned(roll=lean))


def cart():
    s = Shape(110)
    for i in range(6):
        s.box("planks", (0.2, 0.05, 2.3), ((i - 2.5) * 0.21, 0.78, 0), tint=s.between(0.75, 1.05))
    for side in (-1, 1):
        for y in (0.94, 1.14):
            s.box("planks", (0.045, 0.17, 2.35), (side * 0.66, y, 0), turned(roll=-side * 0.12), tint=s.between(0.8, 1.05))
        for z in (-1.0, 0, 1.0):
            s.box("beam", (0.07, 0.62, 0.08), (side * 0.7, 0.98, z), turned(roll=-side * 0.12))
        s.beam((side * 0.5, 0.7, -1.2), (side * 0.42, 0.62, 2.9), 0.09, 0.11)
        _wheel(s, (side * 0.86, 0.6, -0.15), 0.56)
    s.box("planks", (1.3, 0.34, 0.045), (0, 1.0, -1.17), tint=0.9)
    s.round("beam", [(-0.95, 0.6, -0.15), (0.95, 0.6, -0.15)], 0.06, sides=7)
    s.beam((0, 0.62, 1.4), (0, 0.0, 1.55), 0.08)
    _sack(s, (0.2, 1.0, -0.5), (0.42, 0.26, 0.3), turned(0.5)), _sack(s, (-0.25, 1.0, 0.25), (0.42, 0.26, 0.3), turned(2.2))
    return s


def market_stall():
    s = Shape(111)
    for x in (-1.3, 1.3):
        for z, tall in ((-0.8, 2.5), (0.8, 2.15)):
            s.box("beam", (0.1, tall, 0.1), (x, tall / 2, z))
    s.beam((-1.4, 2.5, -0.8), (1.4, 2.5, -0.8), 0.09), s.beam((-1.4, 2.15, 0.8), (1.4, 2.15, 0.8), 0.09)
    grid = np.zeros((13, 7, 3))
    for i in range(13):
        for j in range(7):
            u, v = i / 12, j / 6
            grid[i, j] = (-1.55 + 3.1 * u, 2.58 - 0.5 * v - 0.1 * math.sin(u * math.pi) * math.sin(v * math.pi) - (0.22 if j == 6 else 0), -0.95 + 2.05 * v - (0.02 if j == 6 else 0))
    s.sheet("cloth_red", grid, 1.0, 0.02)
    for i in range(4):
        s.box("planks", (2.7, 0.05, 0.22), (0, 0.9, -0.3 + i * 0.23), tint=s.between(0.8, 1.05))
    for x in (-1.2, 0, 1.2):
        s.box("beam", (0.07, 0.88, 0.07), (x, 0.44, 0.35)), s.box("beam", (0.07, 0.88, 0.07), (x, 0.44, -0.3))
    crate(s, (-0.8, 0.92, 0.0), 0.36, 0.1), crate(s, (0.75, 0.92, 0.05), 0.32, -0.2)
    for k in range(9):
        s.blob("soil", (-0.05 + (k % 3) * 0.17 - 0.1, 1.0, (k // 3) * 0.16 - 0.15), (0.08, 0.07, 0.08), rough=0.08, detail=(7, 5), tint=np.array([2.2, 1.5, 0.6]))
    _sack(s, (1.0, 0.19, 1.15), (0.42, 0.26, 0.3), turned(0.4)), barrel(s, (-1.05, 0, 1.1), 0.7, 0.25)
    return s


def haystack():
    s = Shape(112)

    def shape(ball):
        ball = ball.copy()
        up = ball[:, 1]
        ball[:, [0, 2]] *= np.where(up > 0, (1 - np.clip(up, 0, 1) ** 1.6 * 0.35), 1)[:, None]
        ball[:, 1] = np.where(up < 0, up * 0.3, up)
        return ball

    s.blob("thatch", (0, 0.35, 0), (1.55, 2.2, 1.5), rough=0.09, shape=shape, detail=(20, 14), wobble=2.5, tint=np.array([1.45, 1.22, 0.8]))
    s.round("beam", [(0, 2.2, 0), (0.05, 3.0, 0.02)], [0.06, 0.04], sides=6, cap="endgrain")
    for k in range(26):
        a, r = s.between(0, 6.28), s.between(1.45, 1.95)
        s.beam((math.cos(a) * r, 0.03, math.sin(a) * r), (math.cos(a) * r + s.between(-0.3, 0.3), 0.05, math.sin(a) * r + s.between(-0.3, 0.3)), 0.02, 0.012, material="thatch", ends="thatch", tint=1.4)
    return s


def notice_board():
    s = Shape(113)
    for side in (-1, 1):
        s.box("beam", (0.13, 2.3, 0.13), (side * 0.85, 1.1, 0), tint=0.9)
    for i in range(4):
        s.box("planks", (1.65, 0.23, 0.05), (0, 0.95 + i * 0.24, 0), tint=s.between(0.75, 1.0))
    for front in (-1, 1):
        shingles(s, 2.2, 2.12, 2.42, 0.38, 0.0, front, course=0.2)
    for x, y, w, h, tilt in ((-0.45, 1.5, 0.34, 0.42, 0.05), (0.08, 1.35, 0.3, 0.38, -0.08), (0.5, 1.55, 0.3, 0.28, 0.1), (0.42, 1.12, 0.36, 0.26, -0.03), (-0.3, 1.04, 0.28, 0.24, 0.12)):
        s.box("daub", (w, h, 0.008), (x, y, 0.035), turned(roll=tilt), bevel=0, tint=s.between(1.0, 1.25))
        s.blob("iron", (x, y + h * 0.4, 0.045), (0.014, 0.014, 0.01), rough=0, detail=(5, 4))
    _carve(s, [[(x * 1.4, y * 1.4) for x, y in line] for line in PIG], (-0.45, 1.5, 0.044), 0.014)
    _carve(s, ACORN, (0.08, 1.33, 0.044), 0.012), _carve(s, TOWER, (0.5, 1.53, 0.044), 0.012)
    for x, y in ((0.42, 1.12), (-0.3, 1.04)):
        _carve(s, [[(k * 0.03 - 0.07, -0.05), (k * 0.03 - 0.07, 0.05)] for k in range(5)], (x, y, 0.044), 0.01)
    return s


def pigsty():
    s = Shape(114)
    for front in (1,):
        shingles(s, 3.4, 1.25, 1.95, 0.95, -0.75, front, missing=0.05)
    for x in (-1.5, 1.5):
        s.box("planks", (0.07, 1.25, 1.6), (x, 0.62, 0), tint=0.8), s.box("beam", (0.12, 1.9, 0.12), (x, 0.95, -0.75)), s.box("beam", (0.12, 1.3, 0.12), (x, 0.65, 0.85))
    s.box("planks", (3.0, 1.8, 0.07), (0, 0.9, -0.78), tint=0.75)
    s.box("planks", (1.6, 0.8, 0.07), (-0.7, 0.4, 0.85), tint=0.9)
    s.box("dark", (2.9, 1.1, 0.02), (0, 0.6, -0.72), bevel=0)
    s.blob("thatch", (0.3, 0.05, 0.1), (1.0, 0.18, 0.6), tint=np.array([1.3, 1.1, 0.75]))
    return s


def beehives():
    s = Shape(115)
    s.box("planks", (2.3, 0.07, 0.6), (0, 0.5, 0), tint=0.9)
    for x in (-0.95, 0.95):
        s.box("beam", (0.1, 0.48, 0.45), (x, 0.24, 0))
    for x in (-0.7, 0.02, 0.72):
        for k in range(6):
            r = 0.27 * math.sqrt(max(0.05, 1 - (k / 6.2) ** 2))
            s.round("thatch", [(x, 0.54 + k * 0.075, 0), (x, 0.58 + k * 0.075, 0), (x, 0.62 + k * 0.075, 0)], [r * 0.94, r, r * 0.92], sides=11, tint=np.array([1.5, 1.2, 0.7]), cap="thatch")
        s.box("dark", (0.09, 0.05, 0.02), (x, 0.58, 0.265), bevel=0)
    return s


def scarecrow():
    s = Shape(116)
    s.round("beam", [(0, -0.3, 0), (0.03, 1.9, 0)], 0.045, sides=6, cap="endgrain")
    s.round("beam", [(-0.75, 1.42, 0), (0.75, 1.5, 0)], 0.035, sides=6, cap="endgrain")
    grid = np.zeros((9, 7, 3))
    for i in range(9):
        for j in range(7):
            a = i / 8 * 2 * math.pi
            r = 0.17 + 0.13 * j / 6
            grid[i, j] = (math.sin(a) * r * 1.3, 1.5 - j * 0.14 - (0.08 * math.sin(a * 3) if j == 6 else 0), math.cos(a) * r)
    s.sheet("sackcloth", grid, 0.8)
    for side in (-1, 1):
        s.round("sackcloth", [(side * 0.1, 1.46, 0), (side * 0.45, 1.45, 0), (side * 0.66, 1.36, 0)], [0.12, 0.1, 0.12], sides=8, tint=0.75)
        s.round("thatch", [(side * 0.66, 1.37, 0), (side * 0.82, 1.32, 0)], [0.05, 0.09], sides=6, tint=1.3)
    s.blob("sackcloth", (0.02, 1.76, 0.02), (0.16, 0.2, 0.16), rough=0.08, tint=1.15)
    s.round("thatch", [(0.02, 1.86, 0.02), (0.02, 1.88, 0.02)], 0.34, sides=11, cap="thatch", tint=1.1)
    s.round("thatch", [(0.02, 1.88, 0.02), (0.02, 2.06, 0.02)], [0.18, 0.13], sides=9, cap="thatch", tint=1.05)
    return s


def _earth(s, long, wide, high, seed, material="soil", tint=1.0):
    n, m = max(6, round(long / 0.45)), 9
    grid = np.zeros((n + 1, m, 3))
    for i in range(n + 1):
        for j in range(m):
            u, v = i / n, j / (m - 1) * 2 - 1
            shoulder = math.sin(u * math.pi) ** 0.35 if 0 < u < 1 else 0
            y = high * (1 - v * v) * shoulder
            at = np.array([(u - 0.5) * long, y, v * wide / 2 * (0.6 + 0.4 * shoulder)])
            y += 0.35 * high * shoulder * (1 - v * v) * float(noise([at * 2.3], seed)[0])
            grid[i, j] = (at[0], y - 0.03, at[2])
    s.sheet(material, grid, tint)


def crops_cabbage():
    s = Shape(117)
    for row in range(4):
        r = Shape(118 + row)
        _earth(r, 8.0, 0.85, 0.16, 20 + row)
        s.place(r, (0, 0, (row - 1.5) * 1.0))
        for k in range(13):
            if s.random.random() < 0.18:
                continue
            x, z, size = -3.7 + k * 0.62 + s.between(-0.06, 0.06), (row - 1.5) * 1.0, s.between(0.13, 0.21)
            green = np.array([0.35, 0.5, 0.28]) * s.between(0.8, 1.15)
            s.blob("daub", (x, 0.2, z), (size * 0.72, size * 0.72, size * 0.72), rough=0.1, detail=(8, 6), tint=green * 1.15)
            for leaf in range(6):
                a = leaf / 6 * 6.28 + s.between(-0.2, 0.2)
                out = np.array([math.cos(a), 0, math.sin(a)])
                side = np.array([-out[2], 0, out[0]]) * size * 0.75
                root = np.array([x, 0.13, z])
                s.sheet("daub", [[root - side * 0.4, root + side * 0.4], [root + out * size + (0, size * 0.5, 0) - side, root + out * size + (0, size * 0.5, 0) + side],
                                 [root + out * size * 1.7 + (0, size * 0.35, 0) - side * 0.6, root + out * size * 1.7 + (0, size * 0.35, 0) + side * 0.6]], green * s.between(0.8, 1.05), 0.01)
    return s


def crops_grain():
    """Thin standing grain, the last strip nobody has cut."""
    s = Shape(119)
    gold = np.array([1.5, 1.2, 0.62])
    for _ in range(1700):
        x, z = s.between(-4, 4), s.between(-1.9, 1.9)
        tall, lean = s.between(0.7, 1.05), np.array([s.between(-0.18, 0.18), 0, s.between(-0.12, 0.12)])
        a = s.between(0, 3.14)
        side = np.array([math.cos(a), 0, math.sin(a)])
        root, tip = np.array([x, 0, z]), np.array([x, tall, z]) + lean
        normal = np.cross(side, tip - root) + (0, 1.4, 0)
        shade = gold * s.between(0.75, 1.1)
        s.quad("thatch", [root - side * 0.012, root + side * 0.012, tip + side * 0.012, tip - side * 0.012], normal, shade * 0.8, cells=9)
        ear = tip + lean * 0.4 + (0, 0.13, 0)
        s.quad("thatch", [tip - side * 0.03, tip + side * 0.03, ear + side * 0.01, ear - side * 0.01], normal, shade * 1.15, cells=9)
    return s


def trough():
    s = Shape(120)
    s.box("planks", (1.7, 0.07, 0.42), (0, 0.18, 0), tint=0.8)
    for side in (-1, 1):
        s.box("planks", (1.8, 0.34, 0.06), (0, 0.32, side * 0.25), turned(pitch=side * 0.22), tint=0.95), s.box("planks", (0.06, 0.32, 0.5), (side * 0.82, 0.3, 0), tint=0.9)
        s.beam((side * 0.6, 0, -0.28), (side * 0.6, 0.2, 0.1), 0.09), s.beam((side * 0.6, 0, 0.28), (side * 0.6, 0.2, -0.1), 0.09)
    s.quad("dark", [(-0.8, 0.36, -0.24), (0.8, 0.36, -0.24), (0.8, 0.36, 0.24), (-0.8, 0.36, 0.24)], (0, 1, 0))
    return s


def _carve(s, lines, at, thick=0.022):
    """Cuts strokes into a board's face: each line is points across and up from `at`."""
    for line in lines:
        for (ax, ay), (bx, by) in zip(line, line[1:]):
            s.beam((at[0] + ax, at[1] + ay, at[2]), (at[0] + bx, at[1] + by, at[2]), thick, 0.012, material="dark", ends="dark")


# Pictures instead of words, because hardly anyone in the hamlets reads.
ACORN = [[(-0.05, 0.02), (-0.035, -0.04), (0, -0.075), (0.035, -0.04), (0.05, 0.02)], [(-0.065, 0.02), (0.065, 0.02)], [(-0.05, 0.05), (0.05, 0.05)], [(0, 0.05), (0.01, 0.085)]]
TOWER = [[(-0.05, -0.08), (-0.05, 0.05), (0, 0.09), (0.05, 0.05), (0.05, -0.08)], [(-0.08, -0.08), (0.08, -0.08)], [(-0.01, -0.03), (-0.01, 0.02)]]
ROOF = [[(-0.09, 0.0), (0, 0.08), (0.09, 0.0)], [(-0.065, 0.0), (-0.065, -0.08), (0.065, -0.08), (0.065, 0.0)]]
PIG = [[(-0.1, 0.0), (-0.06, 0.055), (0.05, 0.05), (0.1, 0.01), (0.1, -0.02), (0.04, -0.04), (-0.07, -0.035), (-0.1, 0.0)], [(-0.055, -0.035), (-0.055, -0.08)], [(0.04, -0.04), (0.04, -0.08)], [(0.05, 0.05), (0.075, 0.08)]]


def signpost():
    s = Shape(121)
    s.round("beam", [(0, -0.4, 0), (0.02, 1.2, 0), (0.05, 2.5, 0.02)], [0.11, 0.095, 0.08], sides=7, cap="endgrain", rough=0.06)
    for y, yaw, long, picture in ((2.15, 0.25, 1.15, TOWER), (1.78, 2.6, 0.95, ROOF)):
        board = Shape(int(s.random.integers(1e6)))
        board.box("planks", (long, 0.24, 0.05), (long / 2, 0, 0.09), tint=1.0)
        board.box("planks", (0.17, 0.17, 0.05), (long, 0, 0.09), turned(roll=math.pi / 4), tint=1.0)
        for side in (-1, 1):
            _carve(board, [[(x * 1.15, y * 1.15) for x, y in line] for line in picture], (long * 0.55, 0, 0.09 + side * 0.028))
        s.place(board, (0.03, y, 0), turned(yaw))
    s.blob("rubble", (0.2, 0.05, 0.16), (0.24, 0.17, 0.2)), s.blob("rubble", (-0.2, 0.03, 0.1), (0.2, 0.14, 0.18))
    return s


def stone_wall():
    """Eight meters of dry field wall."""
    s = Shape(122)
    for row in range(4):
        x = -4.0
        while x < 4.0:
            wide = s.between(0.28, 0.62)
            deep = 0.62 - row * 0.07
            if row < 3 or s.random.random() > 0.25:
                s.box("rubble", (min(wide, 4 - x) + 0.01, 0.27, deep), (x + min(wide, 4 - x) / 2, 0.1 + row * 0.24, s.between(-0.03, 0.03)),
                      turned(s.between(-0.06, 0.06), roll=s.between(-0.04, 0.04)), bevel=0.06, tint=s.between(0.75, 1.08))
            x += wide
    return s


def lantern_post():
    s = Shape(123)
    s.box("beam", (0.13, 2.7, 0.13), (0, 1.3, 0), tint=0.9)
    s.beam((0, 2.5, 0), (0, 2.5, 0.62), 0.09), s.beam((0, 2.1, 0), (0, 2.46, 0.4), 0.06)
    s.round("iron", [(0, 2.45, 0.55), (0, 2.32, 0.55)], 0.01, sides=4)
    s.box("glow", (0.13, 0.19, 0.13), (0, 2.16, 0.55), bevel=0)
    for a in (-1, 1):
        for b in (-1, 1):
            s.box("iron", (0.025, 0.25, 0.025), (a * 0.08, 2.17, 0.55 + b * 0.08), bevel=0)
    s.box("iron", (0.22, 0.03, 0.22), (0, 2.3, 0.55), bevel=0.005), s.box("iron", (0.2, 0.03, 0.2), (0, 2.04, 0.55), bevel=0.005)
    s.box("rubble", (0.5, 0.25, 0.5), (0, 0.05, 0), bevel=0.05)
    return s


def washing_line():
    s = Shape(124)
    for side in (-1, 1):
        s.round("beam", [(side * 2.4, -0.3, 0), (side * 2.45, 2.0, 0)], 0.05, sides=6, cap="endgrain")
    hang = lambda x: 1.95 - 0.22 * (1 - (x / 2.4) ** 2)
    s.round("rope", [(x, hang(x), 0) for x in np.linspace(-2.4, 2.4, 11)], 0.012, sides=4)
    for x, wide, tall, tint in ((-1.5, 0.8, 0.95, 1.15), (-0.4, 0.6, 0.7, 0.85), (0.6, 0.9, 1.05, 1.25), (1.65, 0.5, 0.6, 0.95)):
        grid = [[(x + (i / 6 - 0.5) * wide, hang(x + (i / 6 - 0.5) * wide) - tall * j / 5, 0.05 * math.sin(i * 1.7) * j / 5 + 0.05 * j / 5) for j in range(6)] for i in range(7)]
        s.sheet("canvas", grid, tint)
    return s


def barrels():
    s = Shape(125)
    barrel(s, (-0.32, 0, 0)), barrel(s, (0.34, 0, 0.12), 0.8, 0.28), barrel(s, (0.05, 0, -0.55), 0.9, 0.31)
    return s


def crates():
    s = Shape(126)
    crate(s, (-0.35, 0, 0), 0.66, 0.1), crate(s, (0.42, 0, 0.1), 0.6, -0.25), crate(s, (-0.2, 0.66, 0.02), 0.5, 0.4)
    return s

"""Buildings of the human hamlets: oak frames, daub walls, and roofs of split shingles or straw."""
import math

import numpy as np

from shape import Shape, noise, turned

WALL = 0.24


def shingles(s, width, low, high, depth_low, depth_high, front, missing=0.0, course=0.3):
    """One slope of split-oak shingles, from its eave to its ridge. `front` is 1 or -1 along z."""
    run, rise = depth_low - depth_high, high - low
    length = math.hypot(run, rise)
    pitch = math.atan2(rise, run)
    rows = max(2, round(length / course))
    step = length / rows
    way = np.array([0, math.sin(pitch), -math.cos(pitch) * front])
    out = np.array([0, math.cos(pitch), math.sin(pitch) * front])
    base = np.array([0, low, depth_low * front])
    # Boards under the shingles, so that a missing one shows wood and not sky.
    s.quad("beam", [base + (-width / 2, 0, 0), base + (width / 2, 0, 0), base + way * length + (width / 2, 0, 0), base + way * length + (-width / 2, 0, 0)], out, 0.5)
    s.quad("planks", [base + (-width / 2, 0, 0) - out * 0.05, base + (width / 2, 0, 0) - out * 0.05, base + way * length + (width / 2, 0, 0) - out * 0.05,
                      base + way * length + (-width / 2, 0, 0) - out * 0.05], -out, 0.55)
    for row in range(rows):
        x = -width / 2 - s.between(0, 0.12)
        while x < width / 2:
            wide = s.between(0.17, 0.33)
            end = min(x + wide, width / 2 + 0.03)
            if end - x > 0.06 and s.random.random() > missing:
                slip = s.between(-0.035, 0.03)
                lift = s.between(0.018, 0.04)
                a = base + way * (row * step - 0.05 + slip)
                b = base + way * ((row + 1) * step + 0.07)
                gap = 0.006
                corners = [a + out * (lift + 0.03) + (x + gap, 0, 0), a + out * (lift + 0.03) + (end - gap, 0, 0),
                           b + out * 0.018 + (end - gap, 0, 0), b + out * 0.018 + (x + gap, 0, 0)]
                tint = s.between(0.66, 1.1) * np.array([1, s.between(0.96, 1.03), s.between(0.9, 1.0)])
                s.quad("planks", corners, out, tint, grain=way, cells=9)
                under = [c - out * 0.03 for c in corners[:2]]
                s.quad("planks", [under[0], under[1], corners[1], corners[0]], -way, tint * 0.75, grain=out, cells=9)
                for i, j, sign in ((0, 3, -1), (1, 2, 1)):
                    s.quad("planks", [corners[i] - out * 0.03, corners[i], corners[j], corners[j] - out * 0.02], (sign, 0, 0), tint * 0.7, grain=way, cells=9)
            x = end


def straw(s, width, low, high, depth_low, depth_high, front, thick=0.3, courses=3):
    """One slope of thatch, laid in deep, ragged courses."""
    run, rise = depth_low - depth_high, high - low
    pitch = math.atan2(rise, run)
    length = math.hypot(run, rise)
    way = np.array([0, math.sin(pitch), -math.cos(pitch) * front])
    out = np.array([0, math.cos(pitch), math.sin(pitch) * front])
    base = np.array([0, low, depth_low * front])
    n = max(6, round(width / 0.35))
    for course in range(courses):
        start, end = length * course / courses - 0.18, length * (course + 1) / courses + 0.1
        lift = thick * (1.0 if course == 0 else 0.62)
        grid = np.zeros((n + 1, 6, 3))
        for i in range(n + 1):
            x = (i / n - 0.5) * width
            ragged = 0.07 * float(noise([[x * 2.1, course * 5.0, front * 3.0]], s.seed)[0]) + s.between(-0.03, 0.03)
            # Rounded over at the lower edge, then flat to the course above.
            for j, (along, up) in enumerate(((0.0, 0.0), (0.015, 0.55), (0.06, 0.88), (0.16, 1.0), (0.6, 0.72), (1.0, 0.4))):
                at = start + (end - start) * along + ragged * (1 - along)
                hump = 0.025 * float(noise([[x * 1.3, along * 3 + course * 7, 1.0]], s.seed)[0])
                grid[i, j] = base + way * at + out * (lift * up + hump) + (x, 0, 0)
        tint = s.between(0.92, 1.06) * np.array([1.25, 1.08, 0.78])
        s.sheet("thatch", grid, tint)
        for i, sign in ((0, -1), (n, 1)):
            edge = grid[i]
            foot = np.array([edge[0], edge[-1] - out * (lift * 0.4 + 0.1)])
            for j in range(5):
                a, b = edge[j], edge[j + 1]
                below = lambda p: p - out * max(0.02, (p - foot[0]).dot(out))
                s.quad("thatch", [below(a), below(b), b, a], (sign, 0, 0), tint * 0.6, grain=way, cells=9)
    s.quad("thatch", [base + (-width / 2, 0, 0), base + (width / 2, 0, 0), base + way * length + (width / 2, 0, 0), base + way * length + (-width / 2, 0, 0)], -out, 0.4)


def chimney(s, at, height, wide=1.1, deep=0.95, base=0.0, pot=True):
    """A stack of field stone that narrows as it climbs."""
    x, z = at
    y = base
    while y < height - 0.25:
        tall = min(s.between(0.42, 0.6), height - 0.25 - y)
        share = (y - base) / max(height - base, 0.1)
        size = 1.0 - 0.22 * share
        s.box("rubble", (wide * size, tall, deep * size), (x, y + tall / 2, z), turned(s.between(-0.02, 0.02)), bevel=0.05, tint=s.between(0.85, 1.05), hide="-y")
        y += tall
    s.box("rubble", (wide * 0.95, 0.16, deep * 0.95), (x, height - 0.17, z), bevel=0.04, tint=0.95)
    s.box("rubble", (wide * 0.72, 0.12, deep * 0.72), (x, height - 0.04, z), bevel=0.03, tint=0.4)
    if pot:
        for side in (-1, 1):
            s.box("rubble", (0.12, 0.26, deep * 0.7), (x + side * wide * 0.3, height + 0.08, z), bevel=0.03, tint=0.8)


def door(s, at, face, wide=1.05, tall=1.95, tint=0.8, open_by=0.0, step=True):
    """A plank door in a heavy frame. `face` is the way it looks, as a yaw."""
    d = Shape(int(s.random.integers(1e6)))
    for side in (-1, 1):
        d.box("beam", (0.16, tall + 0.1, 0.2), (side * (wide / 2 + 0.08), tall / 2 + 0.05, 0.05), tint=0.8)
    d.box("beam", (wide + 0.55, 0.2, 0.24), (0, tall + 0.14, 0.06), tint=0.85)
    leaf = Shape(int(s.random.integers(1e6)))
    boards = 5
    for i in range(boards):
        w = wide / boards
        leaf.box("planks", (w - 0.012, tall - s.between(0, 0.03), 0.05), ((i + 0.5) * w, tall / 2, 0), tint=tint * s.between(0.85, 1.12), bevel=0.008)
    for y in (0.35, tall - 0.4):
        leaf.box("iron", (wide * 0.82, 0.07, 0.02), (wide * 0.42, y, 0.035), tint=0.9, bevel=0.005)
        leaf.box("planks", (wide * 0.9, 0.12, 0.04), (wide / 2, y, -0.045), tint=tint * 0.8)
    leaf.round("iron", [(wide * 0.86, 1.0, 0.03), (wide * 0.86, 0.98, 0.09), (wide * 0.86, 0.86, 0.09), (wide * 0.86, 0.84, 0.03)], 0.012, sides=5)
    d.place(leaf, (-wide / 2, 0.02, 0.0), turned(-open_by))
    d.quad("dark", [(-wide / 2, 0, -0.1), (wide / 2, 0, -0.1), (wide / 2, tall, -0.1), (-wide / 2, tall, -0.1)], (0, 0, 1), cells=9)
    if step:
        d.box("rubble", (wide + 0.5, 0.2, 0.55), (0, -0.04, 0.38), turned(s.between(-0.05, 0.05)), bevel=0.05, tint=0.95)
    s.place(d, at, turned(face))


def window(s, at, face, wide=0.75, tall=0.8, lit=True, shutters=True):
    d = Shape(int(s.random.integers(1e6)))
    d.quad("glow" if lit else "dark", [(-wide / 2, -tall / 2, 0.0), (wide / 2, -tall / 2, 0.0), (wide / 2, tall / 2, 0.0), (-wide / 2, tall / 2, 0.0)], (0, 0, 1), cells=9)
    for side in (-1, 1):
        d.box("beam", (0.1, tall + 0.2, 0.16), (side * (wide / 2 + 0.05), 0, 0.05), tint=0.85)
        d.box("beam", (wide + 0.34, 0.11 if side > 0 else 0.13, 0.17 if side > 0 else 0.24), (0, side * (tall / 2 + 0.06), 0.06), tint=0.85)
        if shutters:
            swing = s.between(0.15, 0.5)
            leaf = Shape(int(s.random.integers(1e6)))
            for i in range(3):
                leaf.box("planks", (wide / 6 - 0.01, tall, 0.035), (side * (i + 0.5) * wide / 6, 0, 0), tint=s.between(0.75, 1.0), bevel=0.006)
            for y in (-tall * 0.3, tall * 0.3):
                leaf.box("planks", (wide * 0.46, 0.07, 0.03), (side * wide * 0.25, y, 0.03), tint=0.75)
            d.place(leaf, (side * (wide / 2 + 0.1), 0, 0.12), turned(-side * swing))
    d.box("beam", (0.05, tall, 0.05), (0, 0, 0.03), tint=0.8)
    d.box("beam", (wide, 0.05, 0.05), (0, 0.02, 0.03), tint=0.8)
    s.place(d, at, turned(face))


def frame_wall(s, length, height, base, openings, braces=True, infill="daub"):
    """A timber wall along x, facing +z, with its middle at the origin. Openings are (x, width)."""
    w = Shape(int(s.random.integers(1e6)))
    bays = max(2, round(length / 1.7))
    xs = [(-0.5 + i / bays) * length for i in range(bays + 1)]
    mid = base + height * 0.52
    top = base + height
    blocked = lambda x: any(abs(x - o) < half / 2 + 0.12 for o, half in openings)
    w.box(infill, (length - 0.1, height, WALL * 0.6), (0, base + height / 2, -0.02), bevel=0, tint=1.0 if infill == "daub" else 0.8, hide="-y+y", grain="y")
    w.beam((-length / 2, base + 0.09, 0.03), (length / 2, base + 0.09, 0.03), 0.2, WALL, tint=0.8)
    w.beam((-length / 2 - 0.12, top - 0.08, 0.03), (length / 2 + 0.12, top - 0.08, 0.03), 0.2, WALL, tint=0.9)
    for i, x in enumerate(xs):
        if blocked(x) and 0 < i < bays:
            continue
        thick = 0.22 if i in (0, bays) else 0.16
        w.box("beam", (thick, height - 0.2, WALL + 0.02), (x + s.between(-0.02, 0.02), base + height / 2, 0.03), turned(roll=s.between(-0.012, 0.012)), tint=s.between(0.78, 1.0), hide="-y+y")
    for a, b in zip(xs, xs[1:]):
        if blocked((a + b) / 2) or blocked(a + 0.3) or blocked(b - 0.3):
            continue
        w.beam((a, mid, 0.04), (b, mid + s.between(-0.02, 0.02), 0.04), 0.13, WALL * 0.8, tint=s.between(0.78, 0.98))
        if braces and (a == xs[0] or b == xs[-1]):
            left = a == xs[0]
            foot, head = (b, a) if left else (a, b)
            w.beam((foot, base + 0.18, 0.035), (head, mid, 0.035), 0.12, WALL * 0.75, tint=0.85)
    return w


def house(width, depth, walls, rise, seed, roof="shingles", over=0.45, doors=((0.0, 0),), windows=(), stack=None,
          lit=True, missing=0.0, gable="planks", plinth=0.42, infill="daub", sag=0.07, open_front=False):
    """A one-room house. Doors are (x, face) and windows (x, face, height), with faces numbered from the
    front: 0 is +z, 1 is +x, 2 is -z, and 3 is -x."""
    s = Shape(seed)
    half_w, half_d = width / 2, depth / 2
    top = plinth + walls
    sides = [(width, half_d, 0.0), (depth, half_w, math.pi / 2), (width, half_d, math.pi), (depth, half_w, -math.pi / 2)]
    openings = {f: [(x, 1.4) for x, face in doors if face == f] + [(x, 1.1) for x, face, _ in windows if face == f] for f in range(4)}
    for face, (length, away, yaw) in enumerate(sides):
        turn = turned(yaw)
        x = -length / 2 - 0.1
        while x < length / 2 + 0.05:
            wide = min(s.between(0.6, 1.1), length / 2 + 0.1 - x)
            at = turn @ np.array([x + wide / 2, plinth / 2 - 0.2, away + 0.05])
            s.box("rubble", (wide + 0.02, plinth + 0.4, 0.42), at, turn, bevel=0.06, tint=s.between(0.82, 1.05), hide="-y")
            x += wide
        if open_front and face == 0:
            for x in np.linspace(-length / 2, length / 2, max(3, round(length / 3) + 1)):
                s.place(_post(s, walls), turn @ np.array([x, plinth, away]))
            s.beam(turn @ np.array([-length / 2, top - 0.1, away]), turn @ np.array([length / 2, top - 0.1, away]), 0.24, tint=0.9)
            continue
        s.place(frame_wall(s, length, walls, plinth, openings[face], infill=infill), turn @ np.array([0, 0, away]), turn)
    if open_front:
        s.quad("soil", [(-half_w, plinth, half_d), (half_w, plinth, half_d), (half_w, plinth, -half_d), (-half_w, plinth, -half_d)], (0, 1, 0), 0.8)
    for x, face in doors:
        _, away, yaw = sides[face]
        door(s, turned(yaw) @ np.array([x, plinth, away + 0.1]), yaw, tall=min(1.95, walls - 0.25))
    for x, face, height in windows:
        _, away, yaw = sides[face]
        window(s, turned(yaw) @ np.array([x, plinth + height, away + 0.09]), yaw, lit=lit)
    # Gables, of upright boards cut to the line of the roof.
    slope = rise / half_d
    for side in (-1, 1):
        x = side * (half_w - 0.02)
        z = -half_d
        while z < half_d:
            wide = s.between(0.17, 0.27)
            middle = min(z + wide / 2, half_d)
            tall = rise * (1 - abs(middle) / half_d) - 0.05
            if tall > 0.12:
                s.box(gable, (0.06, tall, wide - 0.012), (x + side * s.between(0, 0.015), top + tall / 2, middle), tint=s.between(0.75, 1.08) if gable == "planks" else 1.0, bevel=0.008, grain="y", hide="-y")
            z += wide
        s.beam((x + side * 0.05, top + rise * 0.45, -half_d * 0.55), (x + side * 0.05, top + rise * 0.45, half_d * 0.55), 0.14, 0.12, tint=0.85)
        s.box("beam", (0.14, rise * 0.95, 0.16), (x + side * 0.05, top + rise * 0.47, 0), tint=0.85)
        for front in (-1, 1):
            s.beam((side * (half_w + over - 0.04), top - over * slope + 0.02, front * (half_d + over)), (side * (half_w + over - 0.04), top + rise + 0.06, 0), 0.07, 0.2, tint=0.9)
    long = width + over * 2
    low, high = top - over * slope, top + rise
    for front in (-1, 1):
        for x in np.arange(-half_w + 0.25, half_w, 0.85):
            s.beam((x, low + 0.02, front * (half_d + over - 0.06)), (x, top + slope * 0.4 - 0.06, front * (half_d - 0.4)), 0.09, 0.12, tint=0.8)
        if roof == "shingles":
            shingles(s, long, low + 0.08, high + 0.08, half_d + over, 0.0, front, missing)
        else:
            straw(s, long, low + 0.06, high + 0.06, half_d + over, 0.0, front)
    if roof == "shingles":
        for front in (-1, 1):
            x = -long / 2
            while x < long / 2:
                wide = min(s.between(0.7, 1.3), long / 2 - x)
                s.box("planks", (wide - 0.015, 0.035, 0.22), (x + wide / 2, high + 0.09, front * 0.085), turned(pitch=front * 0.62), tint=s.between(0.7, 0.95), bevel=0.006, grain="x")
                x += wide
    else:
        path = [(x, high + 0.2 + 0.02 * math.sin(x * 3), 0) for x in np.linspace(-long / 2 - 0.03, long / 2 + 0.03, 12)]
        s.round("thatch", path, 0.27, sides=8, tint=1.0, cap="thatch", rough=0.12, squash=0.8)
        for x in np.arange(-long / 2 + 0.4, long / 2, 0.75):
            for front in (-1, 1):
                s.beam((x - 0.18, high - 0.12, front * 0.42), (x + 0.18, high + 0.48, -front * 0.06), 0.045, tint=0.9)
    if stack:
        x, z, tall = stack
        chimney(s, (x, z), top + rise + tall, base=0.0 if abs(x) > half_w or abs(z) > half_d else top)
    # Nothing old is straight.
    crown = top + rise

    def settle(p):
        p = p.copy()
        up = np.clip((p[:, 1] - top) / rise, 0, 1)
        p[:, 1] -= sag * up * np.cos(np.clip(p[:, 0] / long, -0.5, 0.5) * math.pi) * (p[:, 1] < crown + 0.6)
        lean = np.clip(p[:, 1] / crown, 0, 1.2)
        p[:, 0] += 0.035 * noise(p * 0.45, seed) * lean
        p[:, 2] += 0.035 * noise(p * 0.45 + 40, seed) * lean
        return p

    s.bend(settle)
    return s


def _post(s, tall):
    p = Shape(int(s.random.integers(1e6)))
    p.box("beam", (0.24, tall, 0.24), (0, tall / 2, 0), tint=0.9)
    for side in (-1, 1):
        p.beam((0, tall - 0.75, 0), (side * 0.6, tall - 0.12, 0), 0.12, tint=0.85)
    return p


def woodpile(s, at, yaw, long=2.2, tall=1.1):
    p = Shape(int(s.random.integers(1e6)))
    y = 0.09
    while y < tall:
        x = -long / 2 + s.between(0, 0.1)
        while x < long / 2:
            r = s.between(0.065, 0.1)
            p.round("bark", [(x, y, -0.24 + s.between(-0.03, 0.03)), (x, y, 0.26 + s.between(-0.04, 0.05))], r, sides=6, cap="endgrain", start_cap=False)
            x += r * 2.05
        y += 0.165
    for side in (-1, 1):
        p.box("beam", (0.08, tall + 0.2, 0.08), (side * (long / 2 + 0.08), tall / 2 + 0.1, 0.0))
    s.place(p, at, turned(yaw))


def barrel(s, at, tall=0.85, r=0.3):
    x, y, z = at
    s.round("planks", [(x, y + tall * t, z) for t in (0, 0.2, 0.5, 0.8, 1)], [r * 0.82, r * 0.96, r, r * 0.96, r * 0.82], sides=11, cap="planks", tint=0.85, start_cap=False)
    for t in (0.12, 0.35, 0.65, 0.88):
        grow = 0.82 + 0.18 * (1 - (2 * t - 1) ** 2) + 0.03
        s.round("iron", [(x, y + tall * t - 0.025, z), (x, y + tall * t + 0.025, z)], r * grow, sides=11)


def crate(s, at, size=0.6, yaw=0.0):
    c = Shape(int(s.random.integers(1e6)))
    c.box("planks", (size * 0.94, size * 0.94, size * 0.94), (0, size / 2, 0), tint=0.7, bevel=0)
    for a in (-1, 1):
        for b in (-1, 1):
            c.box("planks", (0.07, size, 0.07), (a * size / 2, size / 2, b * size / 2), tint=0.95)
            c.box("planks", (size, 0.07, 0.07), (0, size / 2 + a * (size / 2 - 0.03), b * size / 2), tint=0.95)
            c.box("planks", (0.07, 0.07, size), (b * size / 2, size / 2 + a * (size / 2 - 0.03), 0), tint=0.95)
    s.place(c, at, turned(yaw))


def bench(s, at, yaw, long=1.4):
    b = Shape(int(s.random.integers(1e6)))
    b.box("planks", (long, 0.06, 0.32), (0, 0.44, 0), tint=0.95)
    for side in (-1, 1):
        b.box("beam", (0.08, 0.42, 0.28), (side * (long / 2 - 0.2), 0.21, 0))
    s.place(b, at, turned(yaw))


# Models

def swineherd_house():
    s = house(8.4, 6.2, 2.15, 2.5, 3, roof="thatch", doors=((-0.6, 0),), windows=((2.2, 0, 1.25), (0.8, 1, 1.25), (-1.5, 2, 1.25)), stack=(-4.62, -0.3, 0.75))
    woodpile(s, (2.3, 0, -3.65), math.pi)
    bench(s, (1.05, 0.0, 3.75), 0.0)
    barrel(s, (-3.4, 0, 3.75))
    return s


def smokehouse():
    """Its door is gone, torn off, so the dark inside shows."""
    s = house(4.6, 4.4, 2.0, 1.75, 8, doors=(), windows=(), missing=0.07, infill="planks", plinth=0.5, over=0.35, sag=0.1)
    wide, tall = 1.15, 1.95
    s.box("dark", (wide, tall, 0.2), (0, 0.5 + tall / 2, 2.2), bevel=0)
    for side in (-1, 1):
        s.box("beam", (0.18, tall + 0.1, 0.24), (side * (wide / 2 + 0.09), 0.5 + tall / 2, 2.29), tint=0.8)
    s.box("beam", (wide + 0.6, 0.2, 0.26), (0, 0.5 + tall + 0.1, 2.3), tint=0.85)
    # What's left of the hinge side, splintered.
    for i, h in enumerate((1.5, 0.9, 0.35)):
        s.box("planks", (0.09, h, 0.05), (-wide / 2 + 0.05 + i * 0.09, 0.5 + tall - h / 2, 2.34), turned(roll=0.05 * i), tint=0.95)
    s.box("rubble", (1.7, 0.22, 0.6), (0, 0.32, 2.6), bevel=0.05)
    s.box("rubble", (1.9, 0.2, 0.7), (0.1, 0.06, 3.0), bevel=0.05)
    return s


def smokehouse_chimney():
    s = Shape(9)
    chimney(s, (0, 0), 7.4, wide=1.25, deep=1.2)
    return s


def cottage_shingled():
    s = house(7.4, 5.6, 2.2, 2.7, 21, doors=((0.9, 0),), windows=((-1.7, 0, 1.25), (0.0, 1, 1.25), (1.6, 2, 1.25)), stack=(2.2, -0.9, 0.9), missing=0.02)
    barrel(s, (-3.2, 0, 3.4)), crate(s, (3.1, 0, 3.45), yaw=0.3)
    return s


def cottage_thatched():
    s = house(6.8, 5.4, 2.05, 2.6, 34, roof="thatch", doors=((-1.0, 0),), windows=((1.3, 0, 1.2), (-0.6, 3, 1.2)), stack=(3.75, 0.0, 0.8))
    woodpile(s, (-3.0, 0, 3.2), 0.0, long=1.5, tall=0.9)
    return s


def longhouse():
    s = house(12.5, 6.8, 2.5, 3.3, 47, doors=((-1.2, 0), (3.4, 2)), windows=((2.2, 0, 1.4), (4.6, 0, 1.4), (-4.4, 0, 1.4), (0.0, 1, 1.4), (-2.6, 2, 1.4)), stack=(-6.75, 0.6, 0.9), missing=0.015)
    bench(s, (0.6, 0, 3.95), 0.0, 1.8), barrel(s, (-5.4, 0, 3.95)), barrel(s, (-4.8, 0, 4.0), 0.75, 0.27)
    return s


def hall():
    """The town's meeting hall, and its biggest roof."""
    s = house(16.0, 8.6, 3.2, 4.6, 55, doors=((0.0, 0),), windows=((3.0, 0, 1.8), (-3.0, 0, 1.8), (6.0, 0, 1.8), (-6.0, 0, 1.8), (1.9, 1, 1.8), (-1.9, 3, 1.8)), stack=(-4.0, -1.4, 0.9), over=0.7, plinth=0.7, sag=0.12)
    # A porch over the door.
    porch = Shape(56)
    for side in (-1, 1):
        porch.place(_post(porch, 2.7), (side * 1.5, 0.1, 2.0))
        shingles(porch, 2.7, 2.75, 3.95, 1.95, 0.0, side)
    s.place(porch, (0, 0, 4.4), turned(math.pi / 2) @ np.diag([1, 1, 1]))
    s.box("rubble", (3.4, 0.5, 1.6), (0, 0.18, 5.1), bevel=0.06, hide="-y")
    return s


def barn():
    s = house(11.0, 6.6, 2.9, 3.2, 63, roof="thatch", doors=(), windows=(), open_front=True, infill="planks", plinth=0.25, sag=0.11)
    for x, z, y in ((-3.6, -1.2, 0.2), (-2.4, -1.9, 0.2), (-3.0, -1.6, 1.1)):
        s.blob("thatch", (x, y + 0.55, z), (1.0, 0.65, 0.85), rough=0.12, tint=np.array([1.35, 1.15, 0.8]))
    crate(s, (3.6, 0.25, -1.6), 0.7, 0.2), barrel(s, (2.6, 0.25, -2.2)), barrel(s, (4.4, 0.25, -0.6))
    return s


def granary():
    """Raised on staddle stones, to keep rats and wild pigs out. It's where the acorns go."""
    s = house(5.2, 4.4, 2.2, 2.3, 71, doors=((0.0, 0),), windows=(), infill="planks", plinth=0.0)
    s.bend(lambda p: p + (0, 0.95, 0))
    s.box("planks", (5.5, 0.12, 4.7), (0, 0.9, 0), tint=0.8)
    for x in (-2.2, 0, 2.2):
        for z in (-1.8, 1.8):
            s.round("rubble", [(x, -0.3, z), (x, 0.62, z)], [0.26, 0.17], sides=8)
            s.round("rubble", [(x, 0.62, z), (x, 0.7, z), (x, 0.84, z)], [0.4, 0.38, 0.15], sides=9, cap="rubble")
    for i in range(4):
        s.box("planks", (1.2, 0.07, 0.26), (0, 0.18 + i * 0.22, 3.35 - i * 0.25), tint=0.9)
    for side in (-1, 1):
        s.beam((side * 0.55, 0.0, 3.55), (side * 0.55, 0.95, 2.45), 0.08, 0.16)
    return s

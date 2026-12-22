"""Bakes the leaves that far trees wear: a round, grey cluster of the painted leaves.

It's grey so that each tree's own color shows, and its first corner is solid, for trunks and the
hearts of crowns.

    <python with numpy and pillow> tools/art-bake/kit/far_leaves.py
"""
from pathlib import Path

import numpy as np
from PIL import Image

ASSETS = Path(__file__).parents[3] / "assets"
SIZE = 512
# The solid corner's width, and the cluster's radius, as shares of the texture.
CORNER, RADIUS = 0.09, 0.38
# How bright the leaves are on average. Far trees divide by it.
MIDDLE = 0.74

source = Image.open(ASSETS / "nature/textures/Leaves_NormalTree_C.png").convert("RGBA").resize((SIZE // 2, SIZE // 2), Image.LANCZOS)
source = Image.fromarray(np.tile(np.asarray(source), (2, 2, 1)))
random = np.random.default_rng(7)
color, cover = np.zeros((SIZE, SIZE)), np.zeros((SIZE, SIZE))
for layer in range(5):
    spun = np.asarray(source.rotate(random.uniform(0, 360), Image.BICUBIC), float) / 255
    spun = np.roll(spun, random.integers(-60, 60, 2), (0, 1))
    solid = spun[..., 3] > 0.5
    light = spun[..., :3] @ (0.3, 0.6, 0.1)
    # Each layer lies over the last, a little brighter.
    color = np.where(solid, light * (0.7 + 0.12 * layer), color)
    cover = np.maximum(cover, solid)
y, x = (np.mgrid[0:SIZE, 0:SIZE] + 0.5) / SIZE - 0.5
angle = np.arctan2(y, x)
edge = RADIUS * (0.86 + 0.09 * np.sin(angle * 5 + 1) + 0.05 * np.sin(angle * 11))
cover *= np.hypot(x, y) < edge
color = MIDDLE + (color / color[cover > 0].mean() - 1) * 0.32
color = np.where(cover > 0, color, MIDDLE)
corner = int(SIZE * CORNER)
color[:corner, :corner], cover[:corner, :corner] = MIDDLE, 1
pixels = np.dstack([color.clip(0, 1)] * 3 + [cover])
Image.fromarray((pixels * 255).round().astype(np.uint8)).save(ASSETS / "kits/common/Far_Leaves.png", optimize=True)
print(f"covers {cover.mean():.0%}")

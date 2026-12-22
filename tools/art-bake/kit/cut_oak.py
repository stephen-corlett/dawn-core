"""Paints the end of a cut oak: rings around the heart, cracks, and pale sapwood at the edge.

    cut_oak.py <output .png>
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))

from shape import noise  # noqa: E402

SIZE = 1024
v, u = np.mgrid[0:SIZE, 0:SIZE] / SIZE - 0.5
at = np.stack([u.ravel(), v.ravel(), np.zeros(u.size)], 1)
soft = lambda scale, seed: noise(at * scale, seed).reshape(u.shape)
turn = np.arctan2(v, u)
far = np.hypot(u + 0.02, v - 0.015) * (1 + 0.05 * np.sin(turn * 3 + 1) + 0.03 * np.sin(turn * 5)) + 0.008 * soft(9, 1)
rings = 0.5 + 0.5 * np.sin(far * 190 + 2.2 * soft(4, 2))
rings = rings ** 2 * (0.6 + 0.4 * soft(6, 3))
cracks = np.zeros_like(far)
random = np.random.default_rng(5)
for k in range(13):
    a = k / 13 * 2 * np.pi + random.uniform(-0.2, 0.2)
    off = np.angle(np.exp(1j * (turn - a - 0.12 * soft(7, 10 + k)))) * far
    cracks = np.maximum(cracks, np.exp(-(off / 0.0032) ** 2) * (far > random.uniform(0.02, 0.2)) * (far < random.uniform(0.3, 0.46)))
heart = np.array([0.47, 0.31, 0.19])
sap = np.array([0.74, 0.6, 0.41])
edge = np.array([0.2, 0.13, 0.09])
mix = lambda a, b, t: a + (b - a) * np.clip(t, 0, 1)[..., None]
color = mix(heart, sap, (far - 0.06) / 0.33)
color = color * (1 - 0.28 * rings[..., None]) * (1 + 0.1 * soft(3, 4) + 0.06 * soft(40, 5))[..., None]
saw = 0.5 + 0.5 * np.sin((u * 0.94 + v * 0.34) * 260 + soft(5, 6) * 2)
color *= (1 - 0.07 * saw)[..., None]
color = mix(color, edge * 0.5, cracks * 0.85)
color = mix(color, edge, (far - 0.455) / 0.02)
Image.fromarray((np.clip(color, 0, 1) * 255).astype(np.uint8)).save(sys.argv[1])

"""Sets a ground texture's color, and narrows its light and dark so that it doesn't read as gravel from standing
height. settle.py <in.png> <out.jpg> r g b hue range"""
import sys

import numpy as np
from PIL import Image

source, out = sys.argv[1:3]
target, hue, spread = np.array([float(v) for v in sys.argv[3:6]]), float(sys.argv[6]), float(sys.argv[7])
color = np.asarray(Image.open(source).convert("RGB")).astype(float) / 255
light = color.mean(-1, keepdims=True)
color = light.mean() + (light - light.mean()) * spread + (color - light) * hue
color = np.clip(color * target / color.reshape(-1, 3).mean(0), 0, 1)
Image.fromarray((color * 255 + 0.5).astype("u1")).save(out, quality=90)

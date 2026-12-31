"""Packs a ground texture's height into the blue of its shade and roughness map, where a model's map has metal.
pack_height.py <texture, without its _ORM.png>

Heights are ranked, so each level covers as much ground as any other, and a path's edge breaks up evenly."""
import sys

import numpy as np
from PIL import Image

name = sys.argv[1]
packed = np.array(Image.open(f"{name}_ORM.png").convert("RGB"))
height = np.asarray(Image.open(f"{name}_Height.png").convert("L")).astype(float)
rank = height.ravel().argsort(kind="stable").argsort(kind="stable").reshape(height.shape) / height.size
packed[..., 2] = (rank * 255).astype("u1")
Image.fromarray(packed).save(f"{name}_ORM.jpg", quality=92, subsampling=0)

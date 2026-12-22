"""Builds every model in the kits. Name models after the script to build only those.

    <python with numpy> tools/art-bake/kit/build.py [model...]
"""
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))

import buildings  # noqa: E402
import camp  # noqa: E402
import farm  # noqa: E402
import oak  # noqa: E402
import threats  # noqa: E402

KITS = Path(__file__).parents[3] / "assets" / "kits"
SHARED = "../common/"
MATERIALS = {
    "planks": {"texture": SHARED + "Weathered_Planks.jpg"},
    "beam": {"texture": SHARED + "Dark_Oak.jpg"},
    "thatch": {"texture": SHARED + "Old_Thatch.jpg"},
    "daub": {"texture": SHARED + "Lime_Daub.jpg"},
    "rubble": {"texture": SHARED + "Rubble_Stone.jpg"},
    "endgrain": {"texture": SHARED + "Cut_Oak.jpg"},
    "sackcloth": {"texture": SHARED + "Sackcloth.jpg", "both_sides": True},
    "canvas": {"texture": SHARED + "Sackcloth.jpg", "color": (1.35, 1.28, 1.1), "both_sides": True},
    "soil": {"texture": SHARED + "Tilled_Soil.jpg"},
    "bark": {"texture": "../../nature/textures/Bark_TwistedTree.jpg", "color": (0.62, 0.6, 0.58)},
    # Three years of weather turn cut oak grey.
    "old_bark": {"texture": "../../nature/textures/Bark_TwistedTree.jpg", "color": (0.42, 0.78, 1.3)},
    "old_cut": {"texture": SHARED + "Cut_Oak.jpg", "color": (0.62, 0.86, 1.35)},
    "leaves": {"texture": "../../nature/textures/Leaves_TwistedTree_Green.png", "cut": True},
    "bramble": {"texture": "../../nature/textures/Leaves_TwistedTree_Green.png", "color": (0.75, 0.85, 0.7), "cut": True},
    "iron": {"color": (0.075, 0.07, 0.068), "rough": 0.6},
    "paint": {"color": (0.42, 0.06, 0.04), "rough": 0.9},
    "rope": {"color": (0.36, 0.27, 0.15)},
    "cloth_red": {"color": (0.17, 0.035, 0.028), "both_sides": True},
    "dark": {"color": (0.012, 0.009, 0.007)},
    "ash": {"color": (0.09, 0.085, 0.08)},
    "bronze": {"color": (0.38, 0.24, 0.09), "rough": 0.45},
    "glow": {"color": (0.9, 0.5, 0.18), "glow": (1.0, 0.5, 0.16)},
    "ember": {"color": (0.8, 0.2, 0.05), "glow": (1.0, 0.28, 0.05)},
    "leafmass": {"color": (0.045, 0.062, 0.018)},
    "far_wall": {"color": (0.34, 0.33, 0.34)},
    "bone": {"color": (0.52, 0.46, 0.34)},
    "wool": {"color": (0.42, 0.39, 0.32)},
    "pelt": {"color": (0.13, 0.115, 0.1), "both_sides": True},
    "reed": {"color": (0.27, 0.27, 0.1)},
    "water": {"color": (0.018, 0.024, 0.018), "rough": 0.45},
    "char": {"color": (0.022, 0.02, 0.019)},
}
MODELS = {
    "rural_human": {name: getattr(module, name) for module, names in (
        (buildings, ("swineherd_house smokehouse smokehouse_chimney cottage_shingled cottage_thatched longhouse hall barn granary").split()),
        (farm, farm.MODELS)) for name in names},
    "fell": {name: getattr(camp, name) for name in camp.MODELS},
    "oakhallow": {name: getattr(oak, name) for name in oak.MODELS},
    "threats": {name: getattr(threats, name) for name in threats.MODELS},
}


def build(kit, name):
    start = time.time()
    shape = MODELS[kit][name]()
    if name == "far_city":
        shape.shade(reach=30.0, strength=0.5)
    else:
        shape.shade(reach=14.0 if name in oak.HUGE else 2.5)
    shape.write(KITS / kit / f"{name}.gltf", MATERIALS)
    points = [p[0] for group in shape.parts.values() for p in group]


    points = np.concatenate(points)
    size = points.max(0) - points.min(0)
    return f"{kit}/{name}: {shape.triangle_count()} triangles, {size[0]:.1f} x {size[1]:.1f} x {size[2]:.1f} m, {time.time() - start:.0f} s"


if __name__ == "__main__":
    wanted = sys.argv[1:]
    jobs = [(kit, name) for kit, models in MODELS.items() for name in models if not wanted or name in wanted]
    with ProcessPoolExecutor(min(6, len(jobs))) as pool:
        for line in pool.map(build, *zip(*jobs)):
            print(line, flush=True)

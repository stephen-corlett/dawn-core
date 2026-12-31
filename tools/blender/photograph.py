"""Photographs what's in a Blender file, in a few seconds.

    blender -b <file.blend> --python-exit-code 1 -P tools/blender/photograph.py -- <folder>/<name> [model or view ...]

A model is photographed alone, from the front and from behind. A camera named `view_...` takes its own picture, and
shows whatever the file shows. Name neither to use every such camera, or every model if there are no cameras.
"""
import math
import sys

import bpy
from mathutils import Euler, Vector

start, *wanted = sys.argv[sys.argv.index("--") + 1 :]
scene = bpy.context.scene
scene.render.engine = "BLENDER_EEVEE"
models = {c.name: c for c in bpy.data.collections if "sent_to" in c}
views = {o.name.removeprefix("view_"): o for o in bpy.data.objects if o.type == "CAMERA" and o.name.startswith("view_")}
wanted = wanted or list(views) or list(models)
if missing := [n for n in wanted if n not in views and n not in models]:
    sys.exit(f"No such model or view: {', '.join(missing)}. This file has {', '.join(sorted({*models, *views}))}")


def take(name, camera, size):
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = size
    scene.render.filepath = f"{start}_{name}.png"
    bpy.ops.render.render(write_still=True)


for name in (n for n in wanted if n in views):
    take(name, views[name], (620, 800))

camera = bpy.data.objects.new("photographer", bpy.data.cameras.new("photographer"))
scene.collection.objects.link(camera)
camera.data.angle, camera.data.clip_end = math.radians(35), 2000
for name in (n for n in wanted if n not in views):
    for other in models.values():
        other.hide_render = other.name != name
    corners = [o.matrix_world @ Vector(c) for o in models[name].all_objects if o.type == "MESH" for c in o.bound_box]
    low, high = (Vector(map(pick, zip(*corners))) for pick in (min, max))
    middle, reach = (low + high) / 2, (high - low).length / 2
    for side, turn in (("front", 35), ("back", 215)):
        camera.rotation_euler = Euler((math.radians(74), 0, math.radians(turn)))
        camera.location = middle + camera.rotation_euler.to_matrix() @ Vector((0, 0, reach / math.sin(camera.data.angle / 2)))
        take(f"{name}_{side}", camera, (800, 700))

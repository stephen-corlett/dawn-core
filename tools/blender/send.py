"""Sends models and clips from a Blender file to the game.

    blender -b <file.blend> --python-exit-code 1 -P tools/blender/send.py -- [--to <assets folder>] [model ...]

Every collection with a `sent_to` property is one model, and an armature with a `clips_to` property sends the file's
actions. The game asks for clips by number, so its `clips` property lists them in order, and new ones go on the end.
Pictures are never copied. A model points at the same files in `assets/` as the Blender file does.
"""
import json
import os
import re
import struct
import sys
from pathlib import Path

import bpy

wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
home = Path(bpy.data.filepath).resolve().parent.parent / "assets"
assets = home
if wanted[:1] == ["--to"]:
    assets, wanted = Path(wanted[1]).resolve(), wanted[2:]
models = {c.name: c for c in bpy.data.collections if "sent_to" in c}
rigs = {Path(o["clips_to"]).name: o for o in bpy.data.objects if o.type == "ARMATURE" and "clips_to" in o}
if missing := set(wanted) - set(models) - {"clips"}:
    sys.exit(f"No such model here: {', '.join(sorted(missing))}. This file has {', '.join(sorted(models))}")


def rest():
    """Stands everything where the game expects it: shown, in its rest pose, and each model at its own origin."""
    for o in bpy.data.objects:
        o.hide_viewport = False
        o.hide_set(False)
        if o.type == "ARMATURE":
            o.data.pose_position = "REST"
            if o.animation_data:
                o.animation_data.action = None
        if o.name.startswith("stand_"):
            o.matrix_world.identity()
    bpy.context.view_layer.update()


def tint(material):
    """The color a material multiplies its texture by. Blender's exporter stops it at 1, and ours goes over."""
    for node in material.node_tree.nodes if material.node_tree else ():
        if node.label == "Color Factor":
            return [round(v, 4) for v in next(s for s in node.inputs if s.identifier == "B_Color").default_value]


def opened(path):
    whole = path.read_bytes()
    size = struct.unpack("<I", whole[12:16])[0]
    return json.loads(whole[20 : 20 + size]), whole[28 + size :]


def held(about, data, index):
    """The bytes of one accessor."""
    view = about["bufferViews"][about["accessors"][index]["bufferView"]]
    return data[view.get("byteOffset", 0) :][: view["byteLength"]]


def tidy(about, data, folder):
    """Puts right what Blender's exporter changes: tints, pictures, vertex colors, and layers that hold nothing."""
    pictures = {Path(i.name).stem: i for i in bpy.data.images if i.source == "FILE"}
    for image in about.get("images", []):
        file = Path(bpy.path.abspath(pictures[Path(image["name"]).stem].filepath)).resolve()
        if not file.is_relative_to(home):
            sys.exit(f"{file} is outside {home}, so the game can't read it. Save the picture there first.")
        image.clear()
        image["uri"] = Path(os.path.relpath(assets / file.relative_to(home), folder)).as_posix()
    for look in about.get("materials", []):
        if color := tint(bpy.data.materials[look["name"]]):
            look.setdefault("pbrMetallicRoughness", {})["baseColorFactor"] = color
        look["name"] = re.sub(r"\.\d{3}$", "", look["name"])
    colors = set()
    for part in (p for mesh in about.get("meshes", []) for p in mesh["primitives"]):
        second = part["attributes"].get("TEXCOORD_1")
        # The first number of each pair. Blender gives a layer to every part of a mesh when one part has it.
        if second is not None and not any(held(about, data, second)[i] for i in range(0, about["accessors"][second]["count"] * 8) if i % 8 < 4):
            del part["attributes"]["TEXCOORD_1"]
        colors |= {i for name, i in part["attributes"].items() if name.startswith("COLOR_")}

    # Lay the numbers out again, without the pictures, and with a byte for each channel of a color.
    out, places, views = bytearray(), {}, []
    used = {i for m in about.get("meshes", []) for p in m["primitives"] for i in (*p["attributes"].values(), p["indices"])}
    used |= {s["inverseBindMatrices"] for s in about.get("skins", [])}
    used |= {i for a in about.get("animations", []) for s in a["samplers"] for i in (s["input"], s["output"])}
    for index in sorted(used):
        accessor, part = about["accessors"][index], held(about, data, index)
        view = {k: v for k, v in about["bufferViews"][accessor["bufferView"]].items() if k != "byteStride"}
        if index in colors and accessor["componentType"] == 5123:
            wide = struct.unpack(f"<{accessor['count'] * 4}H", part[: accessor["count"] * 8])
            accessor["componentType"], part = 5121, bytes(round(v / 257) for v in wide)
        views.append({**view, "byteOffset": len(out), "byteLength": len(part)})
        accessor["bufferView"], places[index] = len(views) - 1, len(places)
        out += part + b"\0" * (-len(part) % 4)
    for part in (p for mesh in about.get("meshes", []) for p in mesh["primitives"]):
        part["attributes"] = {k: places[v] for k, v in part["attributes"].items()}
        part["indices"] = places[part["indices"]]
    for skin in about.get("skins", []):
        skin["inverseBindMatrices"] = places[skin["inverseBindMatrices"]]
    for sampler in (s for a in about.get("animations", []) for s in a["samplers"]):
        sampler["input"], sampler["output"] = places[sampler["input"]], places[sampler["output"]]
    about["accessors"] = [about["accessors"][i] for i in sorted(used)]
    about["bufferViews"] = views
    return bytes(out)


def write(path, about, data):
    """Writes text and numbers as two files for a kit, or as one `.glb` for a character."""
    if path.suffix == ".gltf":
        about["buffers"] = [{"uri": f"{path.stem}.bin", "byteLength": len(data)}]
        path.with_suffix(".bin").write_bytes(data)
        path.write_text(json.dumps(about, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
        return
    about["buffers"] = [{"byteLength": len(data)}]
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    head = struct.pack("<III", 0x46546C67, 2, 28 + len(text) + len(data)) + struct.pack("<I4s", len(text), b"JSON")
    path.write_bytes(head + text + struct.pack("<I4s", len(data), b"BIN\0") + data)


def send(path, objects, order=(), **options):
    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    made = path.with_name(f"{path.stem}.sending.glb")
    bpy.ops.export_scene.gltf(filepath=str(made), export_format="GLB", use_selection=True, **options)
    about, data = opened(made)
    made.unlink()
    if "animations" in about:
        about["animations"].sort(key=lambda a: (order.index(a["name"]) if a["name"] in order else len(order), a["name"]))
    write(path, about, tidy(about, data, path.parent))
    print("sent", path)


rest()
for name, collection in models.items():
    if wanted and name not in wanted:
        continue
    objects = {o for o in collection.objects if not o.name.startswith("stand_")}
    objects |= {o.parent for o in objects if o.parent and o.parent.type == "ARMATURE"}
    send(
        assets / collection["sent_to"] / f"{name}{'.glb' if any(o.type == 'ARMATURE' for o in objects) else '.gltf'}", objects,
        export_animations=False, export_vertex_color="ACTIVE", export_all_vertex_colors=False,
        export_tangents=bool(collection.get("tangents")),
    )
for rig in rigs.values():
    if not wanted or "clips" in wanted:
        rig.data.pose_position = "POSE"
        send(
            assets / f"{rig['clips_to']}.glb", [rig], rig.get("clips", "").split(), export_animation_mode="ACTIONS", export_force_sampling=False,
            export_optimize_animation_size=False, export_def_bones=False, export_anim_slide_to_zero=False,
        )

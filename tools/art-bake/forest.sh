#!/bin/bash
# Rebuilds the forest's generated art from forest.json and the Quaternius kit's original files.
#
# Run it from the repository root, with ComfyUI running, and SDXL and its tiling add-on installed:
#   bash tools/art-bake/forest.sh <work folder outside the repository> <ComfyUI folder>
set -eo pipefail

WORK=$1
COMFY=$2
# The last commit with the kit's unchanged files.
KIT=b6d73c1
ASSETS=assets/nature

python=$COMFY/python_embeded/python.exe
"$python" -I tools/art-bake/generate.py tools/art-bake/forest.json "$WORK/generated" \
    "$COMFY/ComfyUI/output"

cargo build --quiet --release --manifest-path tools/art-bake/Cargo.toml
bake=tools/art-bake/target/release/art-bake.exe

mkdir -p "$WORK/kit"
kit_file() {
    git cat-file --filters "$KIT:$ASSETS/$1" > "$WORK/kit/$(basename "$1")"
}

"$bake" recompress "$WORK/generated/ground.png" assets/ground/Painted_Ground_Color.jpg
# A texture whose seed a person hasn't picked yet has no image, so it's skipped.
if [ -f "$WORK/generated/dirt_path.png" ]; then
    "$bake" recompress "$WORK/generated/dirt_path.png" assets/ground/Painted_Dirt_Path_Color.jpg
fi
if [ -f "$WORK/generated/forest_floor.png" ]; then
    "$bake" recompress "$WORK/generated/forest_floor.png" assets/ground/Painted_Forest_Floor_Color.jpg
fi
"$bake" solid 128 128 255 assets/ground/Flat_Normal.jpg
"$bake" solid 0 220 0 assets/ground/Painted_Ground_Roughness.jpg

for n in 1 2 3; do
    kit_file "Rock_Medium_$n.gltf"
    kit_file "Rock_Medium_$n.bin"
    "$bake" triplanar "$WORK/kit/Rock_Medium_$n.gltf" "$WORK/kit/Rock_Medium_$n.bin" \
        "$ASSETS/Rock_Medium_$n.gltf" "$ASSETS/Rock_Medium_$n.bin" "$WORK/generated/stone.png" \
        3.0 2048 "textures/Rock_Medium_${n}_Color.jpg" "$ASSETS/textures/Rock_Medium_${n}_Color.jpg"
done

"$bake" recompress "$WORK/generated/bark_warm.png" "$ASSETS/textures/Bark_NormalTree.jpg"
"$bake" recompress "$WORK/generated/bark_twisted.png" "$ASSETS/textures/Bark_TwistedTree.jpg"

for leaf in Leaf_Pine_C Leaves_NormalTree_C Leaves_TwistedTree_C; do
    kit_file "textures/$leaf.png"
    "$bake" leaves "$WORK/kit/$leaf.png" "$WORK/generated/foliage.png" 1 0.9 0.5 \
        "$ASSETS/textures/$leaf.png"
done

# Copies of the kit's leaves in a color of their own, with the same shapes and brushwork. Each line
# is: name, kit texture, brushwork texture, red, green, blue. One with no color yet is skipped until a
# person picks it from its candidates.
"$python" -I -c '
import json, sys
recipe = json.load(open(sys.argv[1], encoding="utf-8"))
for name, leaf in recipe.get("recolored_leaves", {}).items():
    if leaf["color"] is None:
        print(f"{name} has no color yet", file=sys.stderr)
        continue
    print(name, leaf["kit"], leaf["brushwork"], *leaf["color"])
' tools/art-bake/forest.json | tr -d '\r' | while read -r name kit brushwork red green blue; do
    kit_file "textures/$kit.png"
    "$bake" leaves "$WORK/kit/$kit.png" "$WORK/generated/$brushwork.png" 1 0.9 0.5 \
        "$ASSETS/textures/$name.png" "$red" "$green" "$blue"
done

# Copies of the kit's models that wear those leaves. Each is the kit's .gltf with the leaf texture's
# name swapped, so it shares the original's .bin and bark.
"$python" -I -c '
import json, sys
recipe = json.load(open(sys.argv[1], encoding="utf-8"))
for name, leaf in recipe.get("recolored_leaves", {}).items():
    if leaf["color"] is not None:
        for model in leaf.get("worn_by", []):
            print(model, model + leaf["copy_suffix"], leaf["kit"], name)
' tools/art-bake/forest.json | tr -d '\r' | while read -r model copy kit name; do
    kit_file "$model.gltf"
    "$python" -I -c '
import sys
source, target, kit, name = sys.argv[1:]
text = open(source, "rb").read()
if text.count(kit.encode()) != 2:
    sys.exit(f"{source} should name {kit} twice, as the image name and path")
open(target, "wb").write(text.replace(kit.encode(), name.encode()))
' "$WORK/kit/$model.gltf" "$ASSETS/$copy.gltf" "$kit" "$name"
done

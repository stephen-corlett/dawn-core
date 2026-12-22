#!/bin/bash
# Rebuilds the building materials and every kit model.
#
# Run it from the repository root, with ComfyUI running, and SDXL and its tiling add-on installed:
#   bash tools/art-bake/kit.sh <work folder outside the repository> <ComfyUI folder>
set -eo pipefail

WORK=$1
COMFY=$2
python=$COMFY/python_embeded/python.exe
"$python" -I tools/art-bake/generate.py tools/art-bake/common.json "$WORK" "$COMFY/ComfyUI/output"
"$python" tools/art-bake/kit/cut_oak.py "$WORK/Cut_Oak.png"

cargo build --quiet --release --manifest-path tools/art-bake/Cargo.toml
for name in Weathered_Planks Dark_Oak Old_Thatch Lime_Daub Rubble_Stone Sackcloth Tilled_Soil Cut_Oak; do
    tools/art-bake/target/release/art-bake.exe recompress "$WORK/$name.png" "assets/kits/common/$name.jpg"
done
"$python" tools/art-bake/kit/far_leaves.py
"$python" tools/art-bake/kit/build.py

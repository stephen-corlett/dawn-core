#!/bin/bash
# Repaints Poly Haven's CC0 scans as the old wood's surfaces.
#
#     PYTHON=<python with numpy and Pillow> bash tools/art-bake/scans.sh <scans> <out>
#
# <scans> holds each scan's 1K or 2K maps, named <scan>_c, _n (OpenGL), _a (occlusion, roughness, metal), and _h.
set -euo pipefail
scans=$1 out=$2 here=$(dirname "$0") python=${PYTHON:-python}
mkdir -p "$out"
paint() { "$python" -I "$here/paint.py" "$scans" "$@"; }
#     scan                  out                    red  green blue contrast stroke
paint forest_ground_04      "$out/Trodden_Path"    .33  .265  .20  .34      5
paint bark_brown_02         "$out/Oak_Bark"        .29  .245  .20  .5       4
paint rock_face             "$out/Split_Rock"      .37  .37   .345 .40      5
paint rough_wood            "$out/Rough_Oak"       .24  .19   .145 .42      4
#                                                                                                  red  green blue hue range
"$python" -I "$here/settle.py" "$out/Trodden_Path_Color.png" "$out/Trodden_Path_Color.jpg" .43  .375  .30  .85 .4
"$python" -I "$here/pack_height.py" "$out/Trodden_Path"

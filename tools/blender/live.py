"""Works in the Blender window that's open, through Blender's own MCP add-on, so that changes show there at once.

    <python> tools/blender/live.py <script.py> [words]     Makes a change, as one step in Blender's undo list. The script gets its words as `args`.
    <python> tools/blender/live.py -c "<code>"             Looks something up, and adds no undo step. Put what it finds in `result["name"]`.
    <python> tools/blender/live.py --picture <file.png>    Takes a picture of the window.

Nothing is saved unless the script saves it. See "Sharing an open Blender window" in `docs/art-pipeline.md`.
"""
import json
import socket
import sys
from pathlib import Path

PICTURE = """
window = bpy.context.window_manager.windows[0]
with bpy.context.temp_override(window=window):
    bpy.ops.screen.screenshot(filepath={!r})
"""

if len(sys.argv) < 2 or (sys.argv[1].startswith("-") and len(sys.argv) < 3):
    sys.exit(__doc__)
if sys.argv[1] == "-c":
    code = sys.argv[2]
elif sys.argv[1] == "--picture":
    code = PICTURE.format(str(Path(sys.argv[2]).resolve()))
else:
    script = Path(sys.argv[1])
    code = f"args = {sys.argv[2:]!r}\n{script.read_text(encoding='utf-8')}\nbpy.ops.ed.undo_push(message={script.stem!r})\n"
request = json.dumps({"type": "execute", "code": "import bpy\n" + code, "strict_json": False}).encode() + b"\0"
try:
    with socket.create_connection(("localhost", 9876), timeout=300) as line:
        line.sendall(request)
        answer = bytearray()
        while part := line.recv(65536):
            answer += part
except ConnectionRefusedError:
    sys.exit("No Blender is listening. Open one with --online-mode, and check that its MCP add-on is on.")
found = json.loads(answer.rstrip(b"\0"))
print(found.get("stdout", ""), end="")
print(found.get("stderr", ""), end="", file=sys.stderr)
if found["status"] != "ok":
    sys.exit(found.get("message", "Blender gave no reason").strip())
if found.get("result"):
    print(json.dumps(found["result"], indent=1))

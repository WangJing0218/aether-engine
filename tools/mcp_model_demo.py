"""MCP end-to-end test for the AI-modeling pipeline on games/gallery:
asset_list -> asset_inspect -> asset_import (adds entity) -> critic_check -> critic_play
-> play_capture (image) -> entity_remove.   Usage: python tools/mcp_model_demo.py [exe]
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
proj = os.path.join(ROOT, "games", "gallery")
exe = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "debug", "aether.exe")
shots = os.path.join(ROOT, "shots")
os.makedirs(shots, exist_ok=True)

proc = subprocess.Popen([exe, "mcp", proj], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")
_id = 0


def rpc(method, params=None):
    global _id
    _id += 1
    msg = {"jsonrpc": "2.0", "id": _id, "method": method}
    if params is not None:
        msg["params"] = params
    proc.stdin.write(json.dumps(msg, ensure_ascii=False) + "\n")
    proc.stdin.flush()
    line = proc.stdout.readline()
    if not line:
        raise RuntimeError("server closed: " + proc.stderr.read())
    return json.loads(line)["result"]


def call(name, args=None):
    r = rpc("tools/call", {"name": name, "arguments": args or {}})
    texts = [c["text"] for c in r["content"] if c["type"] == "text"]
    images = [c for c in r["content"] if c["type"] == "image"]
    return r.get("isError", False), (texts[0] if texts else ""), images


rpc("initialize", {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "model-demo", "version": "1.0"}})
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
proc.stdin.flush()

tools = rpc("tools/list")["tools"]
print("tools:", len(tools), "| asset tools:", [t["name"] for t in tools if t["name"].startswith("asset_")])

err, txt, _ = call("asset_list")
print("asset_list:", [(a["asset"], a["bytes"], a.get("triangles"), a["ok"]) for a in json.loads(txt)["assets"]])

err, txt, _ = call("asset_inspect", {"path": "assets/robot.glb"})
m = json.loads(txt)
print("asset_inspect robot.glb:", m["triangles"], "tris,", m["primitives"], "primitives, bounds size", [round(v, 2) for v in m["bounds"]["size"]])

# bad asset is rejected
err, txt, _ = call("asset_inspect", {"path": "assets/does-not-exist.glb"})
print("missing asset rejected:", err, "|", txt.split("\n")[0][:90])

# import a new OBJ model and add it as an entity with auto-sized collider
err, txt, _ = call("asset_import", {"path": os.path.join(ROOT, "samples", "tree.obj"), "name": "tree_ai", "id": "tree-ai", "position": [-4.6, 0.0, -7.6], "scale": 1.25, "collider": "static"})
if err:
    print("asset_import failed:", txt)
else:
    r = json.loads(txt)
    print("asset_import:", r["asset"], "-> entity", r.get("entity"), "colliderSize", [round(v, 2) for v in r.get("colliderSize", [])])

err, txt, _ = call("critic_check")
c = json.loads(txt)
print("critic_check ok:", c["ok"], "stage:", c.get("stage"), "errors:", c.get("errors"))

err, txt, _ = call("critic_play", {"maxTicks": 3600})
b = json.loads(txt)
print("critic_play:", {k: b[k] for k in ["passed", "outcome", "collected", "ticks", "errors"]})

err, txt, _ = call("play_start")
err, txt, _ = call("play_step", {"ticks": 20})
err, txt, images = call("play_capture", {"ticks": 0, "width": 1280, "height": 720, "out": os.path.join(shots, "gallery_ai_capture.png")})
print("play_capture:", json.loads(txt)["out"], "| image:", len(images) > 0)

err, txt, _ = call("entity_remove", {"id": "tree-ai"})
print("entity_remove:", json.loads(txt)["ok"])

proc.stdin.close()
proc.wait(timeout=10)
print("done, exit:", proc.returncode)

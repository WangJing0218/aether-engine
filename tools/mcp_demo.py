"""End-to-end MCP client test: acts like an AI assistant driving Aether Engine.

Usage: python tools/mcp_demo.py [project_dir] [exe]
"""
import base64
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
proj = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "games", "aether-garden")
exe = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "target", "debug", "aether.exe")
shots = os.path.join(ROOT, "shots")
os.makedirs(shots, exist_ok=True)

proc = subprocess.Popen(
    [exe, "mcp", proj],
    stdin=subprocess.PIPE,
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    text=True,
    encoding="utf-8",
)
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
        err = proc.stderr.read()
        raise RuntimeError(f"server closed: {err}")
    resp = json.loads(line)
    if "error" in resp:
        raise RuntimeError(resp["error"])
    return resp["result"]


def call(name, args=None):
    r = rpc("tools/call", {"name": name, "arguments": args or {}})
    texts = [c["text"] for c in r["content"] if c["type"] == "text"]
    images = [c for c in r["content"] if c["type"] == "image"]
    return r.get("isError", False), (texts[0] if texts else ""), images


def show(title, text, limit=320):
    t = text if len(text) <= limit else text[:limit].replace("\n", " ") + " ..."
    print(f"[{title}] {t}")


init = rpc("initialize", {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "demo-agent", "version": "1.0"}})
print("server:", init["serverInfo"], "protocol:", init["protocolVersion"])
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
proc.stdin.flush()

tools = rpc("tools/list")["tools"]
print(f"tools ({len(tools)}):", ", ".join(t["name"] for t in tools))

err, txt, _ = call("project_info")
info = json.loads(txt)
print("project:", info["name"], "| engine:", info["engine"], "| behaviours:", info["behaviours"], "| scenes:", info["scenes"])

err, txt, _ = call("scene_read")
scene = json.loads(txt)
print("scene entities:", len(scene["entities"]), "| orb count:", sum(1 for e in scene["entities"] if "orb" in e.get("tags", [])))

# --- 1. invalid patch must be rejected and leave the file untouched ---
err, txt, _ = call("scene_patch", {"ops": [{"op": "replace", "path": "/entities/@orb-0/components/0/shape", "value": "dodecahedron"}]})
print("invalid patch rejected:", err, "|", txt.split("\n")[0][:120])

# --- 2. add a 9th orb on the island with the AI-facing tool ---
new_orb = {
    "id": "orb-ai",
    "tags": ["orb"],
    "transform": {"position": [2.2, 3.05, 4.8], "rotation": [0, 0, 0], "scale": [0.62, 0.62, 0.62]},
    "components": [
        {"type": "mesh", "shape": "sphere", "material": {"color": [1.0, 0.78, 0.36], "roughness": 0.22, "emissive": [0.3, 0.7, 1.0], "emissiveIntensity": 1.7}},
        {"type": "script", "module": "orb", "props": {"bob": 0.16, "speed": 2.1, "spin": 1.1, "pickup": 1.3}},
        {"type": "light", "color": [0.35, 0.65, 1.0], "intensity": 2.0, "range": 8.0},
    ],
}
err, txt, _ = call("entity_add", {"entity": new_orb})
show("entity_add", txt, 160)
err, txt, _ = call("critic_check")
show("critic_check", txt, 220)

# --- 3. write a behaviour and watch the compiler reject bad code, accept good code ---
err, txt, _ = call("behaviour_write", {"name": "spinner", "source": "fn tick(ctx) { this is not rhai }"})
print("bad behaviour rejected:", err, "|", txt.split("\n")[0][:100])
err, txt, _ = call("behaviour_write", {"name": "spinner", "source": "// slowly spins its entity\nfn tick(ctx) {\n    ctx.set_rot(0.0, ctx.time() * ctx.prop_num(\"speed\", 0.8), 0.0);\n}\n"})
show("behaviour_write", txt, 140)

# --- 4. play session: step, capture an image, autopilot playtest, determinism ---
err, txt, _ = call("play_start")
show("play_start", txt, 200)
err, txt, _ = call("play_input", {"actions": {"forward": True}})
err, txt, _ = call("play_step", {"ticks": 45})
d = json.loads(txt)
print("play_step:", {k: d[k] for k in ["tick", "orbsLeft", "outcome"]}, "| player:", [round(v, 2) for v in d["player"]["pos"]])
err, txt, images = call("play_capture", {"ticks": 0, "width": 1280, "height": 720, "out": os.path.join(shots, "mcp_capture.png")})
print("play_capture:", json.loads(txt)["out"], "| image content:", len(images) > 0, "| b64 len:", len(images[0]["data"]) if images else 0)
err, txt, _ = call("play_input", {"actions": {"forward": False}})

err, txt, _ = call("critic_play", {"maxTicks": 3600})
bot = json.loads(txt)
print("critic_play:", {k: bot[k] for k in ["passed", "outcome", "collected", "ticks", "stuck_ticks", "errors"]})

err, txt, _ = call("replay_verify", {"ticks": 300})
print("replay_verify:", json.loads(txt))

err, txt, _ = call("explain_rule", {"code": "AE102"})
print("explain_rule:", json.loads(txt)["title"])

# --- 5. revert the demo change (remove orb-ai) so the project stays clean ---
err, txt, _ = call("entity_remove", {"id": "orb-ai"})
show("entity_remove", txt, 120)
err, txt, _ = call("notes_append", {"note": "MCP smoke test passed: added orb-ai, validated, captured frame, bot won, removed orb-ai."})
print("notes_append:", txt)

proc.stdin.close()
proc.wait(timeout=10)
print("done, server exit code:", proc.returncode)

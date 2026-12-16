"""MCP smoke test on the tower-defense project: play_start -> play_step -> play_capture
-> critic_play (autoplay wins all 5 waves).  Usage: python tools/mcp_td_demo.py [exe]
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
proj = os.path.join(ROOT, "games", "towerdefense")
exe = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "release", "aether.exe")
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


rpc("initialize", {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "td-demo", "version": "1.0"}})
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
proc.stdin.flush()

err, txt, _ = call("critic_check")
c = json.loads(txt)
print("critic_check:", {"ok": c["ok"], "errors": c.get("errors")})

err, txt, _ = call("play_start")
print("play_start:", {k: json.loads(txt)[k] for k in ["tick", "entities", "hash"]})

# step through the game (autoplay script drives the hero); capture a mid-wave frame
err, txt, _ = call("play_step", {"ticks": 620})
d = json.loads(txt)
print("play_step 620:", {"tick": d["tick"], "orbsLeft": d.get("orbsLeft"), "outcome": d["outcome"]})

err, txt, images = call("play_capture", {"ticks": 0, "width": 1280, "height": 720, "out": os.path.join(shots, "td_mcp_capture.png")})
print("play_capture:", json.loads(txt)["out"], "| image:", len(images) > 0)

err, txt, _ = call("play_step", {"ticks": 2500})
d = json.loads(txt)
print("play_step 2500:", {"tick": d["tick"], "outcome": d["outcome"]})

err, txt, _ = call("critic_play", {"maxTicks": 7200})
b = json.loads(txt)
print("critic_play:", {k: b[k] for k in ["passed", "outcome", "collected", "remaining_targets", "ticks", "errors"]})

proc.stdin.close()
proc.wait(timeout=10)
print("done, exit:", proc.returncode)

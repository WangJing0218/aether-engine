"""Test protected export: markers must not appear in plaintext in Game.exe; the packed exe must
decrypt in memory and render / validate on its own."""
import json
import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
exe = os.path.join(ROOT, "target", "debug", "aether.exe")
proj = os.path.join(os.environ.get("TEMP", "/tmp"), "aether_pack_test")
out = os.path.join(os.environ.get("TEMP", "/tmp"), "aether_pack_out")
shutil.rmtree(proj, ignore_errors=True)
shutil.rmtree(out, ignore_errors=True)

subprocess.run([exe, "new", proj, "--template", "towerdefense"], check=True, capture_output=True)
# inject unique markers: entity id, behaviour comment, custom prop string
scene_p = os.path.join(proj, "scenes", "main.scene.json")
d = json.load(open(scene_p, encoding="utf-8"))
d["entities"].append({
    "id": "secret-marker-xyz",
    "tags": ["marker"],
    "transform": {"position": [0, 0, 0], "rotation": [0, 0, 0], "scale": [1, 1, 1]},
    "components": [{"type": "script", "module": "secret_behaviour", "props": {"note": "SECRET_PROP_789"}}],
})
json.dump(d, open(scene_p, "w", encoding="utf-8"), indent=2)
open(os.path.join(proj, "behaviours", "secret_behaviour.rhai"), "w", encoding="utf-8").write(
    "// SECRET_RHAI_MARKER_123 - this text must never appear in the exported exe\nfn tick(ctx) {\n}\n")

# also verify the scene works normally first
r = subprocess.run([exe, "validate", proj], capture_output=True, text=True)
print("validate:", r.stdout.strip().splitlines()[-1] if r.stdout.strip() else r.stderr[:200])

r = subprocess.run([exe, "export", proj, "--out", out], capture_output=True, text=True)
if r.returncode != 0:
    print("export failed:", r.stderr[:500])
    sys.exit(1)
info = json.loads(r.stdout)
print("export:", {k: info[k] for k in ["exe_bytes", "engine_bytes", "pack_bytes", "protected", "crypto", "files"]})

game = os.path.join(out, "Game.exe")
blob = open(game, "rb").read()
for marker in [b"secret-marker-xyz", b"SECRET_RHAI_MARKER_123", b"SECRET_PROP_789", b"aether.project.json"]:
    print(f"plaintext '{marker.decode()}' in Game.exe:", blob.count(marker))
# loose files next to exe?
print("files in out dir:", os.listdir(out))

# packed exe: --info / --validate / --shot
r = subprocess.run([game, "--info"], capture_output=True, text=True)
print("Game.exe --info:", json.loads(r.stdout)["pack_entries"], "entries")
r = subprocess.run([game, "--validate"], capture_output=True, text=True)
print("Game.exe --validate ok:", json.loads(r.stdout)["ok"])
shot = os.path.join(out, "packed_td.png")
r = subprocess.run([game, "--shot", shot, "--ticks", "700", "--width", "1280", "--height", "720"], capture_output=True, text=True)
print("Game.exe --shot:", r.stdout.strip()[:160], r.stderr.strip()[:200])
print("png exists:", os.path.exists(shot), os.path.getsize(shot) if os.path.exists(shot) else 0)

# reference render from source project at the same tick (hash must match)
ref = subprocess.run([exe, "shot", proj, "--out", os.path.join(out, "ref_td.png"), "--ticks", "700", "--width", "1280", "--height", "720"], capture_output=True, text=True)
print("reference:", ref.stdout.strip()[:160])

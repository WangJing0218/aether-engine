"""Generate small self-made sample models for Aether Engine tests:
  samples/robot.glb  - multi-material GLB character (body / dark / emissive parts)
  samples/tree.obj + tree.mtl - OBJ with materials (trunk brown, foliage green)
Run: python tools/make_models.py
"""
import json
import math
import os
import struct

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "samples")
os.makedirs(OUT, exist_ok=True)


def box(center, size):
    cx, cy, cz = center
    hx, hy, hz = size[0] / 2, size[1] / 2, size[2] / 2
    faces = [
        ([0, 0, 1], [(-hx, -hy, hz), (hx, -hy, hz), (hx, hy, hz), (-hx, hy, hz)]),
        ([0, 0, -1], [(hx, -hy, -hz), (-hx, -hy, -hz), (-hx, hy, -hz), (hx, hy, -hz)]),
        ([1, 0, 0], [(hx, -hy, hz), (hx, -hy, -hz), (hx, hy, -hz), (hx, hy, hz)]),
        ([-1, 0, 0], [(-hx, -hy, -hz), (-hx, -hy, hz), (-hx, hy, hz), (-hx, hy, -hz)]),
        ([0, 1, 0], [(-hx, hy, hz), (hx, hy, hz), (hx, hy, -hz), (-hx, hy, -hz)]),
        ([0, -1, 0], [(-hx, -hy, -hz), (hx, -hy, -hz), (hx, -hy, hz), (-hx, -hy, hz)]),
    ]
    pos, nrm, idx = [], [], []
    for n, quad in faces:
        base = len(pos) // 3
        for (x, y, z) in quad:
            pos += [x + cx, y + cy, z + cz]
            nrm += n
        idx += [base, base + 1, base + 2, base, base + 2, base + 3]
    return pos, nrm, idx


def cylinder(center, radius, height, segs=16, axis="y"):
    cx, cy, cz = center
    h = height / 2
    pos, nrm, idx = [], [], []
    for s in range(segs):
        a0 = 2 * math.pi * s / segs
        a1 = 2 * math.pi * (s + 1) / segs
        c0, s0 = math.cos(a0), math.sin(a0)
        c1, s1 = math.cos(a1), math.sin(a1)
        def P(c, sn, y):
            if axis == "y":
                return (cx + c * radius, cy + y, cz + sn * radius)
            if axis == "x":
                return (cx + y, cy + c * radius, cz + sn * radius)
            return (cx + c * radius, cy + sn * radius, cz + y)
        def N(c, sn):
            if axis == "y":
                return (c, 0.0, sn)
            if axis == "x":
                return (0.0, c, sn)
            return (c, sn, 0.0)
        b = len(pos) // 3
        for p, n in [(P(c0, s0, -h), N(c0, s0)), (P(c1, s1, -h), N(c1, s1)), (P(c1, s1, h), N(c1, s1)), (P(c0, s0, h), N(c0, s0))]:
            pos += list(p)
            nrm += list(n)
        idx += [b, b + 1, b + 2, b, b + 2, b + 3]
        # caps
        top_n = {"y": (0, 1, 0), "x": (1, 0, 0), "z": (0, 0, 1)}[axis]
        bot_n = tuple(-v for v in top_n)
        ct = (cx, cy + h, cz) if axis == "y" else ((cx + h, cy, cz) if axis == "x" else (cx, cy, cz + h))
        cb = (cx, cy - h, cz) if axis == "y" else ((cx - h, cy, cz) if axis == "x" else (cx, cy, cz - h))
        b = len(pos) // 3
        for p, n in [(ct, top_n), (P(c1, s1, h), top_n), (P(c0, s0, h), top_n)]:
            pos += list(p)
            nrm += list(n)
        idx += [b, b + 1, b + 2]
        b = len(pos) // 3
        for p, n in [(cb, bot_n), (P(c0, s0, -h), bot_n), (P(c1, s1, -h), bot_n)]:
            pos += list(p)
            nrm += list(n)
        idx += [b, b + 1, b + 2]
    return pos, nrm, idx


def sphere(center, radius, rings=10, sectors=16):
    cx, cy, cz = center
    pos, nrm, idx = [], [], []
    for y in range(rings + 1):
        phi = math.pi * y / rings
        for x in range(sectors + 1):
            th = 2 * math.pi * x / sectors
            nx, ny, nz = math.sin(phi) * math.cos(th), math.cos(phi), math.sin(phi) * math.sin(th)
            pos += [cx + nx * radius, cy + ny * radius, cz + nz * radius]
            nrm += [nx, ny, nz]
    stride = sectors + 1
    for y in range(rings):
        for x in range(sectors):
            a = y * stride + x
            b = a + stride
            idx += [a, a + 1, b, a + 1, b + 1, b]
    return pos, nrm, idx


def cone(center, radius, height, segs=16):
    cx, cy, cz = center
    h = height / 2
    pos, nrm, idx = [], [], []
    for s in range(segs):
        a0 = 2 * math.pi * s / segs
        a1 = 2 * math.pi * (s + 1) / segs
        c0, s0 = math.cos(a0), math.sin(a0)
        c1, s1 = math.cos(a1), math.sin(a1)
        p0 = (cx + c0 * radius, cy - h, cz + s0 * radius)
        p1 = (cx + c1 * radius, cy - h, cz + s1 * radius)
        apex = (cx, cy + h, cz)
        # side normal
        def n_of(c, s):
            l = math.hypot(height, radius)
            return (c * height / l, radius / l, s * height / l)
        n0 = n_of(c0, s0)
        n1 = n_of(c1, s1)
        nm = n_of((c0 + c1) / 2, (s0 + s1) / 2)
        b = len(pos) // 3
        pos += list(p0) + list(apex) + list(p1)
        nrm += list(n0) + list(nm) + list(n1)
        idx += [b, b + 1, b + 2]
        b = len(pos) // 3
        pos += [cx, cy - h, cz, p1[0], p1[1], p1[2], p0[0], p0[1], p0[2]]
        nrm += [0, -1, 0, 0, -1, 0, 0, -1, 0]
        idx += [b, b + 1, b + 2]
    return pos, nrm, idx


def merge(parts):
    pos, nrm, idx = [], [], []
    for (p, n, i) in parts:
        base = len(pos) // 3
        pos += p
        nrm += n
        idx += [v + base for v in i]
    return pos, nrm, idx


def write_glb(path, prims, materials, name="model"):
    """prims: list of (pos, nrm, idx, material_index)"""
    bin_data = bytearray()
    buffer_views = []
    accessors = []
    primitives = []

    def add_view(data, target):
        while len(bin_data) % 4:
            bin_data.append(0)
        off = len(bin_data)
        bin_data.extend(data)
        buffer_views.append({"buffer": 0, "byteOffset": off, "byteLength": len(data), "target": target})
        return len(buffer_views) - 1

    for (pos, nrm, idx, mat) in prims:
        n = len(pos) // 3
        bv_p = add_view(struct.pack("<%df" % len(pos), *pos), 34962)
        xs, ys, zs = pos[0::3], pos[1::3], pos[2::3]
        accessors.append({"bufferView": bv_p, "componentType": 5126, "count": n, "type": "VEC3",
                          "min": [min(xs), min(ys), min(zs)], "max": [max(xs), max(ys), max(zs)]})
        a_pos = len(accessors) - 1
        bv_n = add_view(struct.pack("<%df" % len(nrm), *nrm), 34962)
        accessors.append({"bufferView": bv_n, "componentType": 5126, "count": n, "type": "VEC3"})
        a_nrm = len(accessors) - 1
        uv = []
        for k in range(n):
            uv += [0.5, 0.5]
        bv_u = add_view(struct.pack("<%df" % len(uv), *uv), 34962)
        accessors.append({"bufferView": bv_u, "componentType": 5126, "count": n, "type": "VEC2"})
        a_uv = len(accessors) - 1
        bv_i = add_view(struct.pack("<%dI" % len(idx), *idx), 34963)
        accessors.append({"bufferView": bv_i, "componentType": 5125, "count": len(idx), "type": "SCALAR"})
        a_idx = len(accessors) - 1
        primitives.append({"attributes": {"POSITION": a_pos, "NORMAL": a_nrm, "TEXCOORD_0": a_uv}, "indices": a_idx, "material": mat, "mode": 4})

    while len(bin_data) % 4:
        bin_data.append(0)
    gltf = {
        "asset": {"version": "2.0", "generator": "aether make_models.py"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": name}],
        "meshes": [{"name": name, "primitives": primitives}],
        "materials": materials,
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{"byteLength": len(bin_data)}],
    }
    js = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
    while len(js) % 4:
        js += b" "
    total = 12 + 8 + len(js) + 8 + len(bin_data)
    with open(path, "wb") as f:
        f.write(b"glTF")
        f.write(struct.pack("<II", 2, total))
        f.write(struct.pack("<I", len(js)))
        f.write(b"JSON")
        f.write(js)
        f.write(struct.pack("<I", len(bin_data)))
        f.write(b"BIN\x00")
        f.write(bytes(bin_data))
    print(f"wrote {path}: {total} bytes, {len(prims)} primitives")


# ---------------- robot.glb ----------------
def make_robot():
    body_col = box((0, 0.85, 0), (0.72, 0.62, 0.5))          # torso
    body_col = merge([body_col,
                      box((0.0, 0.42, 0.0), (0.5, 0.22, 0.42)),   # hips
                      box((-0.52, 0.95, 0.0), (0.18, 0.5, 0.22)),  # left arm
                      box((0.52, 0.95, 0.0), (0.18, 0.5, 0.22)),   # right arm
                      box((-0.18, 0.14, 0.0), (0.2, 0.3, 0.24)),   # left leg
                      box((0.18, 0.14, 0.0), (0.2, 0.3, 0.24)),    # right leg
                      box((-0.2, 0.05, 0.06), (0.24, 0.1, 0.36)),  # left foot
                      box((0.2, 0.05, 0.06), (0.24, 0.1, 0.36))])  # right foot
    head = box((0, 1.42, 0), (0.56, 0.42, 0.46))
    dark = merge([box((0, 1.2, 0), (0.3, 0.1, 0.3)),             # neck
                  cylinder((0, 1.42, 0.24), 0.1, 0.06, 12, "z"),  # face plate ring
                  box((0, 1.66, 0.0), (0.62, 0.06, 0.52))])       # hat brim
    eyes = merge([box((-0.14, 1.45, 0.235), (0.12, 0.1, 0.04)),
                  box((0.14, 1.45, 0.235), (0.12, 0.1, 0.04))])
    antenna = merge([cylinder((0, 1.74, 0), 0.025, 0.22, 8),
                     sphere((0, 1.88, 0), 0.09, 8, 12)])
    chest_glow = box((0, 0.9, 0.26), (0.26, 0.2, 0.03))
    mats = [
        {"name": "body", "pbrMetallicRoughness": {"baseColorFactor": [0.90, 0.42, 0.16, 1.0], "metallicFactor": 0.35, "roughnessFactor": 0.38}},
        {"name": "dark", "pbrMetallicRoughness": {"baseColorFactor": [0.12, 0.13, 0.16, 1.0], "metallicFactor": 0.6, "roughnessFactor": 0.45}},
        {"name": "eyes", "pbrMetallicRoughness": {"baseColorFactor": [0.2, 0.9, 1.0, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.3},
         "emissiveFactor": [0.15, 0.85, 1.0], "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 2.2}}},
        {"name": "antenna", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.8, 0.3, 1.0], "metallicFactor": 0.1, "roughnessFactor": 0.3},
         "emissiveFactor": [1.0, 0.55, 0.12], "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 2.0}}},
        {"name": "chest", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.85, 0.4, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.3},
         "emissiveFactor": [1.0, 0.6, 0.15], "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 1.8}}},
    ]
    prims = [(head[0], head[1], head[2], 0), (body_col[0], body_col[1], body_col[2], 0),
             (dark[0], dark[1], dark[2], 1), (eyes[0], eyes[1], eyes[2], 2),
             (antenna[0], antenna[1], antenna[2], 3), (chest_glow[0], chest_glow[1], chest_glow[2], 4)]
    write_glb(os.path.join(OUT, "robot.glb"), prims, mats, "robot")


# ---------------- tree.obj + tree.mtl ----------------
def make_tree():
    lines = ["# Aether sample tree (generated by tools/make_models.py)", "mtllib tree.mtl", "o tree"]
    vcount = 0

    def emit(parts, mat):
        nonlocal vcount
        lines.append(f"usemtl {mat}")
        for (pos, nrm, idx) in parts:
            for k in range(0, len(pos), 3):
                lines.append(f"v {pos[k]:.5f} {pos[k+1]:.5f} {pos[k+2]:.5f}")
            for k in range(0, len(nrm), 3):
                lines.append(f"vn {nrm[k]:.5f} {nrm[k+1]:.5f} {nrm[k+2]:.5f}")
            for t in range(0, len(idx), 3):
                a, b, c = idx[t] + 1 + vcount, idx[t + 1] + 1 + vcount, idx[t + 2] + 1 + vcount
                lines.append(f"f {a}//{a} {b}//{b} {c}//{c}")
            vcount += len(pos) // 3

    emit([cylinder((0, 0.6, 0), 0.22, 1.2, 12)], "bark")
    emit([cone((0, 1.75, 0), 0.85, 1.1, 14), cone((0, 2.45, 0), 0.66, 1.0, 14), cone((0, 3.1, 0), 0.45, 0.9, 14)], "leaf")
    with open(os.path.join(OUT, "tree.obj"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(OUT, "tree.mtl"), "w", encoding="utf-8", newline="\n") as f:
        f.write("newmtl bark\nKd 0.32 0.20 0.12\nKs 0.05 0.05 0.05\nNs 10\n\nnewmtl leaf\nKd 0.13 0.42 0.20\nKs 0.05 0.05 0.05\nNs 15\n")
    print("wrote tree.obj + tree.mtl:", vcount, "vertices")


if __name__ == "__main__":
    make_robot()
    make_tree()

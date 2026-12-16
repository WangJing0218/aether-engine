//! Asset pipeline: GLB (glTF 2.0 binary) and OBJ models -> engine meshes, textures,
//! bounds and a process-wide cache. This is the adapter for AI-generated 3D models
//! (Tripo / Meshy / Hyper3D / Blender exports): drop a .glb or .obj in, get an entity.
#![allow(dead_code)]

use crate::math::*;
use crate::mesh::{MeshData, Vertex};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub struct TexImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct ModelMaterial {
    pub color: [f32; 4],
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: [f32; 3],
    pub emissive_strength: f32,
}

impl Default for ModelMaterial {
    fn default() -> Self {
        ModelMaterial { color: [1.0, 1.0, 1.0, 1.0], roughness: 0.8, metallic: 0.0, emissive: [0.0; 3], emissive_strength: 1.0 }
    }
}

#[derive(Clone)]
pub struct ModelPrimitive {
    pub mesh: MeshData,
    pub material: ModelMaterial,
    pub texture: Option<TexImage>,
}

pub struct Model {
    pub name: String,
    pub format: &'static str,
    pub primitives: Vec<ModelPrimitive>,
    pub bounds_min: V3,
    pub bounds_max: V3,
    pub vertices: usize,
    pub triangles: usize,
    pub bytes: usize,
}

impl Model {
    pub fn bounds_size(&self) -> V3 {
        [
            self.bounds_max[0] - self.bounds_min[0],
            self.bounds_max[1] - self.bounds_min[1],
            self.bounds_max[2] - self.bounds_min[2],
        ]
    }
    pub fn bounds_center(&self) -> V3 {
        [
            0.5 * (self.bounds_max[0] + self.bounds_min[0]),
            0.5 * (self.bounds_max[1] + self.bounds_min[1]),
            0.5 * (self.bounds_max[2] + self.bounds_min[2]),
        ]
    }
}

// ---------------------------------------------------------------------------
// Public entry points
// ---------------------------------------------------------------------------

pub fn load_model(path: &Path) -> Result<Model> {
    let bytes = std::fs::read(path).with_context(|| format!("cannot read model {}", path.display()))?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("model").to_string();
    let mut model = match ext.as_str() {
        "glb" => parse_glb(&bytes).with_context(|| format!("parse GLB {}", path.display()))?,
        "obj" => {
            let text = String::from_utf8_lossy(&bytes);
            let base = path.parent().unwrap_or_else(|| Path::new("."));
            parse_obj(&text, base).with_context(|| format!("parse OBJ {}", path.display()))?
        }
        "gltf" => bail!("plain .gltf is not supported yet — export as .glb (single file) or .obj"),
        other => bail!("unsupported model format `.{other}` (supported: .glb, .obj)"),
    };
    model.name = name;
    model.bytes = bytes.len();
    finalize(&mut model);
    Ok(model)
}

static CACHE: OnceLock<Mutex<HashMap<String, (u64, Arc<Model>)>>> = OnceLock::new();

/// Cached load keyed by path + mtime + size (so editing a model on disk reloads it).
pub fn load_model_cached(path: &Path) -> Result<Arc<Model>> {
    let meta = std::fs::metadata(path).with_context(|| format!("model file not found: {}", path.display()))?;
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let stamp = meta.len().wrapping_mul(0x9E37_79B9) ^ mtime;
    let key = path.to_string_lossy().to_string();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some((s, m)) = cache.lock().unwrap().get(&key) {
        if *s == stamp {
            return Ok(m.clone());
        }
    }
    let model = Arc::new(load_model(path)?);
    cache.lock().unwrap().insert(key, (stamp, model.clone()));
    Ok(model)
}

pub fn summarize(model: &Model) -> Value {
    let prims: Vec<Value> = model
        .primitives
        .iter()
        .map(|p| {
            json!({
                "vertices": p.mesh.vertices.len(),
                "triangles": p.mesh.indices.len() / 3,
                "color": p.material.color,
                "roughness": p.material.roughness,
                "metallic": p.material.metallic,
                "emissive": p.material.emissive,
                "texture": p.texture.as_ref().map(|t| json!({"width": t.width, "height": t.height})),
            })
        })
        .collect();
    json!({
        "name": model.name,
        "format": model.format,
        "bytes": model.bytes,
        "vertices": model.vertices,
        "triangles": model.triangles,
        "primitives": model.primitives.len(),
        "materials": prims,
        "bounds": { "min": model.bounds_min, "max": model.bounds_max, "size": model.bounds_size(), "center": model.bounds_center() },
        "suggestedColliderSize": model.bounds_size(),
    })
}

fn finalize(model: &mut Model) {
    let mut mn = [f32::INFINITY; 3];
    let mut mx = [f32::NEG_INFINITY; 3];
    let mut vcount = 0;
    let mut tcount = 0;
    model.primitives.retain(|p| !p.mesh.indices.is_empty());
    for p in &model.primitives {
        vcount += p.mesh.vertices.len();
        tcount += p.mesh.indices.len() / 3;
        for v in &p.mesh.vertices {
            for k in 0..3 {
                mn[k] = mn[k].min(v.pos[k]);
                mx[k] = mx[k].max(v.pos[k]);
            }
        }
    }
    if vcount == 0 {
        mn = [0.0; 3];
        mx = [0.0; 3];
    }
    model.bounds_min = mn;
    model.bounds_max = mx;
    model.vertices = vcount;
    model.triangles = tcount;
}

// ---------------------------------------------------------------------------
// GLB / glTF 2.0 binary
// ---------------------------------------------------------------------------

const CHUNK_JSON: u32 = 0x4E4F534A;
const CHUNK_BIN: u32 = 0x004E4942;

fn parse_glb(bytes: &[u8]) -> Result<Model> {
    if bytes.len() < 20 || &bytes[0..4] != b"glTF" {
        bail!("not a GLB file (bad magic)");
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if version != 2 {
        bail!("unsupported glTF container version {version} (need 2)");
    }
    let mut off = 12usize;
    let mut json: Option<Value> = None;
    let mut bin: Vec<u8> = Vec::new();
    while off + 8 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize;
        let ty = u32::from_le_bytes(bytes[off + 4..off + 8].try_into().unwrap());
        let start = off + 8;
        let end = (start + len).min(bytes.len());
        if ty == CHUNK_JSON {
            json = Some(serde_json::from_slice(&bytes[start..end]).context("invalid GLB JSON chunk")?);
        } else if ty == CHUNK_BIN {
            bin = bytes[start..end].to_vec();
        }
        off = start + len;
    }
    let json = json.ok_or_else(|| anyhow!("GLB has no JSON chunk"))?;
    let g = GltfCtx { json: &json, bin: &bin };

    let mut out = Model {
        name: String::new(),
        format: "glb",
        primitives: vec![],
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
        vertices: 0,
        triangles: 0,
        bytes: 0,
    };

    // scene roots
    let mut roots: Vec<u64> = vec![];
    if let Some(scenes) = json.get("scenes").and_then(|s| s.as_array()) {
        let si = json.get("scene").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if let Some(nodes) = scenes.get(si).and_then(|s| s.get("nodes")).and_then(|n| n.as_array()) {
            roots = nodes.iter().filter_map(|v| v.as_u64()).collect();
        }
    }
    if roots.is_empty() {
        if let Some(nodes) = json.get("nodes").and_then(|n| n.as_array()) {
            // treat every node that is not referenced as a child as a root
            let mut child = vec![false; nodes.len()];
            for n in nodes {
                if let Some(cs) = n.get("children").and_then(|c| c.as_array()) {
                    for c in cs {
                        if let Some(ci) = c.as_u64() {
                            if (ci as usize) < child.len() {
                                child[ci as usize] = true;
                            }
                        }
                    }
                }
            }
            roots = nodes.iter().enumerate().filter(|(i, _)| !child[*i]).map(|(i, _)| i as u64).collect();
        }
    }
    if roots.is_empty() && json.get("meshes").is_some() {
        roots.push(u64::MAX); // mesh-only file
    }

    let mut visited = 0usize;
    for r in roots {
        if r == u64::MAX {
            if let Some(meshes) = json.get("meshes").and_then(|m| m.as_array()) {
                for mi in 0..meshes.len() {
                    g.add_mesh(mi as u64, &Mat4::IDENTITY, &mut out.primitives)?;
                }
            }
        } else {
            g.visit_node(r, &Mat4::IDENTITY, &mut out.primitives, &mut visited)?;
        }
    }
    if out.primitives.is_empty() {
        bail!("GLB contains no triangle geometry");
    }
    Ok(out)
}

struct GltfCtx<'a> {
    json: &'a Value,
    bin: &'a [u8],
}

impl<'a> GltfCtx<'a> {
    fn visit_node(&self, idx: u64, parent: &Mat4, out: &mut Vec<ModelPrimitive>, visited: &mut usize) -> Result<()> {
        if *visited > 4096 {
            bail!("node hierarchy too deep or cyclic");
        }
        *visited += 1;
        let nodes = self.json.get("nodes").and_then(|n| n.as_array()).ok_or_else(|| anyhow!("GLB has no nodes"))?;
        let node = nodes.get(idx as usize).ok_or_else(|| anyhow!("bad node index {idx}"))?;
        let local = node_matrix(node);
        let world = parent.mul(&local);
        if let Some(mi) = node.get("mesh").and_then(|m| m.as_u64()) {
            self.add_mesh(mi, &world, out)?;
        }
        if let Some(children) = node.get("children").and_then(|c| c.as_array()) {
            for c in children {
                if let Some(ci) = c.as_u64() {
                    self.visit_node(ci, &world, out, visited)?;
                }
            }
        }
        Ok(())
    }

    fn add_mesh(&self, mesh_idx: u64, world: &Mat4, out: &mut Vec<ModelPrimitive>) -> Result<()> {
        let meshes = self.json.get("meshes").and_then(|m| m.as_array()).ok_or_else(|| anyhow!("no meshes"))?;
        let mesh = meshes.get(mesh_idx as usize).ok_or_else(|| anyhow!("bad mesh index {mesh_idx}"))?;
        let prims = mesh.get("primitives").and_then(|p| p.as_array()).ok_or_else(|| anyhow!("mesh has no primitives"))?;
        // world matrix 3x3 for normals (assume rigid+uniform scale in practice)
        let m = &world.0;
        let nmat = [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]];
        for prim in prims {
            let mode = prim.get("mode").and_then(|v| v.as_u64()).unwrap_or(4);
            if mode != 4 {
                continue; // only triangles (strips/fans/points are rare in generated assets)
            }
            let attrs = prim.get("attributes").ok_or_else(|| anyhow!("primitive without attributes"))?;
            let pos_idx = attrs.get("POSITION").and_then(|v| v.as_u64()).ok_or_else(|| anyhow!("primitive without POSITION"))?;
            let pos = self.accessor_f32(pos_idx, 3)?;
            let count = pos.len() / 3;
            let nrm = match attrs.get("NORMAL").and_then(|v| v.as_u64()) {
                Some(i) => {
                    let n = self.accessor_f32(i, 3)?;
                    if n.len() == pos.len() { Some(n) } else { None }
                }
                None => None,
            };
            let uv = match attrs.get("TEXCOORD_0").and_then(|v| v.as_u64()) {
                Some(i) => {
                    let u = self.accessor_f32(i, 2)?;
                    if u.len() / 2 == count { Some(u) } else { None }
                }
                None => None,
            };
            let indices: Vec<u32> = match prim.get("indices").and_then(|v| v.as_u64()) {
                Some(i) => self.accessor_u32(i)?,
                None => (0..count as u32).collect(),
            };
            let mut vertices = Vec::with_capacity(count);
            for i in 0..count {
                let p = [pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]];
                let wp = world.transform_point(p);
                let mut wn = [0.0f32, 1.0, 0.0];
                if let Some(n) = &nrm {
                    let nl = [n[i * 3], n[i * 3 + 1], n[i * 3 + 2]];
                    let t = [
                        nmat[0][0] * nl[0] + nmat[0][1] * nl[1] + nmat[0][2] * nl[2],
                        nmat[1][0] * nl[0] + nmat[1][1] * nl[1] + nmat[1][2] * nl[2],
                        nmat[2][0] * nl[0] + nmat[2][1] * nl[1] + nmat[2][2] * nl[2],
                    ];
                    wn = normalize(t);
                }
                let tuv = match &uv {
                    Some(u) => [u[i * 2], u[i * 2 + 1]],
                    None => [0.0, 0.0],
                };
                vertices.push(Vertex { pos: wp, normal: wn, uv: tuv });
            }
            let (material, texture) = self.material(prim.get("material").and_then(|v| v.as_u64()))?;
            out.push(ModelPrimitive { mesh: MeshData { vertices, indices }, material, texture });
        }
        Ok(())
    }

    fn material(&self, idx: Option<u64>) -> Result<(ModelMaterial, Option<TexImage>)> {
        let mut mat = ModelMaterial::default();
        let mut tex = None;
        let Some(idx) = idx else { return Ok((mat, tex)) };
        let mats = match self.json.get("materials").and_then(|m| m.as_array()) {
            Some(m) => m,
            None => return Ok((mat, tex)),
        };
        let Some(m) = mats.get(idx as usize) else { return Ok((mat, tex)) };
        if let Some(pbr) = m.get("pbrMetallicRoughness") {
            if let Some(c) = pbr.get("baseColorFactor").and_then(|v| v.as_array()) {
                if c.len() >= 3 {
                    mat.color = [
                        c[0].as_f64().unwrap_or(1.0) as f32,
                        c[1].as_f64().unwrap_or(1.0) as f32,
                        c[2].as_f64().unwrap_or(1.0) as f32,
                        c.get(3).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                    ];
                }
            }
            mat.metallic = pbr.get("metallicFactor").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            mat.roughness = pbr.get("roughnessFactor").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            if let Some(ti) = pbr.get("baseColorTexture").and_then(|t| t.get("index")).and_then(|v| v.as_u64()) {
                tex = self.texture(ti);
            }
        }
        if let Some(e) = m.get("emissiveFactor").and_then(|v| v.as_array()) {
            if e.len() >= 3 {
                mat.emissive = [
                    e[0].as_f64().unwrap_or(0.0) as f32,
                    e[1].as_f64().unwrap_or(0.0) as f32,
                    e[2].as_f64().unwrap_or(0.0) as f32,
                ];
            }
        }
        if let Some(st) = m.pointer("/extensions/KHR_materials_emissive_strength/emissiveStrength").and_then(|v| v.as_f64()) {
            mat.emissive_strength = st as f32;
        }
        Ok((mat, tex))
    }

    fn texture(&self, tex_idx: u64) -> Option<TexImage> {
        let textures = self.json.get("textures")?.as_array()?;
        let src = textures.get(tex_idx as usize)?.get("source")?.as_u64()?;
        let images = self.json.get("images")?.as_array()?;
        let img = images.get(src as usize)?;
        let bv = img.get("bufferView")?.as_u64()? as usize;
        let views = self.json.get("bufferViews")?.as_array()?;
        let view = views.get(bv)?;
        let off = view.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let len = view.get("byteLength").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if off + len > self.bin.len() || len == 0 {
            return None;
        }
        let data = &self.bin[off..off + len];
        let decoded = image::load_from_memory(data).ok()?.to_rgba8();
        Some(TexImage { width: decoded.width(), height: decoded.height(), rgba: decoded.into_raw() })
    }

    fn view_info(&self, acc_idx: u64) -> Result<(usize, usize, usize, usize, u64, bool)> {
        // returns (byte_offset, stride, comps, count, component_type, normalized)
        let accs = self.json.get("accessors").and_then(|a| a.as_array()).ok_or_else(|| anyhow!("no accessors"))?;
        let acc = accs.get(acc_idx as usize).ok_or_else(|| anyhow!("bad accessor {acc_idx}"))?;
        let comps = match acc.get("type").and_then(|t| t.as_str()).unwrap_or("SCALAR") {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT2" => 4,
            "MAT3" => 9,
            "MAT4" => 16,
            t => bail!("unknown accessor type {t}"),
        };
        let ctype = acc.get("componentType").and_then(|v| v.as_u64()).unwrap_or(5126);
        let count = acc.get("count").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let normalized = acc.get("normalized").and_then(|v| v.as_bool()).unwrap_or(false);
        let csize = match ctype {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            c => bail!("unknown componentType {c}"),
        };
        let (off, stride) = if let Some(bv) = acc.get("bufferView").and_then(|v| v.as_u64()) {
            let views = self.json.get("bufferViews").and_then(|v| v.as_array()).ok_or_else(|| anyhow!("no bufferViews"))?;
            let view = views.get(bv as usize).ok_or_else(|| anyhow!("bad bufferView {bv}"))?;
            let voff = view.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let aoff = acc.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let vstride = view.get("byteStride").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            (voff + aoff, if vstride > 0 { vstride } else { comps * csize })
        } else {
            bail!("accessor without bufferView (sparse accessors are not supported)");
        };
        Ok((off, stride, comps, count, ctype, normalized))
    }

    fn accessor_f32(&self, acc_idx: u64, want_comps: usize) -> Result<Vec<f32>> {
        let (off, stride, comps, count, ctype, normalized) = self.view_info(acc_idx)?;
        if comps != want_comps {
            bail!("accessor {acc_idx}: expected {want_comps} components, got {comps}");
        }
        let mut out = Vec::with_capacity(count * comps);
        let csize = match ctype {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            _ => 4,
        };
        for i in 0..count {
            let base = off + i * stride;
            for c in 0..comps {
                let p = base + c * csize;
                if p + csize > self.bin.len() {
                    bail!("accessor {acc_idx} reads past the binary buffer");
                }
                let v = match ctype {
                    5126 => f32::from_le_bytes(self.bin[p..p + 4].try_into().unwrap()),
                    5123 => {
                        let u = u16::from_le_bytes(self.bin[p..p + 2].try_into().unwrap());
                        if normalized { u as f32 / 65535.0 } else { u as f32 }
                    }
                    5121 => {
                        let u = self.bin[p];
                        if normalized { u as f32 / 255.0 } else { u as f32 }
                    }
                    5122 => {
                        let u = i16::from_le_bytes(self.bin[p..p + 2].try_into().unwrap());
                        if normalized { (u as f32 / 32767.0).max(-1.0) } else { u as f32 }
                    }
                    5120 => {
                        let u = self.bin[p] as i8;
                        if normalized { (u as f32 / 127.0).max(-1.0) } else { u as f32 }
                    }
                    _ => 0.0,
                };
                out.push(v);
            }
        }
        Ok(out)
    }

    fn accessor_u32(&self, acc_idx: u64) -> Result<Vec<u32>> {
        let (off, stride, comps, count, ctype, _) = self.view_info(acc_idx)?;
        if comps != 1 {
            bail!("index accessor {acc_idx} must be SCALAR");
        }
        let csize = match ctype {
            5121 => 1,
            5123 => 2,
            5125 => 4,
            c => bail!("unsupported index componentType {c}"),
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let p = off + i * stride;
            if p + csize > self.bin.len() {
                bail!("index accessor {acc_idx} reads past the binary buffer");
            }
            let v = match ctype {
                5121 => self.bin[p] as u32,
                5123 => u16::from_le_bytes(self.bin[p..p + 2].try_into().unwrap()) as u32,
                _ => u32::from_le_bytes(self.bin[p..p + 4].try_into().unwrap()),
            };
            out.push(v);
        }
        Ok(out)
    }
}

fn node_matrix(node: &Value) -> Mat4 {
    if let Some(m) = node.get("matrix").and_then(|v| v.as_array()) {
        if m.len() == 16 {
            let f = |i: usize| m[i].as_f64().unwrap_or(0.0) as f32;
            // glTF matrices are column-major: m[col * 4 + row]
            return Mat4([
                [f(0), f(1), f(2), f(3)],
                [f(4), f(5), f(6), f(7)],
                [f(8), f(9), f(10), f(11)],
                [f(12), f(13), f(14), f(15)],
            ]);
        }
    }
    let t = arr3(node.get("translation")).unwrap_or([0.0; 3]);
    let r = node.get("rotation").and_then(|v| v.as_array()).map(|a| {
        [a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_f64().unwrap_or(0.0) as f32, a[2].as_f64().unwrap_or(0.0) as f32, a[3].as_f64().unwrap_or(1.0) as f32]
    }).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let s = arr3(node.get("scale")).unwrap_or([1.0; 3]);
    mat4_from_quat_scale_translation(r, s, t)
}

fn arr3(v: Option<&Value>) -> Option<V3> {
    let a = v?.as_array()?;
    if a.len() < 3 {
        return None;
    }
    Some([a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32])
}

// ---------------------------------------------------------------------------
// OBJ
// ---------------------------------------------------------------------------

fn parse_obj(text: &str, base: &Path) -> Result<Model> {
    // --- minimal MTL support: newmtl / Kd / Ke / Ks / Ns / map_Kd ---
    #[derive(Clone)]
    struct Mtl {
        color: [f32; 4],
        emissive: [f32; 3],
        roughness: f32,
        metallic: f32,
        texture: Option<TexImage>,
    }
    let mut mtls: HashMap<String, Mtl> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("mtllib ") {
            let mtl_path = base.join(rest.trim());
            if let Ok(txt) = std::fs::read_to_string(&mtl_path) {
                let mut cur_name = String::new();
                let mut cur = Mtl { color: [1.0, 1.0, 1.0, 1.0], emissive: [0.0; 3], roughness: 0.75, metallic: 0.0, texture: None };
                let mut has_cur = false;
                let flush = |name: &str, m: &Mtl, map: &mut HashMap<String, Mtl>, has: bool| {
                    if has && !name.is_empty() {
                        map.insert(name.to_string(), m.clone());
                    }
                };
                for ml in txt.lines() {
                    let ml = ml.trim();
                    let mut it = ml.split_whitespace();
                    match it.next() {
                        Some("newmtl") => {
                            flush(&cur_name, &cur, &mut mtls, has_cur);
                            cur_name = it.collect::<Vec<_>>().join(" ");
                            cur = Mtl { color: [1.0, 1.0, 1.0, 1.0], emissive: [0.0; 3], roughness: 0.75, metallic: 0.0, texture: None };
                            has_cur = true;
                        }
                        Some("Kd") => {
                            let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                            if v.len() >= 3 {
                                cur.color = [v[0], v[1], v[2], 1.0];
                            }
                        }
                        Some("Ke") => {
                            let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                            if v.len() >= 3 {
                                cur.emissive = [v[0], v[1], v[2]];
                            }
                        }
                        Some("Ks") => {
                            let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                            if v.len() >= 3 {
                                cur.metallic = (0.5 * (v[0] + v[1] + v[2]) / 3.0).clamp(0.0, 1.0);
                            }
                        }
                        Some("Ns") => {
                            if let Some(ns) = it.next().and_then(|x| x.parse::<f32>().ok()) {
                                // Phong shininess -> roughness (roughly inverse)
                                cur.roughness = (1.0 - (ns / 200.0).clamp(0.0, 1.0)).clamp(0.08, 1.0);
                            }
                        }
                        Some("map_Kd") => {
                            let rest: Vec<&str> = it.collect();
                            if let Some(fname) = rest.last() {
                                if let Ok(img) = image::open(base.join(fname)) {
                                    let rgba = img.to_rgba8();
                                    cur.texture = Some(TexImage { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() });
                                }
                            }
                        }
                        _ => {}
                    }
                }
                flush(&cur_name, &cur, &mut mtls, has_cur);
            }
        }
    }

    let mut positions: Vec<V3> = vec![];
    let mut normals: Vec<V3> = vec![];
    let mut uvs: Vec<[f32; 2]> = vec![];
    // faces grouped by material name, preserving first-use order
    let mut order: Vec<String> = vec![];
    let mut buckets: HashMap<String, (Vec<Vertex>, Vec<u32>)> = HashMap::new();
    let mut cur_mat = String::new();

    for (ln, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let vals: Vec<f32> = it.filter_map(|s| s.parse().ok()).collect();
                if vals.len() >= 3 {
                    positions.push([vals[0], vals[1], vals[2]]);
                }
            }
            Some("vn") => {
                let vals: Vec<f32> = it.filter_map(|s| s.parse().ok()).collect();
                if vals.len() >= 3 {
                    normals.push([vals[0], vals[1], vals[2]]);
                }
            }
            Some("vt") => {
                let vals: Vec<f32> = it.filter_map(|s| s.parse().ok()).collect();
                if vals.len() >= 2 {
                    uvs.push([vals[0], 1.0 - vals[1]]);
                }
            }
            Some("usemtl") => {
                cur_mat = it.collect::<Vec<_>>().join(" ");
            }
            Some("f") => {
                let mut corners: Vec<(usize, Option<usize>, Option<usize>)> = vec![];
                for tok in it {
                    let parts: Vec<&str> = tok.split('/').collect();
                    let vi = parse_obj_idx(parts.first().copied().unwrap_or(""), positions.len()).ok_or_else(|| anyhow!("line {}: bad face index `{tok}`", ln + 1))?;
                    let ti = parts.get(1).and_then(|s| if s.is_empty() { None } else { parse_obj_idx(s, uvs.len()) });
                    let ni = parts.get(2).and_then(|s| if s.is_empty() { None } else { parse_obj_idx(s, normals.len()) });
                    corners.push((vi, ti, ni));
                }
                if corners.len() < 3 {
                    continue;
                }
                let face_n = if corners.iter().all(|c| c.2.is_some()) {
                    None
                } else {
                    let a = positions[corners[0].0];
                    let b = positions[corners[1].0];
                    let c = positions[corners[2].0];
                    Some(normalize(cross(sub(b, a), sub(c, a))))
                };
                if !buckets.contains_key(&cur_mat) {
                    order.push(cur_mat.clone());
                    buckets.insert(cur_mat.clone(), (vec![], vec![]));
                }
                let (vertices, indices) = buckets.get_mut(&cur_mat).unwrap();
                let base_i = vertices.len() as u32;
                for c in &corners {
                    let n = match (c.2, face_n) {
                        (Some(ni), _) => normals[ni],
                        (None, Some(n)) => n,
                        _ => [0.0, 1.0, 0.0],
                    };
                    let uv = c.1.map(|ti| uvs[ti]).unwrap_or([0.0, 0.0]);
                    vertices.push(Vertex { pos: positions[c.0], normal: n, uv });
                }
                for k in 1..corners.len() - 1 {
                    indices.extend_from_slice(&[base_i, base_i + k as u32, base_i + k as u32 + 1]);
                }
            }
            _ => {}
        }
    }
    let mut primitives = vec![];
    for name in &order {
        let (vertices, indices) = buckets.remove(name).unwrap();
        if indices.is_empty() {
            continue;
        }
        let (material, texture) = match mtls.get(name) {
            Some(m) => (
                ModelMaterial { color: m.color, roughness: m.roughness, metallic: m.metallic, emissive: m.emissive, emissive_strength: 1.0 },
                m.texture.clone(),
            ),
            None => (ModelMaterial::default(), None),
        };
        primitives.push(ModelPrimitive { mesh: MeshData { vertices, indices }, material, texture });
    }
    if primitives.is_empty() {
        bail!("OBJ contains no faces");
    }
    Ok(Model {
        name: String::new(),
        format: "obj",
        primitives,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
        vertices: 0,
        triangles: 0,
        bytes: 0,
    })
}

fn parse_obj_idx(s: &str, len: usize) -> Option<usize> {
    let v: i64 = s.parse().ok()?;
    if v > 0 {
        let i = (v - 1) as usize;
        if i < len { Some(i) } else { None }
    } else if v < 0 {
        let i = len as i64 + v;
        if i >= 0 && (i as usize) < len { Some(i as usize) } else { None }
    } else {
        None
    }
}

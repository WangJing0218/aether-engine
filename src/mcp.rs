//! MCP server (stdio, newline-delimited JSON-RPC 2.0) exposing the engine to any
//! AI assistant: read/patch scenes, write behaviours, validate, play, capture frames.
#![allow(dead_code)]

use crate::assets;
use crate::headless;
use crate::project::{Project, Scene};
use crate::render::{self, Gpu};
use crate::sim::Sim;
use crate::validate;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;

const PROTOCOL_VERSION: &str = "2024-11-05";

struct Session {
    project: Project,
    sim: Option<Sim>,
    scene_cache: Option<Scene>,
    scene_name: Option<String>,
    gpu: Option<Gpu>,
    revision: u64,
    last_event_idx: usize,
    inputs: std::collections::BTreeMap<String, bool>,
    notes_path: PathBuf,
    shots_dir: PathBuf,
}

impl Session {
    fn new(project: Project) -> Session {
        let notes_path = project.root.join(".aether").join("notes.json");
        let shots_dir = project.root.join(".aether").join("shots");
        Session {
            project,
            sim: None,
            scene_cache: None,
            scene_name: None,
            gpu: None,
            revision: 1,
            last_event_idx: 0,
            inputs: Default::default(),
            notes_path,
            shots_dir,
        }
    }

    fn scene_path(&self, scene: Option<&str>) -> PathBuf {
        self.project.scene_path(scene)
    }

    fn ensure_sim(&mut self) -> Result<&mut Sim> {
        if self.sim.is_none() {
            let (sim, v) = headless::load_sim(&self.project, self.scene_name.as_deref())?;
            self.scene_cache = Some(Scene::parse(&v)?);
            self.sim = Some(sim);
            self.last_event_idx = 0;
        }
        Ok(self.sim.as_mut().unwrap())
    }

    fn reload(&mut self) -> Result<()> {
        let (sim, v) = headless::load_sim(&self.project, self.scene_name.as_deref())?;
        self.scene_cache = Some(Scene::parse(&v)?);
        self.sim = Some(sim);
        self.last_event_idx = 0;
        self.inputs.clear();
        Ok(())
    }

    fn ensure_gpu(&mut self) -> Result<&mut Gpu> {
        if self.gpu.is_none() {
            let instance = render::create_instance();
            let (_a, device, queue, info) = render::request_device(&instance, None)?;
            self.gpu = Some(Gpu::new(device, queue, info, wgpu::TextureFormat::Rgba8UnormSrgb));
        }
        Ok(self.gpu.as_mut().unwrap())
    }
}

// ---------------------------------------------------------------------------
// JSON pointer helpers with @id entity addressing
// ---------------------------------------------------------------------------

fn resolve_segment<'a>(target: &'a Value, seg: &str) -> Option<Value> {
    // returns a "key" that can index into `target`: numbers for arrays, strings for objects
    if let Some(arr) = target.as_array() {
        if let Some(id) = seg.strip_prefix('@') {
            let idx = arr.iter().position(|e| e.get("id").and_then(|v| v.as_str()) == Some(id))?;
            return Some(Value::from(idx));
        }
        if seg == "-" {
            return Some(Value::String("-".into()));
        }
        let n: usize = seg.parse().ok()?;
        if n < arr.len() {
            return Some(Value::from(n));
        }
        return None;
    }
    Some(Value::String(seg.to_string()))
}

fn unescape(seg: &str) -> String {
    seg.replace("~1", "/").replace("~0", "~")
}

fn apply_patch(doc: &mut Value, ops: &[Value]) -> Result<()> {
    for op in ops {
        let kind = op.get("op").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("patch op missing `op`"))?;
        let path = op.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("patch op missing `path`"))?;
        let segs: Vec<String> = path.split('/').skip(1).map(unescape).collect();
        if segs.is_empty() {
            bail!("cannot patch the document root");
        }
        // walk to parent
        let mut cur = &mut *doc;
        for i in 0..segs.len() - 1 {
            let key = resolve_segment(cur, &segs[i]).ok_or_else(|| anyhow!("path segment `{}` not found in `{path}`", segs[i]))?;
            cur = match key {
                Value::Number(n) => &mut cur.as_array_mut().unwrap()[n.as_u64().unwrap() as usize],
                Value::String(s) => cur.as_object_mut().unwrap().get_mut(&s).ok_or_else(|| anyhow!("key `{s}` not found in `{path}`"))?,
                _ => unreachable!(),
            };
        }
        let last = &segs[segs.len() - 1];
        let key = resolve_segment(cur, last);
        match kind {
            "add" => {
                let val = op.get("value").cloned().unwrap_or(Value::Null);
                if let Some(arr) = cur.as_array_mut() {
                    match key {
                        Some(Value::Number(n)) => arr.insert(n.as_u64().unwrap() as usize, val),
                        Some(Value::String(s)) if s == "-" => arr.push(val),
                        _ => bail!("bad array index `{last}` in add `{path}`"),
                    }
                } else if let Some(obj) = cur.as_object_mut() {
                    obj.insert(last.clone(), val);
                } else {
                    bail!("cannot add at `{path}`");
                }
            }
            "replace" => {
                let val = op.get("value").cloned().unwrap_or(Value::Null);
                if let Some(arr) = cur.as_array_mut() {
                    let idx = match key {
                        Some(Value::Number(n)) => n.as_u64().unwrap() as usize,
                        _ => bail!("bad array index `{last}` in replace `{path}`"),
                    };
                    if idx >= arr.len() {
                        bail!("index {idx} out of range in replace `{path}`");
                    }
                    arr[idx] = val;
                } else if let Some(obj) = cur.as_object_mut() {
                    if !obj.contains_key(last) {
                        bail!("key `{last}` does not exist in replace `{path}` (use add)");
                    }
                    obj.insert(last.clone(), val);
                } else {
                    bail!("cannot replace at `{path}`");
                }
            }
            "remove" => {
                if let Some(arr) = cur.as_array_mut() {
                    let idx = match key {
                        Some(Value::Number(n)) => n.as_u64().unwrap() as usize,
                        _ => bail!("bad array index `{last}` in remove `{path}`"),
                    };
                    if idx >= arr.len() {
                        bail!("index {idx} out of range in remove `{path}`");
                    }
                    arr.remove(idx);
                } else if let Some(obj) = cur.as_object_mut() {
                    if obj.remove(last).is_none() {
                        bail!("key `{last}` does not exist in remove `{path}`");
                    }
                } else {
                    bail!("cannot remove at `{path}`");
                }
            }
            other => bail!("unsupported patch op `{other}` (supported: add, replace, remove)"),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// base64 (for returning screenshots as MCP image content)
// ---------------------------------------------------------------------------

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

// ---------------------------------------------------------------------------
// Tool catalogue
// ---------------------------------------------------------------------------

fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "project_info",
            "description": "Project summary: manifest, scenes, behaviours, engine version and the current session state.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "project_create",
            "description": "Create a new Aether project from a template (`garden` or `empty`). Returns the folder path.",
            "inputSchema": { "type": "object", "properties": {
                "name": { "type": "string", "description": "Folder / project name" },
                "template": { "type": "string", "enum": ["garden", "empty"], "default": "garden" }
            }, "required": ["name"] }
        }),
        json!({
            "name": "scene_read",
            "description": "Read a scene file as canonical JSON (entities, transforms, components, meta).",
            "inputSchema": { "type": "object", "properties": { "scene": { "type": "string", "description": "Scene path relative to project root; defaults to the main scene" } } }
        }),
        json!({
            "name": "scene_patch",
            "description": "Apply RFC-6902-style ops (add/replace/remove) to a scene. Paths may address entities by id with @id, e.g. /entities/@player/transform/position. The whole scene is validated before anything is written; invalid patches are rejected with rule codes and leave the file untouched.",
            "inputSchema": { "type": "object", "properties": {
                "scene": { "type": "string" },
                "ops": { "type": "array", "items": { "type": "object", "properties": {
                    "op": { "type": "string", "enum": ["add", "replace", "remove"] },
                    "path": { "type": "string" },
                    "value": {}
                }, "required": ["op", "path"] } }
            }, "required": ["ops"] }
        }),
        json!({
            "name": "entity_add",
            "description": "Add a new entity (id, tags, transform, components) to a scene. Validated before writing.",
            "inputSchema": { "type": "object", "properties": {
                "scene": { "type": "string" },
                "entity": { "type": "object", "properties": {
                    "id": { "type": "string" }, "tags": { "type": "array", "items": { "type": "string" } },
                    "transform": { "type": "object" }, "components": { "type": "array", "items": { "type": "object" } }
                }, "required": ["id", "components"] }
            }, "required": ["entity"] }
        }),
        json!({
            "name": "entity_remove",
            "description": "Remove an entity by id from a scene. Validated before writing.",
            "inputSchema": { "type": "object", "properties": { "scene": { "type": "string" }, "id": { "type": "string" } }, "required": ["id"] }
        }),
        json!({
            "name": "asset_list",
            "description": "List model assets in <project>/assets with sizes, and whether each parses.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "asset_inspect",
            "description": "Inspect a .glb/.obj model (AI-generated assets from Tripo/Meshy/Hyper3D/Blender fit): returns triangle/vertex counts, materials, texture sizes and bounds. Use the bounds size for colliders and placement.",
            "inputSchema": { "type": "object", "properties": { "path": { "type": "string", "description": "Path relative to the project root, or an absolute path" } }, "required": ["path"] }
        }),
        json!({
            "name": "asset_import",
            "description": "Import a .glb/.obj model into <project>/assets/ and optionally append an entity to a scene with an auto-sized box collider (collider: static|dynamic|none). Validated before writing. Returns the asset path, bounds and the created entity id.",
            "inputSchema": { "type": "object", "properties": {
                "path": { "type": "string", "description": "Source .glb/.obj file (absolute or relative to the project root)" },
                "name": { "type": "string", "description": "Asset name inside assets/ (defaults to the file stem)" },
                "id": { "type": "string", "description": "If given, also add an entity with this id to the scene" },
                "position": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                "scale": { "type": "number", "default": 1.0 },
                "collider": { "type": "string", "enum": ["static", "dynamic", "none"], "default": "static" },
                "scene": { "type": "string" }
            }, "required": ["path"] }
        }),
        json!({
            "name": "behaviour_list",
            "description": "List behaviour modules in the project.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "behaviour_read",
            "description": "Read the source of behaviours/<name>.rhai.",
            "inputSchema": { "type": "object", "properties": { "name": { "type": "string" } }, "required": ["name"] }
        }),
        json!({
            "name": "behaviour_write",
            "description": "Create or overwrite a behaviour script. The source is compiled before writing; syntax errors are rejected with the compiler message. API: fn tick(ctx) / optional fn start(ctx); ctx.input, ctx.set_vel, ctx.set_pos, ctx.set_rot, ctx.set_scale, ctx.set_emissive, ctx.find, ctx.dist_to, ctx.count_active, ctx.emit, ctx.prop_*, ctx.st_* (persistent state), ctx.time, ctx.dt, ctx.tick.",
            "inputSchema": { "type": "object", "properties": {
                "name": { "type": "string", "description": "Module name without .rhai" },
                "source": { "type": "string" }
            }, "required": ["name", "source"] }
        }),
        json!({
            "name": "validate",
            "description": "Run the deterministic scene validator. Returns findings with stable rule codes (use explain_rule to look one up).",
            "inputSchema": { "type": "object", "properties": { "scene": { "type": "string" } } }
        }),
        json!({
            "name": "critic_check",
            "description": "Deeper check: validate the scene, compile every behaviour, build the simulation and run one tick to surface runtime/script errors.",
            "inputSchema": { "type": "object", "properties": { "scene": { "type": "string" } } }
        }),
        json!({
            "name": "play_start",
            "description": "Start (or restart) a deterministic play session from the current files on disk.",
            "inputSchema": { "type": "object", "properties": { "scene": { "type": "string" } } }
        }),
        json!({
            "name": "play_step",
            "description": "Advance the play session by N fixed ticks (default 60 = 1 second). Returns tick, state hash, outcome, new events, script errors and remaining targets.",
            "inputSchema": { "type": "object", "properties": { "ticks": { "type": "integer", "default": 60 } } }
        }),
        json!({
            "name": "play_input",
            "description": "Set held input actions for the play session. Actions: forward, back, left, right, jump.",
            "inputSchema": { "type": "object", "properties": { "actions": { "type": "object", "additionalProperties": { "type": "boolean" } } }, "required": ["actions"] }
        }),
        json!({
            "name": "play_query",
            "description": "Query the current play state: entity positions, active flags, velocity, events, camera.",
            "inputSchema": { "type": "object", "properties": { "full": { "type": "boolean", "default": false } } }
        }),
        json!({
            "name": "play_capture",
            "description": "Render the current play state to a PNG offscreen (no window needed) and return it as an image. Optionally step forward first. Use this to SEE what the game looks like after a change.",
            "inputSchema": { "type": "object", "properties": {
                "ticks": { "type": "integer", "default": 0, "description": "Ticks to advance before capturing" },
                "width": { "type": "integer", "default": 1280 },
                "height": { "type": "integer", "default": 720 },
                "out": { "type": "string", "description": "Optional output path; defaults to <project>/.aether/shots/shot_<tick>.png" }
            } }
        }),
        json!({
            "name": "play_profile",
            "description": "Measure raw simulation throughput of the project (no rendering): ms/tick, ticks per second, realtime headroom, entity/script/particle counts. Use it to spot performance regressions after edits.",
            "inputSchema": { "type": "object", "properties": { "ticks": { "type": "integer", "default": 600 } } }
        }),
        json!({
            "name": "critic_play",
            "description": "Autopilot playtest: a deterministic bot tries to collect every `orb` and reach the `goal`. Reports ticks, events, stuck ticks, script errors, remaining targets and whether the game is completable. Does not disturb the interactive session.",
            "inputSchema": { "type": "object", "properties": { "maxTicks": { "type": "integer", "default": 3600 } } }
        }),
        json!({
            "name": "replay_verify",
            "description": "Determinism self-check: simulate N ticks twice from a fresh start and compare state hashes.",
            "inputSchema": { "type": "object", "properties": { "ticks": { "type": "integer", "default": 300 } } }
        }),
        json!({
            "name": "explain_rule",
            "description": "Explain a validator/rule code (e.g. AE102), or list all rules when no code is given.",
            "inputSchema": { "type": "object", "properties": { "code": { "type": "string" } } }
        }),
        json!({
            "name": "notes_append",
            "description": "Record a short note about this project for future sessions.",
            "inputSchema": { "type": "object", "properties": { "note": { "type": "string" } }, "required": ["note"] }
        }),
        json!({
            "name": "notes_read",
            "description": "Read notes recorded by earlier sessions.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
    ]
}

// ---------------------------------------------------------------------------
// Tool implementations
// ---------------------------------------------------------------------------

fn ok_text(text: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": false })
}

fn err_text(text: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": true })
}

fn write_scene(project: &Project, scene: Option<&str>, value: &Value) -> Result<()> {
    let path = project.scene_path(scene);
    std::fs::write(&path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

fn validate_and_parse(project: &Project, value: &Value) -> std::result::Result<Vec<validate::Finding>, String> {
    let findings = validate::validate_value(project, value);
    let errs: Vec<&validate::Finding> = findings.iter().filter(|f| f.severity == "error").collect();
    if !errs.is_empty() {
        let msg = errs.iter().map(|f| format!("{}: {}", f.code, f.message)).collect::<Vec<_>>().join("; ");
        return Err(format!("validation failed: {msg}"));
    }
    if let Err(e) = Scene::parse(value) {
        return Err(format!("schema error: {e}"));
    }
    Ok(findings)
}

fn call_tool(sess: &mut Session, name: &str, args: &Value) -> Value {
    match dispatch(sess, name, args) {
        Ok(v) => v,
        Err(e) => err_text(format!("{e:#}")),
    }
}

fn dispatch(sess: &mut Session, name: &str, args: &Value) -> Result<Value> {
    match name {
        "project_info" => {
            let p = &sess.project;
            let v = json!({
                "name": p.manifest.name,
                "root": p.root.display().to_string(),
                "engine": format!("aether {}", crate::project::ENGINE_VERSION),
                "mainScene": p.manifest.main_scene,
                "tickRate": p.manifest.tick_rate,
                "resolution": p.manifest.resolution,
                "scenes": p.list_scenes(),
                "behaviours": p.list_behaviours(),
                "session": {
                    "revision": sess.revision,
                    "playing": sess.sim.is_some(),
                    "tick": sess.sim.as_ref().map(|s| s.tick),
                    "gpu": sess.gpu.as_ref().map(|g| g.info.clone()),
                },
                "actions": headless::ACTIONS,
            });
            Ok(ok_text(serde_json::to_string_pretty(&v)?))
        }
        "project_create" => {
            let name = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`name` is required"))?;
            let template = args.get("template").and_then(|v| v.as_str()).unwrap_or("garden");
            let dir = sess.project.root.join(name);
            let written = crate::template::create_project(&dir, template)?;
            Ok(ok_text(serde_json::to_string_pretty(&json!({"dir": dir.display().to_string(), "files": written}))?))
        }
        "scene_read" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let v = sess.project.load_scene_value(scene)?;
            Ok(ok_text(serde_json::to_string_pretty(&v)?))
        }
        "scene_patch" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let ops = args.get("ops").and_then(|v| v.as_array()).ok_or_else(|| anyhow!("`ops` array is required"))?;
            let mut v = sess.project.load_scene_value(scene)?;
            if let Err(e) = apply_patch(&mut v, ops) {
                return Ok(err_text(format!("patch rejected: {e:#}")));
            }
            match validate_and_parse(&sess.project, &v) {
                Err(e) => Ok(err_text(format!("{e} — nothing was written"))),
                Ok(findings) => {
                    write_scene(&sess.project, scene, &v)?;
                    sess.revision += 1;
                    sess.sim = None; // force reload on next play
                    Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": true, "revision": sess.revision, "warnings": findings}))?))
                }
            }
        }
        "entity_add" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let entity = args.get("entity").ok_or_else(|| anyhow!("`entity` is required"))?;
            if entity.get("id").and_then(|v| v.as_str()).is_none() {
                bail!("entity.id is required");
            }
            let mut v = sess.project.load_scene_value(scene)?;
            let ents = v.get_mut("entities").and_then(|e| e.as_array_mut()).ok_or_else(|| anyhow!("scene has no entities array"))?;
            if ents.iter().any(|e| e.get("id") == entity.get("id")) {
                bail!("entity id `{}` already exists", entity["id"]);
            }
            ents.push(entity.clone());
            match validate_and_parse(&sess.project, &v) {
                Err(e) => Ok(err_text(format!("{e} — nothing was written"))),
                Ok(findings) => {
                    write_scene(&sess.project, scene, &v)?;
                    sess.revision += 1;
                    sess.sim = None;
                    Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": true, "revision": sess.revision, "warnings": findings}))?))
                }
            }
        }
        "entity_remove" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let id = args.get("id").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`id` is required"))?;
            let mut v = sess.project.load_scene_value(scene)?;
            let ents = v.get_mut("entities").and_then(|e| e.as_array_mut()).ok_or_else(|| anyhow!("scene has no entities array"))?;
            let before = ents.len();
            ents.retain(|e| e.get("id").and_then(|v| v.as_str()) != Some(id));
            if ents.len() == before {
                bail!("entity `{id}` not found");
            }
            match validate_and_parse(&sess.project, &v) {
                Err(e) => Ok(err_text(format!("{e} — nothing was written"))),
                Ok(findings) => {
                    write_scene(&sess.project, scene, &v)?;
                    sess.revision += 1;
                    sess.sim = None;
                    Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": true, "revision": sess.revision, "warnings": findings}))?))
                }
            }
        }
        "asset_list" => {
            let dir = sess.project.root.join("assets");
            let mut items = vec![];
            if let Ok(rd) = std::fs::read_dir(&dir) {
                let mut names: Vec<PathBuf> = rd
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && matches!(p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(), Some("glb" | "obj" | "gltf")))
                    .collect();
                names.sort();
                for p in names {
                    let rel = format!("assets/{}", p.file_name().and_then(|s| s.to_str()).unwrap_or(""));
                    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    match assets::load_model(&p) {
                        Ok(m) => items.push(json!({"asset": rel, "bytes": size, "triangles": m.triangles, "vertices": m.vertices, "boundsSize": m.bounds_size(), "ok": true})),
                        Err(e) => items.push(json!({"asset": rel, "bytes": size, "ok": false, "error": format!("{e:#}")})),
                    }
                }
            }
            Ok(ok_text(serde_json::to_string_pretty(&json!({"assets": items}))?))
        }
        "asset_inspect" => {
            let p = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`path` is required"))?;
            let path = resolve_asset_path(sess, p);
            let model = assets::load_model(&path)?;
            Ok(ok_text(serde_json::to_string_pretty(&assets::summarize(&model))?))
        }
        "asset_import" => {
            let p = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`path` is required"))?;
            let path = resolve_asset_path(sess, p);
            let pos = match args.get("position").and_then(|v| v.as_array()) {
                Some(a) if a.len() == 3 => Some([a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_f64().unwrap_or(0.0) as f32, a[2].as_f64().unwrap_or(0.0) as f32]),
                _ => None,
            };
            let opts = headless::ImportOpts {
                name: args.get("name").and_then(|v| v.as_str()).map(|s| s.to_string()),
                id: args.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()),
                position: pos,
                scale: args.get("scale").and_then(|v| v.as_f64()).map(|v| v as f32),
                collider: args.get("collider").and_then(|v| v.as_str()).map(|s| s.to_string()),
                scene: args.get("scene").and_then(|v| v.as_str()).map(|s| s.to_string()),
            };
            let out = headless::import_model(&sess.project, &path, &opts)?;
            sess.revision += 1;
            sess.sim = None;
            Ok(ok_text(serde_json::to_string_pretty(&out)?))
        }
        "behaviour_list" => Ok(ok_text(serde_json::to_string_pretty(&sess.project.list_behaviours())?)),
        "behaviour_read" => {
            let n = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`name` is required"))?;
            let p = sess.project.behaviours_dir().join(format!("{n}.rhai"));
            let src = std::fs::read_to_string(&p).map_err(|_| anyhow!("behaviour `{n}` not found"))?;
            Ok(ok_text(src))
        }
        "behaviour_write" => {
            let n = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`name` is required"))?;
            let src = args.get("source").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`source` is required"))?;
            if !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                bail!("invalid behaviour name `{n}`");
            }
            if let Err(e) = crate::script::compile_check(src) {
                return Ok(err_text(format!("compile error — nothing was written:\n{e}")));
            }
            let dir = sess.project.behaviours_dir();
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join(format!("{n}.rhai")), src)?;
            sess.revision += 1;
            sess.sim = None;
            Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": true, "module": n, "bytes": src.len(), "revision": sess.revision}))?))
        }
        "validate" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let v = sess.project.load_scene_value(scene)?;
            let findings = validate::validate_value(&sess.project, &v);
            let errs = findings.iter().filter(|f| f.severity == "error").count();
            Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": errs == 0, "errors": errs, "findings": findings}))?))
        }
        "critic_check" => {
            let scene = args.get("scene").and_then(|v| v.as_str());
            let v = sess.project.load_scene_value(scene)?;
            let findings = validate::validate_value(&sess.project, &v);
            let errs: Vec<String> = findings.iter().filter(|f| f.severity == "error").map(|f| format!("{}: {}", f.code, f.message)).collect();
            if !errs.is_empty() {
                return Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": false, "stage": "validate", "errors": errs, "findings": findings}))?));
            }
            match Sim::from_project(&sess.project, &v) {
                Err(e) => Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": false, "stage": "compile", "errors": [format!("{e:#}")]}))?)),
                Ok(mut sim) => {
                    sim.step_n(30);
                    let ok = sim.errors.is_empty();
                    Ok(ok_text(serde_json::to_string_pretty(&json!({
                        "ok": ok, "stage": "runtime", "ticks": 30, "errors": sim.errors,
                        "warnings": findings.iter().filter(|f| f.severity == "warning").collect::<Vec<_>>(),
                        "events": sim.events, "hash": format!("{:016x}", sim.state_hash())
                    }))?))
                }
            }
        }
        "play_start" => {
            if let Some(s) = args.get("scene").and_then(|v| v.as_str()) {
                sess.scene_name = Some(s.to_string());
            }
            sess.reload()?;
            let sim = sess.sim.as_ref().unwrap();
            Ok(ok_text(serde_json::to_string_pretty(&json!({
                "ok": true, "tick": sim.tick, "entities": sim.ids.len(),
                "hash": format!("{:016x}", sim.state_hash()),
                "player": sim.player.map(|i| sim.ids[i].clone()),
                "targets": (0..sim.ids.len()).filter(|&i| sim.tags[i].iter().any(|t| t == "orb" || t == "goal")).count()
            }))?))
        }
        "play_step" => {
            let ticks = args.get("ticks").and_then(|v| v.as_u64()).unwrap_or(60) as u32;
            let sim = sess.ensure_sim()?;
            let start_ev = sim.events.len();
            sim.step_n(ticks);
            let new_events: Vec<_> = sim.events[start_ev.min(sim.events.len())..].to_vec();
            let remaining = (0..sim.ids.len()).filter(|&i| sim.active[i] && sim.tags[i].iter().any(|t| t == "orb")).count();
            let p = sim.player.unwrap_or(0);
            Ok(ok_text(serde_json::to_string_pretty(&json!({
                "tick": sim.tick, "time": sim.time,
                "hash": format!("{:016x}", sim.state_hash()),
                "outcome": sim.outcome,
                "player": { "pos": sim.pos[p], "vel": sim.vel[p], "grounded": sim.grounded[p] },
                "orbsLeft": remaining,
                "events": new_events,
                "errors": sim.errors,
            }))?))
        }
        "play_input" => {
            let actions = args.get("actions").and_then(|v| v.as_object()).ok_or_else(|| anyhow!("`actions` object is required"))?;
            let updates: Vec<(String, bool)> = actions.iter().map(|(k, v)| (k.clone(), v.as_bool().unwrap_or(false))).collect();
            {
                let sim = sess.ensure_sim()?;
                for (k, down) in &updates {
                    sim.set_input(k, *down);
                }
            }
            for (k, down) in updates {
                sess.inputs.insert(k, down);
            }
            Ok(ok_text(serde_json::to_string_pretty(&json!({"ok": true, "inputs": sess.inputs}))?))
        }
        "play_query" => {
            let full = args.get("full").and_then(|v| v.as_bool()).unwrap_or(false);
            let sim = sess.ensure_sim()?;
            Ok(ok_text(serde_json::to_string_pretty(&sim.state_json(full))?))
        }
        "play_capture" => {
            let ticks = args.get("ticks").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let width = args.get("width").and_then(|v| v.as_u64()).unwrap_or(1280) as u32;
            let height = args.get("height").and_then(|v| v.as_u64()).unwrap_or(720) as u32;
            let (tick, sim_clone) = {
                let sim = sess.ensure_sim()?;
                if ticks > 0 {
                    sim.step_n(ticks);
                }
                (sim.tick, sim.clone())
            };
            let scene = sess.scene_cache.clone().ok_or_else(|| anyhow!("scene not loaded"))?;
            let out = match args.get("out").and_then(|v| v.as_str()) {
                Some(p) => PathBuf::from(p),
                None => sess.shots_dir.join(format!("shot_{tick:05}.png")),
            };
            let project = sess.project.clone();
            let gpu = sess.ensure_gpu()?;
            headless::shot_to_png(&project, gpu, &scene, &sim_clone, width, height, &out)?;
            let bytes = std::fs::read(&out)?;
            Ok(json!({
                "content": [
                    { "type": "text", "text": serde_json::to_string_pretty(&json!({"out": out.display().to_string(), "tick": tick, "width": width, "height": height, "hash": format!("{:016x}", sim_clone.state_hash())}))? },
                    { "type": "image", "data": b64(&bytes), "mimeType": "image/png" }
                ],
                "isError": false
            }))
        }
        "play_profile" => {
            let ticks = args.get("ticks").and_then(|v| v.as_u64()).unwrap_or(600) as u32;
            let v = headless::profile(&sess.project, sess.scene_name.as_deref(), ticks)?;
            Ok(ok_text(serde_json::to_string_pretty(&v)?))
        }
        "critic_play" => {
            let max_ticks = args.get("maxTicks").and_then(|v| v.as_u64()).unwrap_or(3600) as u32;
            let (mut sim, _) = headless::load_sim(&sess.project, sess.scene_name.as_deref())?;
            let report = headless::autopilot(&mut sim, max_ticks);
            Ok(ok_text(serde_json::to_string_pretty(&serde_json::to_value(&report)?)?))
        }
        "replay_verify" => {
            let ticks = args.get("ticks").and_then(|v| v.as_u64()).unwrap_or(300) as u32;
            let (mut a, _) = headless::load_sim(&sess.project, sess.scene_name.as_deref())?;
            let (mut b, _) = headless::load_sim(&sess.project, sess.scene_name.as_deref())?;
            headless::simulate(&mut a, ticks, &[]);
            headless::simulate(&mut b, ticks, &[]);
            let ha = format!("{:016x}", a.state_hash());
            let hb = format!("{:016x}", b.state_hash());
            Ok(ok_text(serde_json::to_string_pretty(&json!({"deterministic": ha == hb, "hash1": ha, "hash2": hb, "ticks": ticks}))?))
        }
        "explain_rule" => match args.get("code").and_then(|v| v.as_str()) {
            Some(c) => match validate::explain(c) {
                Some(v) => Ok(ok_text(serde_json::to_string_pretty(&v)?)),
                None => Ok(err_text(format!("unknown rule code `{c}`"))),
            },
            None => {
                let all: Vec<Value> = validate::rule_table().iter().map(|(c, sev, title, desc)| json!({"code": c, "severity": sev, "title": title, "description": desc})).collect();
                Ok(ok_text(serde_json::to_string_pretty(&json!(all))?))
            }
        },
        "notes_append" => {
            let note = args.get("note").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("`note` is required"))?;
            let mut arr = read_notes(&sess.notes_path);
            arr.push(json!({"tick": sess.sim.as_ref().map(|s| s.tick), "note": note}));
            if let Some(parent) = sess.notes_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&sess.notes_path, serde_json::to_string_pretty(&arr)?)?;
            Ok(ok_text(format!("noted ({} notes total)", arr.len())))
        }
        "notes_read" => {
            let arr = read_notes(&sess.notes_path);
            Ok(ok_text(serde_json::to_string_pretty(&arr)?))
        }
        other => Ok(err_text(format!("unknown tool `{other}`"))),
    }
}

/// Resolve a model path: absolute as-is, otherwise relative to the project root first, then cwd.
fn resolve_asset_path(sess: &Session, p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        return pb;
    }
    let in_proj = sess.project.root.join(p);
    if in_proj.exists() { in_proj } else { pb }
}

fn read_notes(path: &PathBuf) -> Vec<Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Value>>(&s).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// JSON-RPC loop
// ---------------------------------------------------------------------------

fn handle_message(sess: &mut Session, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result: Result<Value> = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "aether", "version": crate::project::ENGINE_VERSION },
            "instructions": "Aether Engine MCP server. Workflow: project_info -> scene_read -> scene_patch / behaviour_write (each write is validated) -> critic_check -> play_start / play_step / play_capture (look at the image!) -> critic_play to prove the game is completable. Use explain_rule to understand any rule code."
        })),
        "notifications/initialized" | "notifications/cancelled" | "notifications/roots/list_changed" => return None,
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "resources/list" => Ok(json!({ "resources": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            Ok(call_tool(sess, name, &args))
        }
        other => Err(anyhow!("method not found: {other}")),
    };
    match (id, result) {
        (Some(id), Ok(r)) => Some(json!({ "jsonrpc": "2.0", "id": id, "result": r })),
        (Some(id), Err(e)) => Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32603, "message": format!("{e:#}") } })),
        (None, _) => None,
    }
}

pub fn serve(project: &PathBuf) -> Result<()> {
    let p = Project::open(project)?;
    let mut sess = Session::new(p);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(out, "{}", json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":format!("parse error: {e}")}}));
                let _ = out.flush();
                continue;
            }
        };
        if let Some(resp) = handle_message(&mut sess, &msg) {
            let _ = writeln!(out, "{}", resp);
            let _ = out.flush();
        }
    }
    Ok(())
}

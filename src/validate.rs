//! Deterministic, rule-based scene validation. Every finding carries a stable code
//! that an AI agent can look up with `explain_rule`.
#![allow(dead_code)]

use crate::project::{Project, SHAPES};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Clone, Debug)]
pub struct Finding {
    pub severity: &'static str, // "error" | "warning" | "info"
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

impl Finding {
    pub fn err(code: &'static str, msg: impl Into<String>) -> Self {
        Finding { severity: "error", code, message: msg.into(), entity: None, path: None, hint: None }
    }
    pub fn warn(code: &'static str, msg: impl Into<String>) -> Self {
        Finding { severity: "warning", code, message: msg.into(), entity: None, path: None, hint: None }
    }
    pub fn with_entity(mut self, e: &str) -> Self {
        self.entity = Some(e.to_string());
        self
    }
    pub fn with_hint(mut self, h: &str) -> Self {
        self.hint = Some(h.to_string());
        self
    }
}

/// Rule catalogue: code -> (title, explanation, hint)
pub fn rule_table() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    &[
        ("AE101", "error", "Unknown component type", "Components must be one of: mesh, collider, rigidbody, script, light, camera."),
        ("AE102", "error", "Unknown mesh shape", "shape must be one of: box, sphere, plane, cylinder, cone, torus, pyramid, octa."),
        ("AE103", "error", "Duplicate entity id", "Every entity id must be unique inside a scene; scripts address entities by id and tag."),
        ("AE104", "error", "Missing or malformed field", "A required field is missing or has the wrong JSON type."),
        ("AE105", "error", "Script module not found", "A script component references behaviours/<module>.rhai which does not exist."),
        ("AE106", "error", "Invalid transform", "Transform position/rotation/scale must be finite numbers and scale must be non-zero."),
        ("AE107", "error", "Unknown rigidbody kind", "kind must be static, dynamic or kinematic."),
        ("AE108", "error", "Colour out of range", "Material colours must be RGB values in 0..=1."),
        ("AE109", "error", "Camera target not found", "A camera's target must name an existing entity id or tag."),
        ("AE110", "error", "Script does not compile", "The behaviour file has a syntax error; fix it before running."),
        ("AE111", "error", "Material value out of range", "roughness and metallic must be within 0..=1."),
        ("AE112", "error", "Unknown pattern", "material.pattern must be none, checker, stripes, bricks, planks, grid or tiles."),
        ("AE113", "error", "Unknown collider shape", "collider.shape must be box, sphere or capsule."),
        ("AE114", "error", "Unknown camera kind", "camera.kind must be orbit, follow or fixed."),
        ("AE115", "error", "Field of view out of range", "camera.fov must be between 10 and 150 degrees."),
        ("AE116", "error", "Empty scene", "A scene needs at least one entity."),
        ("AE117", "error", "Model asset not found", "A mesh shape of the form \"model:<path>\" must point to an existing .glb or .obj file inside the project (usually assets/<file>). Import one with asset_import / `aether import-model`."),
        ("AE118", "error", "Model asset failed to parse", "The .glb/.obj file exists but could not be parsed. Supported: glTF 2.0 binary (.glb) and Wavefront (.obj); plain .gltf is not supported."),
        ("AE201", "warning", "No camera in scene", "Nothing will render without a camera component; add one with type camera."),
        ("AE202", "warning", "Multiple cameras", "Only the first camera in the scene is used."),
        ("AE203", "warning", "No mesh in scene", "The scene has no mesh components, so the frame will only show the sky."),
        ("AE204", "warning", "Sun is off", "meta.environment.sun.intensity is 0, so the scene is lit only by ambient light."),
        ("AE205", "warning", "Unknown top-level key", "Unknown keys in meta or scene are ignored by the engine."),
        ("AE206", "warning", "Water material on non-plane", "material.water is designed for shape \"plane\"; other shapes still work but look odd."),
        ("AE207", "warning", "Dynamic body without collider", "A dynamic rigidbody without a collider falls through the world."),
        ("AE208", "warning", "Script props are unused", "Script props are passed through to ctx.prop_*(); double-check names."),
    ]
}

pub fn explain(code: &str) -> Option<Value> {
    for (c, sev, title, desc) in rule_table() {
        if c.eq_ignore_ascii_case(code) {
            return Some(serde_json::json!({
                "code": c, "severity": sev, "title": title, "description": desc
            }));
        }
    }
    None
}

fn is_finite3(a: &Value) -> Option<[f32; 3]> {
    let arr = a.as_array()?;
    if arr.len() != 3 {
        return None;
    }
    let mut o = [0.0f32; 3];
    for i in 0..3 {
        let f = arr[i].as_f64()? as f32;
        if !f.is_finite() {
            return None;
        }
        o[i] = f;
    }
    Some(o)
}

fn in_unit(c: [f32; 3]) -> bool {
    c.iter().all(|v| (0.0..=1.0).contains(v))
}

pub fn validate_value(project: &Project, scene: &Value) -> Vec<Finding> {
    let mut out: Vec<Finding> = vec![];
    let root = match scene.as_object() {
        Some(o) => o,
        None => {
            out.push(Finding::err("AE104", "scene root must be a JSON object"));
            return out;
        }
    };
    for k in root.keys() {
        if k != "meta" && k != "entities" {
            out.push(Finding::warn("AE205", format!("unknown top-level key `{k}`")));
        }
    }
    let entities = match root.get("entities").and_then(|e| e.as_array()) {
        Some(a) => a,
        None => {
            out.push(Finding::err("AE104", "scene is missing the `entities` array"));
            return out;
        }
    };
    if entities.is_empty() {
        out.push(Finding::err("AE116", "scene has no entities"));
    }

    // meta checks
    let mut sun_intensity = 3.2f32;
    if let Some(meta) = root.get("meta") {
        if let Some(m) = meta.as_object() {
            for k in m.keys() {
                if !["environment", "render", "gravity"].contains(&k.as_str()) {
                    out.push(Finding::warn("AE205", format!("unknown meta key `{k}`")));
                }
            }
            if let Some(i) = meta.pointer("/environment/sun/intensity").and_then(|v| v.as_f64()) {
                sun_intensity = i as f32;
            }
        }
    }
    if sun_intensity <= 0.0 {
        out.push(Finding::warn("AE204", "meta.environment.sun.intensity is 0; scene is lit only by ambient light"));
    }

    // collect ids first
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut tags: BTreeMap<String, usize> = BTreeMap::new();
    for (i, e) in entities.iter().enumerate() {
        if let Some(id) = e.get("id").and_then(|v| v.as_str()) {
            if id.is_empty() {
                out.push(Finding::err("AE104", format!("entities[{i}].id is empty")));
            } else if ids.insert(id.to_string(), i).is_some() {
                out.push(Finding::err("AE103", format!("duplicate entity id `{id}`")).with_entity(id));
            }
            tags.entry(id.to_string()).or_insert(i);
        }
        if let Some(ts) = e.get("tags").and_then(|v| v.as_array()) {
            for t in ts {
                if let Some(s) = t.as_str() {
                    tags.entry(s.to_string()).or_insert(i);
                }
            }
        }
    }

    let mut cameras = 0usize;
    let mut meshes = 0usize;

    for (i, e) in entities.iter().enumerate() {
        let eid = e.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let label = if eid.is_empty() { format!("entities[{i}]") } else { eid.clone() };
        if e.get("id").and_then(|v| v.as_str()).is_none() {
            out.push(Finding::err("AE104", format!("entities[{i}] is missing string `id`")));
        }
        if let Some(t) = e.get("tags") {
            if !t.is_array() {
                out.push(Finding::err("AE104", format!("`{label}`: tags must be an array of strings")).with_entity(&eid));
            }
        }
        // transform
        if let Some(tr) = e.get("transform") {
            let ok_pos = tr.get("position").map(|p| is_finite3(p).is_some()).unwrap_or(true);
            let ok_rot = tr.get("rotation").map(|p| is_finite3(p).is_some()).unwrap_or(true);
            let scale = tr.get("scale").map(|p| is_finite3(p));
            if !ok_pos || !ok_rot || matches!(scale, Some(None)) {
                out.push(Finding::err("AE106", format!("`{label}`: transform has a non-numeric or non-finite value")).with_entity(&eid));
            }
            if let Some(Some(s)) = scale {
                if s.iter().any(|v| v.abs() < 1e-6) {
                    out.push(Finding::err("AE106", format!("`{label}`: transform.scale has a zero component")).with_entity(&eid));
                }
            }
        }
        let comps = match e.get("components").and_then(|c| c.as_array()) {
            Some(c) => c,
            None => {
                out.push(Finding::err("AE104", format!("`{label}`: components must be an array")).with_entity(&eid));
                continue;
            }
        };
        let mut has_mesh = false;
        let mut has_dynamic = false;
        let mut has_collider = false;
        for (ci, c) in comps.iter().enumerate() {
            let ctype = c.get("type").and_then(|t| t.as_str()).unwrap_or("");
            let at = format!("{label}.components[{ci}]");
            match ctype {
                "mesh" => {
                    has_mesh = true;
                    meshes += 1;
                    let shape = c.get("shape").and_then(|s| s.as_str()).unwrap_or("");
                    if let Some(rel) = shape.strip_prefix("model:") {
                        if rel.is_empty() || !project.file_exists(rel) {
                            out.push(
                                Finding::err("AE117", format!("`{at}`: model `{rel}` not found (expected {})", project.root.join(rel).display()))
                                    .with_entity(&eid)
                                    .with_hint("import it with asset_import / `aether import-model`"),
                            );
                        } else if let Some(bytes) = project.read_bytes(rel) {
                            let ext = rel.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                            let stem = rel.rsplit('/').next().unwrap_or(rel).rsplit('.').next().unwrap_or("model").to_string();
                            let dir = rel.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
                            let side = |n: &str| project.read_bytes(&format!("{dir}/{n}"));
                            let res = if project.is_packed() {
                                crate::assets::load_model_cached_bytes(rel, &bytes, &ext, &stem, &side)
                            } else {
                                crate::assets::load_model_cached(&project.root.join(rel))
                            };
                            if let Err(e) = res {
                                out.push(Finding::err("AE118", format!("`{at}`: model `{rel}` failed to parse: {e:#}")).with_entity(&eid));
                            }
                        }
                    } else if !SHAPES.contains(&shape) {
                        out.push(Finding::err("AE102", format!("`{at}`: unknown shape `{shape}`")).with_entity(&eid).with_hint("use one of: box, sphere, plane, cylinder, cone, torus, pyramid, octa, or model:<path>.glb"));
                    }
                    if let Some(m) = c.get("material") {
                        if let Some(col) = m.get("color") {
                            match is_finite3(col) {
                                Some(c3) if in_unit(c3) => {}
                                Some(_) => out.push(Finding::err("AE108", format!("`{at}`: material.color out of 0..=1")).with_entity(&eid)),
                                None => out.push(Finding::err("AE104", format!("`{at}`: material.color must be [r,g,b]")).with_entity(&eid)),
                            }
                        }
                        if let Some(em) = m.get("emissive") {
                            match is_finite3(em) {
                                Some(c3) if c3.iter().all(|v| (0.0..=1.0).contains(v)) => {}
                                _ => out.push(Finding::err("AE108", format!("`{at}`: material.emissive out of 0..=1")).with_entity(&eid)),
                            }
                        }
                        for key in ["roughness", "metallic"] {
                            if let Some(v) = m.get(key).and_then(|v| v.as_f64()) {
                                if !(0.0..=1.0).contains(&v) {
                                    out.push(Finding::err("AE111", format!("`{at}`: material.{key} must be in 0..=1")).with_entity(&eid));
                                }
                            }
                        }
                        if let Some(p) = m.get("pattern").and_then(|v| v.as_str()) {
                            if !["none", "checker", "stripes", "bricks", "planks", "grid", "tiles"].contains(&p) {
                                out.push(Finding::err("AE112", format!("`{at}`: unknown pattern `{p}`")).with_entity(&eid).with_hint("use none, checker, stripes, bricks, planks, grid or tiles"));
                            }
                        }
                        if m.get("water").and_then(|v| v.as_bool()).unwrap_or(false) && shape != "plane" {
                            out.push(Finding::warn("AE206", format!("`{at}`: water material on shape `{shape}`")).with_entity(&eid));
                        }
                    }
                }
                "collider" => {
                    has_collider = true;
                    let shape = c.get("shape").and_then(|s| s.as_str()).unwrap_or("");
                    if !["box", "sphere", "capsule"].contains(&shape) {
                        out.push(Finding::err("AE113", format!("`{at}`: unknown collider shape `{shape}`")).with_entity(&eid));
                    }
                    if let Some(sz) = c.get("size") {
                        match is_finite3(sz) {
                            Some(s) if s.iter().all(|v| *v > 0.0) => {}
                            _ => out.push(Finding::err("AE104", format!("`{at}`: collider.size must be three positive numbers")).with_entity(&eid)),
                        }
                    }
                }
                "rigidbody" => {
                    let kind = c.get("kind").and_then(|s| s.as_str()).unwrap_or("");
                    if !["static", "dynamic", "kinematic"].contains(&kind) {
                        out.push(Finding::err("AE107", format!("`{at}`: unknown rigidbody kind `{kind}`")).with_entity(&eid));
                    }
                    if kind == "dynamic" {
                        has_dynamic = true;
                    }
                }
                "script" => {
                    let module = c.get("module").and_then(|s| s.as_str()).unwrap_or("");
                    if module.is_empty() {
                        out.push(Finding::err("AE104", format!("`{at}`: script.module is required")).with_entity(&eid));
                    } else {
                        let rel = format!("behaviours/{module}.rhai");
                        match project.read_text(&rel) {
                            None => out.push(
                                Finding::err("AE105", format!("`{at}`: behaviour `{module}` not found at behaviours/{module}.rhai"))
                                    .with_entity(&eid)
                                    .with_hint("create it with behaviour_write"),
                            ),
                            Some(src) => {
                                if let Err(err) = crate::script::compile_check(&src) {
                                    out.push(
                                        Finding::err("AE110", format!("`{at}`: behaviour `{module}` does not compile: {err}"))
                                            .with_entity(&eid),
                                    );
                                }
                            }
                        }
                    }
                    if let Some(p) = c.get("props") {
                        if !p.is_object() {
                            out.push(Finding::err("AE104", format!("`{at}`: script.props must be an object")).with_entity(&eid));
                        }
                    }
                }
                "light" => {
                    if let Some(i) = c.get("intensity").and_then(|v| v.as_f64()) {
                        if i < 0.0 {
                            out.push(Finding::err("AE104", format!("`{at}`: light.intensity must be >= 0")).with_entity(&eid));
                        }
                    }
                    if let Some(r) = c.get("range").and_then(|v| v.as_f64()) {
                        if r <= 0.0 {
                            out.push(Finding::err("AE104", format!("`{at}`: light.range must be > 0")).with_entity(&eid));
                        }
                    }
                }
                "camera" => {
                    cameras += 1;
                    let kind = c.get("kind").and_then(|s| s.as_str()).unwrap_or("orbit");
                    if !["orbit", "follow", "fixed"].contains(&kind) {
                        out.push(Finding::err("AE114", format!("`{at}`: unknown camera kind `{kind}`")).with_entity(&eid));
                    }
                    if let Some(f) = c.get("fov").and_then(|v| v.as_f64()) {
                        if !(10.0..=150.0).contains(&f) {
                            out.push(Finding::err("AE115", format!("`{at}`: camera.fov {f} outside 10..150")).with_entity(&eid));
                        }
                    }
                    if kind == "orbit" {
                        match c.get("target").and_then(|v| v.as_str()) {
                            None => out.push(Finding::err("AE104", format!("`{at}`: orbit camera needs `target`")).with_entity(&eid)),
                            Some(t) => {
                                if !tags.contains_key(t) {
                                    out.push(Finding::err("AE109", format!("`{at}`: camera target `{t}` does not exist")).with_entity(&eid));
                                }
                            }
                        }
                    }
                }
                "" => out.push(Finding::err("AE104", format!("`{at}`: component is missing `type`")).with_entity(&eid)),
                other => out.push(Finding::err("AE101", format!("`{at}`: unknown component type `{other}`")).with_entity(&eid)),
            }
        }
        if has_dynamic && !has_collider && !has_mesh {
            out.push(Finding::warn("AE207", format!("`{label}`: dynamic body has no collider")).with_entity(&eid));
        }
        let _ = has_mesh;
    }

    if cameras == 0 {
        out.push(Finding::warn("AE201", "scene has no camera; nothing will be rendered"));
    } else if cameras > 1 {
        out.push(Finding::warn("AE202", format!("scene has {cameras} cameras; the first one is used")));
    }
    if meshes == 0 {
        out.push(Finding::warn("AE203", "scene has no mesh components"));
    }
    out
}

pub fn has_errors(f: &[Finding]) -> bool {
    f.iter().any(|x| x.severity == "error")
}

//! Deterministic fixed-tick simulation: scripts -> physics -> camera.
//! Same build + same initial state + same inputs => identical state hash.
#![allow(dead_code)]

use crate::math::*;
use crate::project::{Component, Project, Scene};
use crate::script::{build_engine, json_to_dyn, Ctx, SimEvent, WorldBuf};
use anyhow::{bail, Result};
use rhai::{Dynamic, Engine, Map, AST};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct Aabb {
    pub center: V3,
    pub half: V3,
}

#[derive(Clone, Debug)]
pub struct DynBody {
    pub entity: usize,
    pub radius: f32,
    pub gravity_scale: f32,
    pub bounciness: f32,
    pub is_player: bool,
}

#[derive(Clone)]
pub struct ScriptInst {
    pub entity: usize,
    pub module: String,
    pub ast: AST,
    pub state: Map,
    pub props: Map,
    pub started: bool,
}

#[derive(Clone, Debug)]
pub struct CameraState {
    pub eye: V3,
    pub target: V3,
    pub fov_deg: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        CameraState { eye: [0.0, 4.0, 12.0], target: [0.0, 1.0, 0.0], fov_deg: 60.0 }
    }
}

#[derive(Clone, Debug)]
struct CamRuntime {
    focus: V3,
    tick0: i64,
}

#[derive(Clone)]
pub struct Sim {
    pub scene: Scene,
    pub tick_rate: u32,
    pub tick: i64,
    pub time: f32,
    pub gravity: f32,
    pub ids: Vec<String>,
    pub tags: Vec<Vec<String>>,
    pub pos: Vec<V3>,
    pub vel: Vec<V3>,
    pub rot: Vec<V3>,
    pub quat: Vec<[f32; 4]>,
    pub scale: Vec<V3>,
    pub active: Vec<bool>,
    pub grounded: Vec<bool>,
    pub emissive_override: Vec<Option<V3>>,
    pub spawn: Vec<V3>,
    pub statics: Vec<Aabb>,
    pub bodies: Vec<DynBody>,
    pub player: Option<usize>,
    pub scripts: Vec<ScriptInst>,
    pub events: Vec<SimEvent>,
    pub logs: Vec<String>,
    pub input: HashMap<String, bool>,
    pub camera: CameraState,
    cam_rt: Option<CamRuntime>,
    pub errors: Vec<String>,
    pub outcome: Option<String>,
    /// Shared script blackboard (persisted across ticks).
    pub globals: BTreeMap<String, f64>,
    pub rng: u64,
    engine: Arc<Engine>,
    pub kill_y: f32,
}

impl Sim {
    pub fn from_project(project: &Project, scene_value: &serde_json::Value) -> Result<Sim> {
        let scene = Scene::parse(scene_value)?;
        let engine = Arc::new(build_engine());
        let n = scene.entities.len();
        let mut ids = Vec::with_capacity(n);
        let mut tags = Vec::with_capacity(n);
        let mut pos = Vec::with_capacity(n);
        let mut vel = Vec::with_capacity(n);
        let mut rot = Vec::with_capacity(n);
        let mut quat = Vec::with_capacity(n);
        let mut scale = Vec::with_capacity(n);
        let mut active = Vec::with_capacity(n);
        let mut grounded = Vec::with_capacity(n);
        let mut emissive_override = Vec::with_capacity(n);
        let mut statics = vec![];
        let mut bodies = vec![];
        let mut scripts = vec![];
        let mut player = None;

        for (i, e) in scene.entities.iter().enumerate() {
            ids.push(e.id.clone());
            let mut t = e.tags.clone();
            t.push(e.id.clone());
            tags.push(t);
            let p = e.transform.position;
            pos.push(p);
            vel.push([0.0, 0.0, 0.0]);
            rot.push(e.transform.rotation);
            quat.push(quat_from_euler(e.transform.rotation));
            scale.push(e.transform.scale);
            active.push(e.active.unwrap_or(true));
            grounded.push(false);
            emissive_override.push(None);

            if e.tags.iter().any(|t| t == "player") && player.is_none() {
                player = Some(i);
            }

            // colliders
            let rb_kind = e.rigidbody().map(|r| r.0).unwrap_or("static");
            if let Some((shape, size, cradius)) = e.collider() {
                if rb_kind != "dynamic" && shape == "box" {
                    let half = match size {
                        Some(s) => [0.5 * s[0] * e.transform.scale[0], 0.5 * s[1] * e.transform.scale[1], 0.5 * s[2] * e.transform.scale[2]],
                        None => [0.5 * e.transform.scale[0], 0.5 * e.transform.scale[1], 0.5 * e.transform.scale[2]],
                    };
                    statics.push(Aabb { center: p, half });
                }
                let _ = cradius;
            }
            if rb_kind == "dynamic" {
                let (_, rb_radius, gscale, bounce) = e.rigidbody().unwrap();
                let cradius = e.collider().and_then(|c| c.2);
                let r = rb_radius.or(cradius).unwrap_or(0.5) * e.transform.scale[0].abs().max(e.transform.scale[1].abs());
                bodies.push(DynBody {
                    entity: i,
                    radius: r,
                    gravity_scale: gscale.unwrap_or(1.0),
                    bounciness: bounce.unwrap_or(0.0),
                    is_player: e.tags.iter().any(|t| t == "player"),
                });
            }

            if let Some((module, props)) = e.script() {
                let path = project.behaviours_dir().join(format!("{module}.rhai"));
                let src = match std::fs::read_to_string(&path) {
                    Ok(s) => s,
                    Err(_) => bail!("behaviour `{module}` not found at {}", path.display()),
                };
                let ast = match engine.compile(&src) {
                    Ok(a) => a,
                    Err(err) => bail!("behaviour `{module}` does not compile: {err}"),
                };
                let mut pm = Map::new();
                for (k, v) in props {
                    pm.insert(k.as_str().into(), json_to_dyn(v));
                }
                scripts.push(ScriptInst { entity: i, module: module.to_string(), ast, state: Map::new(), props: pm, started: false });
            }
        }

        let mut sim = Sim {
            gravity: scene.meta.gravity,
            tick_rate: project.manifest.tick_rate.max(1),
            tick: 0,
            time: 0.0,
            ids,
            tags,
            pos,
            vel,
            rot,
            quat,
            scale,
            active,
            grounded,
            emissive_override,
            spawn: vec![],
            statics,
            bodies,
            player,
            scripts,
            events: vec![],
            logs: vec![],
            input: HashMap::new(),
            camera: CameraState::default(),
            cam_rt: None,
            errors: vec![],
            outcome: None,
            globals: BTreeMap::new(),
            rng: 0x9E37_79B9_7F4A_7C15,
            engine,
            kill_y: -30.0,
            scene,
        };
        sim.spawn = sim.pos.clone();
        // initial camera placement (without smoothing) so tick 0 renders sensibly
        sim.update_camera(0.0, true);
        Ok(sim)
    }

    pub fn index_of(&self, key: &str) -> Option<usize> {
        (0..self.ids.len()).find(|&i| self.ids[i] == key || self.tags[i].iter().any(|t| t == key))
    }

    pub fn dt(&self) -> f32 {
        1.0 / self.tick_rate as f32
    }

    pub fn set_input(&mut self, action: &str, down: bool) {
        self.input.insert(action.to_string(), down);
    }

    pub fn clear_input(&mut self) {
        self.input.clear();
    }

    /// Advance the simulation by exactly one fixed tick.
    pub fn step(&mut self) {
        let dt = self.dt();
        self.time = self.tick as f32 * dt;

        // 1. scripts (entity order = deterministic)
        for si in 0..self.scripts.len() {
            let me = self.scripts[si].entity;
            if !self.active[me] {
                continue;
            }
            let buf = WorldBuf {
                ids: self.ids.clone(),
                tags: self.tags.clone(),
                pos: self.pos.clone(),
                vel: self.vel.clone(),
                rot: self.rot.clone(),
                scale: self.scale.clone(),
                active: self.active.clone(),
                grounded: self.grounded.clone(),
                emissive: self.emissive_override.clone(),
                tick: self.tick,
                dt,
                time: self.time,
                input: self.input.clone(),
                props: self.scripts[si].props.clone(),
                state: self.scripts[si].state.clone(),
                globals: self.globals.clone(),
                me,
                events: vec![],
                rng: self.rng,
                logs: vec![],
            };
            let shared = Arc::new(Mutex::new(buf));
            let ctx = Ctx(shared.clone());
            let engine = self.engine.clone();
            let inst = &mut self.scripts[si];
            let mut scope = rhai::Scope::new();
            let has_fn = |name: &str| inst.ast.iter_functions().any(|f| f.name == name && f.params.len() == 1);
            let mut call_err: Option<String> = None;
            if !inst.started {
                if has_fn("start") {
                    if let Err(e) = engine.call_fn::<Dynamic>(&mut scope, &inst.ast, "start", (ctx.clone(),)) {
                        call_err = Some(format!("start: {e}"));
                    }
                }
                inst.started = true;
            }
            if has_fn("tick") && call_err.is_none() {
                if let Err(e) = engine.call_fn::<Dynamic>(&mut scope, &inst.ast, "tick", (ctx.clone(),)) {
                    call_err = Some(format!("tick: {e}"));
                }
            }
            let mut buf = shared.lock().unwrap();
            self.pos = buf.pos.clone();
            self.vel = buf.vel.clone();
            self.rot = buf.rot.clone();
            self.scale = buf.scale.clone();
            self.active = buf.active.clone();
            self.emissive_override = buf.emissive.clone();
            self.rng = buf.rng;
            self.events.extend(buf.events.iter().cloned());
            self.logs.extend(buf.logs.iter().cloned());
            inst.state = std::mem::take(&mut buf.state);
            self.globals = std::mem::take(&mut buf.globals);
            // scripts may inject inputs (autoplay); keep the changes
            for (k, v) in buf.input.iter() {
                self.input.insert(k.clone(), *v);
            }
            if let Some(err) = call_err {
                let msg = format!("[{}] {}", inst.module, err);
                if self.errors.len() < 32 && !self.errors.contains(&msg) {
                    self.errors.push(msg);
                }
            }
        }

        // 2. physics
        let g = self.gravity;
        for bi in 0..self.bodies.len() {
            let b = self.bodies[bi].clone();
            let ei = b.entity;
            if !self.active[ei] {
                continue;
            }
            self.vel[ei][1] -= g * b.gravity_scale * dt;
            self.pos[ei] = add(self.pos[ei], mul(self.vel[ei], dt));
            let mut grounded = false;
            for s in &self.statics {
                let p = self.pos[ei];
                let mn = [s.center[0] - s.half[0], s.center[1] - s.half[1], s.center[2] - s.half[2]];
                let mx = [s.center[0] + s.half[0], s.center[1] + s.half[1], s.center[2] + s.half[2]];
                let closest = [p[0].clamp(mn[0], mx[0]), p[1].clamp(mn[1], mx[1]), p[2].clamp(mn[2], mx[2])];
                let d = sub(p, closest);
                let dist2 = dot(d, d);
                if dist2 >= b.radius * b.radius {
                    continue;
                }
                let (n, pen) = if dist2 > 1e-10 {
                    let dist = dist2.sqrt();
                    (mul(d, 1.0 / dist), b.radius - dist)
                } else {
                    // centre is inside the box: escape through the nearest face
                    let dxn = p[0] - mn[0];
                    let dxp = mx[0] - p[0];
                    let dyn_ = p[1] - mn[1];
                    let dyp = mx[1] - p[1];
                    let dzn = p[2] - mn[2];
                    let dzp = mx[2] - p[2];
                    let mut best = (dyp, [0.0f32, 1.0, 0.0]);
                    if dxn < best.0 {
                        best = (dxn, [-1.0, 0.0, 0.0]);
                    }
                    if dxp < best.0 {
                        best = (dxp, [1.0, 0.0, 0.0]);
                    }
                    if dyn_ < best.0 {
                        best = (dyn_, [0.0, -1.0, 0.0]);
                    }
                    if dzn < best.0 {
                        best = (dzn, [0.0, 0.0, -1.0]);
                    }
                    if dzp < best.0 {
                        best = (dzp, [0.0, 0.0, 1.0]);
                    }
                    (best.1, best.0 + b.radius)
                };
                self.pos[ei] = add(self.pos[ei], mul(n, pen));
                let vn = dot(self.vel[ei], n);
                if vn < 0.0 {
                    let k = if b.bounciness > 0.0 { 1.0 + b.bounciness } else { 1.0 };
                    self.vel[ei] = sub(self.vel[ei], mul(n, vn * k));
                }
                if n[1] > 0.5 {
                    grounded = true;
                }
            }
            self.grounded[ei] = grounded;

            // fell off the world -> respawn at spawn point
            if self.pos[ei][1] < self.kill_y {
                self.pos[ei] = self.spawn[ei];
                self.vel[ei] = [0.0, 0.0, 0.0];
                self.grounded[ei] = false;
                self.events.push(SimEvent { tick: self.tick, name: "fell".into(), value: Some(self.ids[ei].clone()) });
            }

            // rolling ball rotation for the player
            if b.is_player && grounded {
                let v = self.vel[ei];
                let vx = v[0];
                let vz = v[2];
                let speed = (vx * vx + vz * vz).sqrt();
                if speed > 0.05 {
                    // axis = up x v  => (vz, 0, -vx) / speed
                    let axis = [vz / speed, 0.0, -vx / speed];
                    let angle = speed * dt / b.radius;
                    let dq = quat_from_axis_angle(axis, angle);
                    self.quat[ei] = quat_mul(dq, self.quat[ei]);
                    self.rot[ei] = euler_from_quat(self.quat[ei]);
                }
            }
        }

        // 3. camera
        self.update_camera(dt, false);

        // 4. outcome detection
        if self.outcome.is_none() {
            if let Some(ev) = self.events.iter().rev().find(|e| e.name == "win" || e.name == "lose") {
                self.outcome = Some(ev.name.clone());
            }
        }
        self.tick += 1;
    }

    pub fn step_n(&mut self, n: u32) {
        for _ in 0..n {
            self.step();
        }
    }

    fn update_camera(&mut self, dt: f32, snap: bool) {
        let cam = self.scene.entities.iter().find_map(|e| match e.camera() {
            Some(Component::Camera { kind, target, distance, yaw, pitch, fov, sway, smoothing, position, look_at }) => Some((
                kind.clone(),
                target.clone(),
                *distance,
                *yaw,
                *pitch,
                *fov,
                *sway,
                *smoothing,
                *position,
                *look_at,
            )),
            _ => None,
        });
        let Some((kind, target, distance, yaw, pitch, fov, sway, smoothing, position, look_at)) = cam else {
            // fall back to a fixed overview camera
            self.camera = CameraState::default();
            return;
        };
        let fov_deg = fov.unwrap_or(60.0);
        match kind.as_str() {
            "fixed" => {
                let eye = position.unwrap_or([0.0, 5.0, 12.0]);
                let tgt = look_at.unwrap_or([0.0, 1.0, 0.0]);
                self.camera = CameraState { eye, target: tgt, fov_deg };
            }
            _ => {
                let ti = target.as_deref().and_then(|t| self.index_of(t)).unwrap_or(0);
                let desired = self.pos[ti];
                let smooth = smoothing.unwrap_or(if kind == "follow" { 0.0 } else { 5.0 });
                let rt = self.cam_rt.get_or_insert(CamRuntime { focus: desired, tick0: self.tick });
                if snap || smooth <= 0.0 {
                    rt.focus = desired;
                } else {
                    let a = 1.0 - (-smooth * dt).exp();
                    rt.focus = lerp3(rt.focus, desired, a);
                }
                let focus = rt.focus;
                let dist = distance.unwrap_or(12.0);
                let mut yaw = yaw.unwrap_or(0.0);
                let pitch = pitch.unwrap_or(0.5).clamp(0.05, 1.45);
                if let Some(sw) = sway {
                    let elapsed = (self.tick - rt.tick0) as f32 / self.tick_rate as f32;
                    yaw += (elapsed * 0.22).sin() * sw;
                }
                let eye = [
                    focus[0] + pitch.cos() * yaw.sin() * dist,
                    focus[1] + pitch.sin() * dist,
                    focus[2] + pitch.cos() * yaw.cos() * dist,
                ];
                self.camera = CameraState { eye, target: focus, fov_deg };
            }
        }
    }

    /// FNV-1a hash of the full dynamic state; used to prove determinism.
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |bytes: &[u8]| {
            for b in bytes {
                h ^= *b as u64;
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        };
        mix(&self.tick.to_le_bytes());
        for (k, v) in &self.globals {
            mix(k.as_bytes());
            mix(&v.to_bits().to_le_bytes());
        }
        for i in 0..self.ids.len() {
            for v in self.pos[i] {
                mix(&v.to_bits().to_le_bytes());
            }
            for v in self.vel[i] {
                mix(&v.to_bits().to_le_bytes());
            }
            for v in self.quat[i] {
                mix(&v.to_bits().to_le_bytes());
            }
            mix(&[self.active[i] as u8, self.grounded[i] as u8]);
        }
        h
    }

    pub fn state_json(&self, full: bool) -> serde_json::Value {
        let mut ents = vec![];
        for i in 0..self.ids.len() {
            let mut o = serde_json::json!({
                "id": self.ids[i],
                "pos": self.pos[i],
                "active": self.active[i],
            });
            if full {
                o["vel"] = serde_json::json!(self.vel[i]);
                o["grounded"] = serde_json::json!(self.grounded[i]);
                o["rot"] = serde_json::json!(self.rot[i]);
            }
            ents.push(o);
        }
        let events: Vec<serde_json::Value> = self
            .events
            .iter()
            .map(|e| serde_json::json!({"tick": e.tick, "name": e.name, "value": e.value}))
            .collect();
        serde_json::json!({
            "tick": self.tick,
            "time": self.time,
            "hash": format!("{:016x}", self.state_hash()),
            "outcome": self.outcome,
            "entities": ents,
            "events": events,
            "logs": self.logs,
            "errors": self.errors,
            "globals": self.globals,
            "camera": { "eye": self.camera.eye, "target": self.camera.target, "fov": self.camera.fov_deg },
        })
    }
}

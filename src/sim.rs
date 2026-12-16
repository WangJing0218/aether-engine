//! Deterministic fixed-tick simulation: scripts -> physics -> camera.
//! Same build + same initial state + same inputs => identical state hash.
#![allow(dead_code)]

use crate::math::*;
use crate::physics::{self, Shape};
use crate::project::{Component, Project, Scene};
use crate::script::{build_engine, json_to_dyn, Ctx, HudCmd, Particle, RayWorld, SimEvent, WorldBuf};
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
    pub shape: Shape,
    pub inv_mass: f32,
    pub gravity_scale: f32,
    pub bounciness: f32,
    pub friction: f32,
    pub damping: f32,
    pub is_player: bool,
}

/// One contact recorded during the physics step (read by scripts as hit_*).
#[derive(Clone, Debug)]
pub struct Contact {
    pub entity: usize,
    pub other: Option<usize>,
    pub normal: V3,
    pub depth: f32,
    pub speed: f32,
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
    pub static_spheres: Vec<(V3, f32)>,
    pub bodies: Vec<DynBody>,
    /// Contacts from the previous physics step.
    pub contacts: Vec<Contact>,
    /// Screen flash (rgb, strength) requested by scripts; decays every tick.
    pub flash: [f32; 4],
    /// Per-entity inverse mass (0 = static / scripted).
    pub inv_mass: Vec<f32>,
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
    /// Deterministic GPU particles (spawned via ctx.burst / ctx.burst_self).
    pub particles: Vec<Particle>,
    /// Immediate-mode HUD commands for the current tick.
    pub hud: Vec<HudCmd>,
    /// Sound effect names queued for the current tick (drained by the window player).
    pub audio: Vec<String>,
    /// Skeletal animation state per entity: clip name, local time, speed.
    pub anim_name: Vec<String>,
    pub anim_time: Vec<f32>,
    pub anim_speed: Vec<f32>,
    /// Cross-fade state: previous clip + its time, remaining blend seconds, blend duration.
    pub anim_prev: Vec<String>,
    pub anim_prev_time: Vec<f32>,
    pub anim_blend: Vec<f32>,
    pub anim_blend_dur: Vec<f32>,
    /// Camera shake amount (decays every tick).
    pub shake: f32,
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
        let mut static_spheres: Vec<(V3, f32)> = vec![];
        let mut bodies = vec![];
        let mut scripts = vec![];
        let mut anim_name = Vec::with_capacity(n);
        let mut anim_time = Vec::with_capacity(n);
        let mut anim_speed = Vec::with_capacity(n);
        let mut anim_prev: Vec<String> = Vec::with_capacity(n);
        let mut anim_prev_time: Vec<f32> = Vec::with_capacity(n);
        let mut anim_blend: Vec<f32> = Vec::with_capacity(n);
        let mut anim_blend_dur: Vec<f32> = Vec::with_capacity(n);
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
            let (mut an, mut aspd) = (String::new(), 1.0f32);
            for c in &e.components {
                if let Component::Mesh { animation, anim_speed, .. } = c {
                    if let Some(a) = animation {
                        an = a.clone();
                    }
                    if let Some(sp) = anim_speed {
                        aspd = *sp;
                    }
                }
            }
            anim_name.push(an);
            anim_time.push(0.0);
            anim_speed.push(aspd);
            anim_prev.push(String::new());
            anim_prev_time.push(0.0);
            anim_blend.push(0.0);
            anim_blend_dur.push(0.22);

            // colliders
            let rb_kind = e.rigidbody().map(|r| r.0).unwrap_or("static");
            if let Some((cshape, size, cradius)) = e.collider() {
                if rb_kind != "dynamic" {
                    if cshape == "box" {
                        let half = match size {
                            Some(s) => [0.5 * s[0] * e.transform.scale[0], 0.5 * s[1] * e.transform.scale[1], 0.5 * s[2] * e.transform.scale[2]],
                            None => [0.5 * e.transform.scale[0], 0.5 * e.transform.scale[1], 0.5 * e.transform.scale[2]],
                        };
                        statics.push(Aabb { center: p, half });
                    } else {
                        let r = cradius.unwrap_or(0.5) * e.transform.scale[0].abs().max(e.transform.scale[1].abs());
                        static_spheres.push((p, r));
                    }
                }
            }
            if rb_kind == "dynamic" {
                let (_, rb_radius, gscale, bounce) = e.rigidbody().unwrap();
                let (friction, damping) = e.rigidbody_friction();
                let cshape = e.collider().map(|c| c.0).unwrap_or("sphere");
                let cradius = e.collider().and_then(|c| c.2);
                let csize = e.collider().and_then(|c| c.1);
                let shape = if cshape == "box" {
                    let half = match csize {
                        Some(sz) => [0.5 * sz[0] * e.transform.scale[0], 0.5 * sz[1] * e.transform.scale[1], 0.5 * sz[2] * e.transform.scale[2]],
                        None => [0.5 * e.transform.scale[0], 0.5 * e.transform.scale[1], 0.5 * e.transform.scale[2]],
                    };
                    Shape::Box3(half)
                } else {
                    let r = rb_radius.or(cradius).unwrap_or(0.5) * e.transform.scale[0].abs().max(e.transform.scale[1].abs());
                    Shape::Sphere(r)
                };
                bodies.push(DynBody {
                    entity: i,
                    inv_mass: shape.inv_mass(),
                    shape,
                    gravity_scale: gscale.unwrap_or(1.0),
                    bounciness: bounce.unwrap_or(0.0),
                    friction,
                    damping,
                    is_player: e.tags.iter().any(|t| t == "player"),
                });
            }

            if let Some((module, props)) = e.script() {
                let rel = format!("behaviours/{module}.rhai");
                let src = match project.read_text(&rel) {
                    Some(s) => s,
                    None => bail!("behaviour `{module}` not found at {rel}"),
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
            static_spheres,
            bodies,
            contacts: vec![],
            flash: [0.0; 4],
            inv_mass: vec![],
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
            particles: vec![],
            hud: vec![],
            audio: vec![],
            anim_name,
            anim_time,
            anim_speed,
            anim_prev,
            anim_prev_time,
            anim_blend,
            anim_blend_dur,
            shake: 0.0,
            rng: 0x9E37_79B9_7F4A_7C15,
            engine,
            kill_y: -30.0,
            scene,
        };
        sim.spawn = sim.pos.clone();
        let mut inv_mass = vec![0.0f32; n];
        for b in &sim.bodies {
            inv_mass[b.entity] = b.inv_mass;
        }
        sim.inv_mass = inv_mass;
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

        // per-tick transient channels
        self.hud.clear();
        self.audio.clear();
        // advance skeletal animation clocks (deterministic)
        for i in 0..self.anim_time.len() {
            self.anim_time[i] += self.anim_speed[i] * dt;
            if self.anim_blend[i] > 0.0 {
                self.anim_prev_time[i] += self.anim_speed[i] * dt;
                self.anim_blend[i] = (self.anim_blend[i] - dt).max(0.0);
            }
        }
        // camera shake decay
        if self.shake > 0.0 {
            self.shake = (self.shake - dt * 2.6).max(0.0);
        }

        // 0. raycast world snapshot (shared by every script this tick)
        let ray_world = Arc::new(RayWorld {
            boxes: self.statics.iter().map(|a| (a.center, a.half)).collect(),
            spheres: self.static_spheres.clone(),
            bodies: self.bodies.iter().map(|b| (b.entity, b.shape)).collect(),
        });

        // 1. behaviours (entity order = deterministic). Built-in modules run as native Rust
        //    (no interpreter, no snapshot); everything else goes through the Rhai interpreter.
        for si in 0..self.scripts.len() {
            let me = self.scripts[si].entity;
            if !self.active[me] {
                continue;
            }
            if crate::native::is_native(&self.scripts[si].module) {
                let module = self.scripts[si].module.clone();
                let props = self.scripts[si].props.clone();
                let mut state = std::mem::take(&mut self.scripts[si].state);
                let mut started = self.scripts[si].started;
                if let Err(err) = crate::native::run(self, me, &module, &props, &mut state, &mut started) {
                    let msg = format!("[{module}] {err}");
                    if self.errors.len() < 32 && !self.errors.contains(&msg) {
                        self.errors.push(msg);
                    }
                }
                self.scripts[si].state = state;
                self.scripts[si].started = started;
                continue;
            }
            let mut hit_count = 0i64;
            let mut hit_speed = 0.0f64;
            let mut hit_normal = [0.0f64; 3];
            let mut hit_other = String::new();
            for c in &self.contacts {
                if c.entity == me {
                    hit_count += 1;
                    if (c.speed as f64) > hit_speed {
                        hit_speed = c.speed as f64;
                        hit_normal = [c.normal[0] as f64, c.normal[1] as f64, c.normal[2] as f64];
                        hit_other = c.other.map(|o| self.ids[o].clone()).unwrap_or_default();
                    }
                }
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
                particles: self.particles.clone(),
                hit_count,
                hit_speed,
                hit_normal,
                hit_other,
                ray_id: String::new(),
                ray_t: 0.0,
                ray_normal: [0.0; 3],
                flash: self.flash,
                inv_mass: self.inv_mass.clone(),
                ray_world: ray_world.clone(),
                hud: self.hud.clone(),
                audio: self.audio.clone(),
                anim_name: String::new(),
                anim_reset: false,
                anim_speed: self.anim_speed[me],
                anim_blend_dur: self.anim_blend_dur[me],
                shake: self.shake,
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
            self.particles = std::mem::take(&mut buf.particles);
            self.flash = buf.flash;
            self.hud = std::mem::take(&mut buf.hud);
            self.audio = std::mem::take(&mut buf.audio);
            if !buf.anim_name.is_empty() && buf.anim_name != self.anim_name[me] {
                // cross-fade from the current clip into the new one
                self.anim_prev[me] = self.anim_name[me].clone();
                self.anim_prev_time[me] = self.anim_time[me];
                self.anim_blend_dur[me] = buf.anim_blend_dur.max(0.0);
                self.anim_blend[me] = self.anim_blend_dur[me];
                self.anim_name[me] = buf.anim_name.clone();
                self.anim_time[me] = 0.0;
            } else if !buf.anim_name.is_empty() && buf.anim_reset {
                self.anim_time[me] = 0.0;
            }
            self.anim_speed[me] = buf.anim_speed;
            if buf.shake > self.shake {
                self.shake = buf.shake;
            }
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

        // 1b. particles (deterministic integration)
        if !self.particles.is_empty() {
            for p in self.particles.iter_mut() {
                p.vel[1] -= p.gravity * dt;
                p.pos = add(p.pos, mul(p.vel, dt));
                p.life -= dt;
            }
            self.particles.retain(|p| p.life > 0.0);
        }

        // 2. physics: integrate -> collide with statics -> dynamic pairs
        self.step_physics(dt);

        // screen flash decay
        if self.flash[3] > 0.0 {
            self.flash[3] = (self.flash[3] - dt * 2.4).max(0.0);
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

    // ---- HUD / audio helpers used by native behaviours ----
    pub fn play_anim(&mut self, i: usize, name: &str) {
        if i < self.anim_name.len() && self.anim_name[i] != name {
            self.anim_prev[i] = self.anim_name[i].clone();
            self.anim_prev_time[i] = self.anim_time[i];
            self.anim_blend[i] = self.anim_blend_dur[i];
            self.anim_name[i] = name.to_string();
            self.anim_time[i] = 0.0;
        }
    }
    pub fn shake_cam(&mut self, amount: f32) {
        if amount > self.shake {
            self.shake = amount.min(2.0);
        }
    }
    pub fn sfx(&mut self, name: &str) {
        self.audio.push(name.to_string());
    }
    pub fn hud_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.hud.push(HudCmd::Rect { x, y, w, h, color });
    }
    pub fn hud_text(&mut self, x: f32, y: f32, px: f32, text: impl Into<String>, color: [f32; 4]) {
        self.hud.push(HudCmd::Text { x, y, px, text: text.into(), color });
    }
    pub fn hud_text_c(&mut self, cx: f32, y: f32, px: f32, text: &str, color: [f32; 4]) {
        let w = text.chars().count() as f32 * 6.0 * (px / 7.0);
        self.hud_text(cx - w * 0.5, y, px, text, color);
    }
    pub fn hud_bar(&mut self, x: f32, y: f32, w: f32, h: f32, frac: f32, fg: [f32; 4], bg: [f32; 4]) {
        self.hud_rect(x, y, w, h, bg);
        self.hud_rect(x, y, w * frac.clamp(0.0, 1.0), h, fg);
    }

    /// Rigid-body style physics step: gravity, damping, integration, static and dynamic contacts
    /// with restitution + Coulomb friction + momentum exchange.
    fn step_physics(&mut self, dt: f32) {
        self.contacts.clear();
        // 2a. integrate
        for bi in 0..self.bodies.len() {
            let b = self.bodies[bi].clone();
            let ei = b.entity;
            if !self.active[ei] {
                continue;
            }
            self.vel[ei][1] -= self.gravity * b.gravity_scale * dt;
            if b.damping > 0.0 {
                let k = 1.0 / (1.0 + b.damping * dt);
                self.vel[ei] = mul(self.vel[ei], k);
            }
            self.pos[ei] = add(self.pos[ei], mul(self.vel[ei], dt));
        }
        // 2b. dynamic vs static (boxes + spheres)
        let statics = self.statics.clone();
        let static_spheres = self.static_spheres.clone();
        for bi in 0..self.bodies.len() {
            let b = self.bodies[bi].clone();
            let ei = b.entity;
            if !self.active[ei] {
                continue;
            }
            let mut grounded = false;
            let mut resolve = |this: &mut Sim, n: V3, depth: f32| {
                // n points from the body towards the obstacle
                this.pos[ei] = sub(this.pos[ei], mul(n, depth));
                let vn = dot(this.vel[ei], n);
                if vn > 0.0 {
                    this.vel[ei] = sub(this.vel[ei], mul(n, vn * (1.0 + b.bounciness)));
                    if b.friction > 0.0 {
                        let v = this.vel[ei];
                        let vn2 = dot(v, n);
                        let vt = sub(v, mul(n, vn2));
                        let vt_len = length(vt);
                        if vt_len > 1e-5 {
                            let max_dv = b.friction * (1.0 + b.bounciness) * vn;
                            let k = (vt_len - max_dv).max(0.0) / vt_len;
                            this.vel[ei] = add(mul(n, vn2), mul(vt, k));
                        }
                    }
                    this.contacts.push(Contact { entity: ei, other: None, normal: n, depth, speed: vn });
                }
            };
            for s in &statics {
                if let Some((n, depth)) = physics::collide(&b.shape, self.pos[ei], &Shape::Box3(s.half), s.center) {
                    resolve(self, n, depth);
                    if n[1] < -0.5 {
                        grounded = true;
                    }
                }
            }
            for (c, r) in &static_spheres {
                if let Some((n, depth)) = physics::collide(&b.shape, self.pos[ei], &Shape::Sphere(*r), *c) {
                    resolve(self, n, depth);
                    if n[1] < -0.5 {
                        grounded = true;
                    }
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

            // rolling rotation for sphere bodies that are touching the ground (players and balls)
            if grounded {
                if let Shape::Sphere(r) = b.shape {
                    let v = self.vel[ei];
                    let speed = (v[0] * v[0] + v[2] * v[2]).sqrt();
                    if speed > 0.05 {
                        let axis = [v[2] / speed, 0.0, -v[0] / speed];
                        let angle = speed * dt / r.max(0.05);
                        let dq = quat_from_axis_angle(axis, angle);
                        self.quat[ei] = quat_mul(dq, self.quat[ei]);
                        self.rot[ei] = euler_from_quat(self.quat[ei]);
                    }
                }
            }
        }
        // 2c. dynamic vs dynamic pairs (momentum exchange + friction + positional correction)
        for i in 0..self.bodies.len() {
            let bi = self.bodies[i].clone();
            let ei = bi.entity;
            if !self.active[ei] {
                continue;
            }
            for j in (i + 1)..self.bodies.len() {
                let bj = self.bodies[j].clone();
                let ej = bj.entity;
                if !self.active[ej] {
                    continue;
                }
                let Some((n, depth)) = physics::collide(&bi.shape, self.pos[ei], &bj.shape, self.pos[ej]) else {
                    continue;
                };
                let inv_sum = bi.inv_mass + bj.inv_mass;
                if inv_sum <= 1e-6 {
                    continue;
                }
                self.pos[ei] = sub(self.pos[ei], mul(n, depth * 0.8 * bi.inv_mass / inv_sum));
                self.pos[ej] = add(self.pos[ej], mul(n, depth * 0.8 * bj.inv_mass / inv_sum));
                let vrel = sub(self.vel[ej], self.vel[ei]);
                let vn = dot(vrel, n);
                if vn < 0.0 {
                    let e = 0.5 * (bi.bounciness + bj.bounciness);
                    let jn = -(1.0 + e) * vn / inv_sum;
                    self.vel[ei] = sub(self.vel[ei], mul(n, jn * bi.inv_mass));
                    self.vel[ej] = add(self.vel[ej], mul(n, jn * bj.inv_mass));
                    let mu = 0.5 * (bi.friction + bj.friction);
                    if mu > 0.0 {
                        let vt = sub(vrel, mul(n, vn));
                        let vt_len = length(vt);
                        if vt_len > 1e-4 {
                            let t = mul(vt, 1.0 / vt_len);
                            let jt = (-dot(vrel, t) / inv_sum).clamp(-mu * jn, mu * jn);
                            self.vel[ei] = sub(self.vel[ei], mul(t, jt * bi.inv_mass));
                            self.vel[ej] = add(self.vel[ej], mul(t, jt * bj.inv_mass));
                        }
                    }
                    self.contacts.push(Contact { entity: ei, other: Some(ej), normal: n, depth, speed: -vn });
                    self.contacts.push(Contact { entity: ej, other: Some(ei), normal: mul(n, -1.0), depth, speed: -vn });
                }
                if n[1] > 0.5 {
                    self.grounded[ej] = true;
                }
                if n[1] < -0.5 {
                    self.grounded[ei] = true;
                }
            }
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
                let mut eye = position.unwrap_or([0.0, 5.0, 12.0]);
                let tgt = look_at.unwrap_or([0.0, 1.0, 0.0]);
                if self.shake > 1e-3 {
                    let k = self.tick as f32;
                    let amp = self.shake * 0.30;
                    eye[0] += (k * 12.9898).sin() * amp;
                    eye[1] += (k * 7.233).sin() * amp * 0.8;
                }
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
                let mut eye = [
                    focus[0] + pitch.cos() * yaw.sin() * dist,
                    focus[1] + pitch.sin() * dist,
                    focus[2] + pitch.cos() * yaw.cos() * dist,
                ];
                if self.shake > 1e-3 {
                    let k = self.tick as f32;
                    let amp = self.shake * 0.30;
                    eye[0] += (k * 12.9898).sin() * amp;
                    eye[1] += (k * 7.233).sin() * amp * 0.8;
                    eye[2] += (k * 5.711).sin() * amp;
                }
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
        mix(&(self.particles.len() as u32).to_le_bytes());
        for p in &self.particles {
            for v in p.pos {
                mix(&v.to_bits().to_le_bytes());
            }
            mix(&p.life.to_bits().to_le_bytes());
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
            "particles": self.particles.len(),
            "contacts": self.contacts.len(),
            "flash": self.flash[3],
            "hud": self.hud.len(),
            "audio": self.audio.len(),
            "camera": { "eye": self.camera.eye, "target": self.camera.target, "fov": self.camera.fov_deg },
        })
    }
}
